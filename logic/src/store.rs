//! The vault's state documents and the decisions made on them, free of host calls so that the
//! unit tests reach them (TECHNICAL 3, 4).

use crate::rules::{self, Scope};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// How long the read log keeps an entry: 30 days, in ms (F-LOG-2).
pub const LOG_KEEP_MS: u64 = 30 * 24 * 60 * 60 * 1000;
/// The most entries the read log keeps (F-LOG-3).
pub const LOG_MAX: usize = 2000;

/// Typed values, key to value as typed (a reference kept as written).
pub type Typed = BTreeMap<String, String>;

/// A caller the vault saw, with the scope it carried at its latest call (display only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen {
    pub scope: String,
    pub at: u64,
}

/// Callers by identity.
pub type Callers = BTreeMap<String, Seen>;

/// The outcome of one read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outcome {
    Read,
    NotFound,
    NotInScope,
    BadKey,
}

/// One read log entry. It never holds a value; `key` is none for a bad key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub at: u64,
    pub caller: String,
    pub key: Option<String>,
    pub outcome: Outcome,
}

/// Reads a JSON document; a missing or broken one reads as empty.
pub fn decode<T: for<'de> Deserialize<'de> + Default>(bytes: Option<&[u8]>) -> T {
    bytes
        .and_then(|b| serde_json::from_slice(b).ok())
        .unwrap_or_default()
}

/// Writes a JSON document.
pub fn encode<T: Serialize>(value: &T) -> Vec<u8> {
    serde_json::to_vec(value).expect("state documents always encode")
}

/// Where a key's value is to be read from, once the scope allows it.
#[derive(Debug, PartialEq, Eq)]
pub enum Lookup {
    /// A typed plain value.
    Value(String),
    /// Read this environment variable (a reference, or the key's own variable).
    Env(String),
}

/// The read decision before any value is fetched (F-READ-1 to 4, F-KEY-5): bad-key first, then
/// the scope, then where to look. The typed value wins over the environment.
pub fn lookup(typed: &Typed, scope: &Scope, key: &str) -> Result<Lookup, Outcome> {
    if !rules::valid_key(key) {
        return Err(Outcome::BadKey);
    }
    if !scope.covers(key) {
        return Err(Outcome::NotInScope);
    }
    Ok(match typed.get(key) {
        Some(value) => match rules::check_value(value) {
            Ok(Some(variable)) => Lookup::Env(variable),
            _ => Lookup::Value(value.clone()),
        },
        None => Lookup::Env(rules::env_of_key(key)),
    })
}

/// The whole read decision (F-READ-1 to 4, F-KEY-5, F-KEY-6): `lookup`, then the value, the
/// environment read through `env_get`; no value is `not-found`. A host environment refusal
/// ends the read before the caller or log can be changed.
pub fn resolve_checked<E>(
    typed: &Typed,
    scope: &Scope,
    key: &str,
    env_get: impl Fn(&str) -> Result<Option<String>, E>,
) -> Result<Result<String, Outcome>, E> {
    Ok(match lookup(typed, scope, key) {
        Err(outcome) => Err(outcome),
        Ok(Lookup::Value(value)) => Ok(value),
        Ok(Lookup::Env(name)) => env_get(&name)?.ok_or(Outcome::NotFound),
    })
}

/// Appends an entry, after dropping entries older than 30 days and the oldest beyond 2000.
pub fn append(log: &mut Vec<Entry>, entry: Entry) {
    let cutoff = entry.at.saturating_sub(LOG_KEEP_MS);
    log.retain(|e| e.at >= cutoff);
    log.push(entry);
    if log.len() > LOG_MAX {
        let extra = log.len() - LOG_MAX;
        log.drain(..extra);
    }
}

/// The log entry of one read: a bad key keeps no key text (F-LOG-1).
pub fn entry(at: u64, caller: &str, key: &str, outcome: Outcome) -> Entry {
    Entry {
        at,
        caller: caller.to_string(),
        key: (outcome != Outcome::BadKey).then(|| key.to_string()),
        outcome,
    }
}

/// Where a listed key's value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Typed,
    Environment,
    Missing,
}

/// One row of the page's list. It holds no value (F-SECRET-1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub key: String,
    pub source: Source,
    pub typed: bool,
    pub environment: bool,
    pub reference: Option<String>,
    pub callers: Vec<String>,
}

/// The page's list (F-PAGE-1 to 3): typed keys, environment keys (`env_names` are the granted
/// variable names) and the whole-key patterns of the known callers' scopes, sorted.
pub fn list(typed: &Typed, env_names: &[String], callers: &Callers) -> Vec<Row> {
    let env: BTreeMap<String, ()> = env_names
        .iter()
        .filter_map(|n| rules::key_of_env(n))
        .map(|k| (k, ()))
        .collect();
    let scopes: Vec<(&String, Scope)> = callers
        .iter()
        .map(|(id, seen)| (id, Scope::parse(Some(&seen.scope))))
        .collect();
    let mut keys: BTreeMap<String, ()> = BTreeMap::new();
    keys.extend(typed.keys().map(|k| (k.clone(), ())));
    keys.extend(env.keys().map(|k| (k.clone(), ())));
    for (_, scope) in &scopes {
        keys.extend(scope.whole_keys().into_iter().map(|k| (k, ())));
    }
    keys.into_keys()
        .filter(|k| rules::valid_key(k))
        .map(|key| {
            let reference = typed
                .get(&key)
                .and_then(|v| rules::check_value(v).ok().flatten());
            let environment = env.contains_key(&key);
            let reference_resolves = reference
                .as_ref()
                .is_some_and(|variable| env_names.iter().any(|n| n == variable));
            let source = match (typed.contains_key(&key), &reference) {
                (true, None) => Source::Typed,
                (true, Some(_)) if reference_resolves => Source::Typed,
                (true, Some(_)) => Source::Missing,
                (false, _) if environment => Source::Environment,
                (false, _) => Source::Missing,
            };
            let callers = scopes
                .iter()
                .filter(|(_, scope)| scope.covers(&key))
                .map(|(id, _)| (*id).clone())
                .collect();
            Row {
                typed: typed.contains_key(&key),
                environment,
                reference,
                source,
                callers,
                key,
            }
        })
        .collect()
}

/// The keys a caller may list (F-READ-5): each typed key whose value resolves and each
/// environment key with no typed value (a typed value hides it, F-KEY-5), covered by the scope,
/// sorted and unique.
pub fn keys(typed: &Typed, env_names: &[String], scope: &Scope) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for (key, value) in typed {
        let resolves = match rules::check_value(value) {
            Ok(Some(variable)) => env_names.contains(&variable),
            _ => true,
        };
        if resolves {
            out.push(key.clone());
        }
    }
    out.extend(
        env_names
            .iter()
            .filter_map(|n| rules::key_of_env(n))
            .filter(|k| !typed.contains_key(k)),
    );
    out.retain(|k| scope.covers(k));
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(pairs: &[(&str, &str)]) -> Typed {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    /// F-READ-4: a bad key is refused before the scope is read.
    #[test]
    fn f_read_4_bad_key_before_scope() {
        let all = Scope::parse(Some("*"));
        let none = Scope::parse(None);
        for bad in ["", "Jev.Key", "jev..key", "jev.*", "a value with spaces"] {
            assert_eq!(lookup(&Typed::new(), &all, bad), Err(Outcome::BadKey));
            assert_eq!(lookup(&Typed::new(), &none, bad), Err(Outcome::BadKey));
        }
    }

    /// F-READ-2, F-READ-6: not-in-scope whether the key exists or not, and for no scope.
    #[test]
    fn f_read_2_f_read_6_not_in_scope() {
        let t = typed(&[("jev.key", "v"), ("gh.token", "w")]);
        let jev = Scope::parse(Some("jev.key"));
        assert_eq!(lookup(&t, &jev, "gh.token"), Err(Outcome::NotInScope));
        assert_eq!(lookup(&t, &jev, "absent.key"), Err(Outcome::NotInScope));
        let none = Scope::parse(None);
        assert_eq!(lookup(&t, &none, "jev.key"), Err(Outcome::NotInScope));
        assert!(keys(&t, &[], &none).is_empty());
    }

    /// F-READ-1, F-READ-3, F-KEY-5, F-KEY-6: typed wins; the environment otherwise; a reference
    /// reads its variable.
    #[test]
    fn f_read_1_f_key_5_f_key_6_where_to_look() {
        let all = Scope::parse(Some("*"));
        let t = typed(&[("jev.key", "typed"), ("gh.token", "${WATANE_VAULT_OTHER}")]);
        assert_eq!(
            lookup(&t, &all, "jev.key"),
            Ok(Lookup::Value("typed".into()))
        );
        assert_eq!(
            lookup(&t, &all, "gh.token"),
            Ok(Lookup::Env("WATANE_VAULT_OTHER".into()))
        );
        assert_eq!(
            lookup(&t, &all, "x.y"),
            Ok(Lookup::Env("WATANE_VAULT_X_Y".into()))
        );
    }

    /// F-READ-1, F-READ-3, F-KEY-6: resolve gives the value, or not-found for an absent key and
    /// for a dangling reference (which hides the key's own variable, F-KEY-5).
    #[test]
    fn f_read_3_resolve() {
        let all = Scope::parse(Some("*"));
        let t = typed(&[
            ("jev.key", "typed"),
            ("ref.ok", "${WATANE_VAULT_PRESENT}"),
            ("ref.gone", "${WATANE_VAULT_ABSENT}"),
        ]);
        let env = |name: &str| {
            Ok::<_, ()>(match name {
                "WATANE_VAULT_PRESENT" => Some("present-value".to_string()),
                "WATANE_VAULT_ENV_KEY" => Some("env-value".to_string()),
                "WATANE_VAULT_REF_GONE" => Some("hidden-value".to_string()),
                _ => None,
            })
        };
        assert_eq!(
            resolve_checked(&t, &all, "jev.key", env),
            Ok(Ok("typed".into()))
        );
        assert_eq!(
            resolve_checked(&t, &all, "ref.ok", env),
            Ok(Ok("present-value".into()))
        );
        assert_eq!(
            resolve_checked(&t, &all, "env.key", env),
            Ok(Ok("env-value".into()))
        );
        assert_eq!(
            resolve_checked(&t, &all, "absent.key", env),
            Ok(Err(Outcome::NotFound))
        );
        assert_eq!(
            resolve_checked(&t, &all, "ref.gone", env),
            Ok(Err(Outcome::NotFound))
        );
        let jev = Scope::parse(Some("jev.key"));
        assert_eq!(
            resolve_checked(&t, &jev, "env.key", env),
            Ok(Err(Outcome::NotInScope))
        );
        assert_eq!(
            resolve_checked(&t, &jev, "Bad Key", env),
            Ok(Err(Outcome::BadKey))
        );
    }

    /// F-READ-5: keys lists existing covered keys, sorted; an unresolved reference does not exist.
    #[test]
    fn f_read_5_keys() {
        let t = typed(&[
            ("jev.key", "v"),
            ("github.token", "w"),
            ("ref.a", "${WATANE_VAULT_PRESENT}"),
            ("ref.b", "${WATANE_VAULT_ABSENT}"),
        ]);
        let env = names(&[
            "WATANE_VAULT_JEV_KEY",
            "WATANE_VAULT_GITHUB_APP",
            "WATANE_VAULT_PRESENT",
        ]);
        assert_eq!(
            keys(&t, &env, &Scope::parse(Some("jev.key"))),
            vec!["jev.key"]
        );
        assert_eq!(
            keys(&t, &env, &Scope::parse(Some("github.* ref.*"))),
            vec!["github.app", "github.token", "ref.a"]
        );
        assert_eq!(
            keys(&t, &env, &Scope::parse(Some("*"))),
            vec!["github.app", "github.token", "jev.key", "present", "ref.a"]
        );
    }

    #[test]
    fn regress_s435_keys_lists_key_hidden_by_unresolved_reference() {
        let t = typed(&[("jev.key", "${WATANE_VAULT_ABSENT}")]);
        let env = names(&["WATANE_VAULT_JEV_KEY"]);
        let scope = Scope::parse(Some("jev.key"));
        assert_eq!(keys(&t, &env, &scope), Vec::<String>::new());
    }

    /// F-LOG-1, F-LOG-2, F-LOG-3: no key text for a bad key; 30 days; 2000 entries.
    #[test]
    fn f_log_1_f_log_2_f_log_3_log() {
        let bad = entry(5, "local/c", "Some Secret Value", Outcome::BadKey);
        assert_eq!(bad.key, None);
        assert_eq!(
            entry(5, "local/c", "jev.key", Outcome::Read).key.as_deref(),
            Some("jev.key")
        );

        let mut log = vec![
            entry(1, "a", "old.key", Outcome::Read),
            entry(LOG_KEEP_MS, "a", "kept.key", Outcome::Read),
        ];
        append(
            &mut log,
            entry(LOG_KEEP_MS + 2, "a", "new.key", Outcome::NotFound),
        );
        let kept: Vec<_> = log.iter().map(|e| e.key.clone().unwrap()).collect();
        assert_eq!(kept, vec!["kept.key", "new.key"]);

        // Exactly 30 days old is kept; one ms more is dropped.
        let mut log = vec![
            entry(10, "a", "edge.key", Outcome::Read),
            entry(11, "a", "inside.key", Outcome::Read),
        ];
        append(
            &mut log,
            entry(10 + LOG_KEEP_MS, "a", "new.key", Outcome::Read),
        );
        assert_eq!(log.len(), 3);
        append(
            &mut log,
            entry(11 + LOG_KEEP_MS, "a", "next.key", Outcome::Read),
        );
        let kept: Vec<_> = log.iter().map(|e| e.key.clone().unwrap()).collect();
        assert_eq!(kept, vec!["inside.key", "new.key", "next.key"]);

        let mut log = Vec::new();
        for i in 0..(LOG_MAX as u64 + 5) {
            append(&mut log, entry(1000 + i, "a", "k", Outcome::Read));
        }
        assert_eq!(log.len(), LOG_MAX);
        assert_eq!(log[0].at, 1005);
    }

    /// F-KEY-8: a typed value is kept as typed, in plain text, in the `typed` document.
    #[test]
    fn f_key_8_typed_stored_plain() {
        let t = typed(&[("jev.key", "s3cret")]);
        assert_eq!(encode(&t), br#"{"jev.key":"s3cret"}"#.to_vec());
        assert_eq!(decode::<Typed>(Some(&encode(&t))), t);
    }

    /// The log's JSON form holds the outcome in kebab case and no value field (TECHNICAL 3).
    #[test]
    fn log_json_form() {
        let text = String::from_utf8(encode(&vec![entry(
            7,
            "local/c",
            "jev.key",
            Outcome::NotInScope,
        )]))
        .unwrap();
        assert_eq!(
            text,
            r#"[{"at":7,"caller":"local/c","key":"jev.key","outcome":"not-in-scope"}]"#
        );
        let back: Vec<Entry> = decode(Some(text.as_bytes()));
        assert_eq!(back[0].outcome, Outcome::NotInScope);
        let broken: Vec<Entry> = decode(Some(b"not json"));
        assert!(broken.is_empty());
    }

    /// AC1 (S469): a `callers` document written by vault 0.1.0 reads back unchanged.
    #[test]
    fn callers_json_form() {
        let text = br#"{"local/c":{"scope":"jev.key","at":7}}"#;
        let callers: Callers = decode(Some(text));
        assert_eq!(
            callers.get("local/c"),
            Some(&Seen {
                scope: "jev.key".into(),
                at: 7
            })
        );
        assert_eq!(encode(&callers), text.to_vec());
    }

    /// F-PAGE-1, F-PAGE-2, F-PAGE-3: sources, flags, missing keys and callers per key.
    #[test]
    fn f_page_1_f_page_2_f_page_3_list() {
        let t = typed(&[
            ("jev.key", "typed"),
            ("ref.ok", "${WATANE_VAULT_PRESENT}"),
            ("ref.gone", "${WATANE_VAULT_ABSENT}"),
        ]);
        let env = names(&[
            "WATANE_VAULT_JEV_KEY",
            "WATANE_VAULT_GH_TOKEN",
            "WATANE_VAULT_PRESENT",
            "WATANE_VAULT_bad",
        ]);
        let mut callers = Callers::new();
        callers.insert(
            "local/scoped".into(),
            Seen {
                scope: "jev.key wanted.key".into(),
                at: 1,
            },
        );
        callers.insert(
            "local/gateway".into(),
            Seen {
                scope: "*".into(),
                at: 2,
            },
        );
        callers.insert(
            "local/none".into(),
            Seen {
                scope: "".into(),
                at: 3,
            },
        );
        let rows = list(&t, &env, &callers);
        let by = |k: &str| rows.iter().find(|r| r.key == k).unwrap().clone();
        let order: Vec<_> = rows.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(
            order,
            vec![
                "gh.token",
                "jev.key",
                "present",
                "ref.gone",
                "ref.ok",
                "wanted.key"
            ]
        );

        let jev = by("jev.key");
        assert_eq!(
            (jev.source, jev.typed, jev.environment),
            (Source::Typed, true, true)
        );
        assert_eq!(jev.callers, vec!["local/gateway", "local/scoped"]);
        let gh = by("gh.token");
        assert_eq!(
            (gh.source, gh.typed, gh.environment),
            (Source::Environment, false, true)
        );
        assert_eq!(gh.callers, vec!["local/gateway"]);
        let gone = by("ref.gone");
        assert_eq!(gone.source, Source::Missing);
        assert_eq!(gone.reference.as_deref(), Some("WATANE_VAULT_ABSENT"));
        assert!(gone.typed);
        assert_eq!(by("ref.ok").source, Source::Typed);
        let wanted = by("wanted.key");
        assert_eq!((wanted.source, wanted.typed), (Source::Missing, false));
        assert_eq!(wanted.callers, vec!["local/gateway", "local/scoped"]);
    }
}
