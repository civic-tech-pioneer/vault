//! The vault: typed values in its own state, values from `WATANE_VAULT_*`, the scope check of
//! `read`, the page-only `manage`, the known callers and the read log (TECHNICAL 2, 4, 6).
wit_bindgen::generate!({ path: "../wit", world: "vault", generate_all });

mod rules;
mod store;

use exports::mods::vault::{manage, read};
use rules::Scope;
use store::{Callers, Entry, Outcome, Seen, Source, Typed};
use watane::host::{caller, env, state};

struct Mod;

const TYPED: &str = "typed";
const CALLERS: &str = "callers";
const LOG: &str = "log";

fn load<T: for<'de> serde::Deserialize<'de> + Default>(name: &str) -> T {
    store::decode(state::get(name).expect("state get").as_deref())
}

fn save<T: serde::Serialize>(name: &str, value: &T) {
    state::put(name, &store::encode(value)).expect("state put");
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// The managing functions answer only the vault's own page (F-SECRET-3).
fn page_only() -> Result<(), manage::ManageError> {
    is_page(&caller::who().expect("caller who"))
        .then_some(())
        .ok_or(manage::ManageError::NotPage)
}

fn is_page(who: &str) -> bool {
    who == "page"
}

fn read_error(outcome: Outcome) -> read::Error {
    match outcome {
        Outcome::NotFound => read::Error::NotFound,
        Outcome::BadKey => read::Error::BadKey,
        Outcome::NotInScope | Outcome::Read => read::Error::NotInScope,
    }
}

/// Resolve before changing either display document. A refused environment read traps without
/// preparing a half record (TECHNICAL 4, 6).
struct ReadRecord<'a> {
    identity: Option<&'a str>,
    scope_text: Option<&'a str>,
    at: u64,
    callers: &'a mut Callers,
    log: &'a mut Vec<Entry>,
}

fn recorded_read(
    typed: &Typed,
    scope: &Scope,
    key: &str,
    record: ReadRecord<'_>,
    env_get: impl Fn(&str) -> Result<Option<String>, watane::host::refusal::Code>,
) -> Result<(Result<String, Outcome>, bool), watane::host::refusal::Code> {
    let answer = store::resolve_checked(typed, scope, key, env_get)?;
    let mut recorded_caller = false;
    if let Some(identity) = record.identity {
        if !matches!(answer, Err(Outcome::BadKey)) {
            record.callers.insert(
                identity.to_owned(),
                Seen {
                    scope: record.scope_text.unwrap_or_default().to_owned(),
                    at: record.at,
                },
            );
            recorded_caller = true;
        }
        let outcome = match &answer {
            Ok(_) => Outcome::Read,
            Err(outcome) => *outcome,
        };
        store::append(record.log, store::entry(record.at, identity, key, outcome));
    }
    Ok((answer, recorded_caller))
}

impl read::Guest for Mod {
    async fn get(key: String) -> Result<String, read::Error> {
        let who = caller::who().expect("caller who");
        let by_mod = who.starts_with("mod:");
        // Read once: the callers record and the log name the same caller (vault#5 P2.6).
        let identity = by_mod.then(|| caller::identity().expect("caller identity"));
        // The scope of this call decides; the recorded one is for the page only (F-SCOPE-2).
        let scope_text = caller::request_scope().expect("caller request scope");
        let scope = Scope::parse(scope_text.as_deref());
        let at = now_ms();
        let mut callers: Callers = identity.as_ref().map(|_| load(CALLERS)).unwrap_or_default();
        let mut log: Vec<Entry> = identity.as_ref().map(|_| load(LOG)).unwrap_or_default();
        let (answer, recorded_caller) = recorded_read(
            &load(TYPED),
            &scope,
            &key,
            ReadRecord {
                identity: identity.as_deref(),
                scope_text: scope_text.as_deref(),
                at,
                callers: &mut callers,
                log: &mut log,
            },
            env::get,
        )
        .expect("environment get");
        if identity.is_some() {
            // If writing the log fails, no caller is saved without its read entry (S469 R1.1).
            save(LOG, &log);
            if recorded_caller {
                save(CALLERS, &callers);
            }
        }
        answer.map_err(read_error)
    }

    async fn keys() -> Vec<String> {
        let scope_text = caller::request_scope().expect("caller request scope");
        let scope = Scope::parse(scope_text.as_deref());
        if scope == Scope::default() {
            return Vec::new();
        }
        store::keys(
            &load(TYPED),
            &env::names().expect("environment names"),
            &scope,
        )
    }
}

impl manage::Guest for Mod {
    async fn set(key: String, value: String) -> Result<(), manage::ManageError> {
        page_only()?;
        if !rules::valid_key(&key) {
            return Err(manage::ManageError::BadKey);
        }
        rules::check_value(&value).map_err(|_| manage::ManageError::BadValue)?;
        let mut typed: Typed = load(TYPED);
        typed.insert(key, value);
        save(TYPED, &typed);
        Ok(())
    }

    async fn delete(key: String) -> Result<(), manage::ManageError> {
        page_only()?;
        if !rules::valid_key(&key) {
            return Err(manage::ManageError::BadKey);
        }
        let mut typed: Typed = load(TYPED);
        if typed.remove(&key).is_none() {
            return Err(manage::ManageError::NotTyped);
        }
        save(TYPED, &typed);
        Ok(())
    }

    async fn list() -> Result<Vec<manage::KeyInfo>, manage::ManageError> {
        page_only()?;
        let rows = store::list(
            &load(TYPED),
            &env::names().expect("environment names"),
            &load(CALLERS),
        );
        Ok(rows
            .into_iter()
            .map(|row| manage::KeyInfo {
                key: row.key,
                source: match row.source {
                    Source::Typed => manage::Source::Typed,
                    Source::Environment => manage::Source::Environment,
                    Source::Missing => manage::Source::Missing,
                },
                typed: row.typed,
                environment: row.environment,
                reference: row.reference,
                callers: row.callers,
            })
            .collect())
    }

    async fn log() -> Result<Vec<manage::ReadEntry>, manage::ManageError> {
        page_only()?;
        let log: Vec<Entry> = load(LOG);
        Ok(log
            .into_iter()
            .rev()
            .map(|e| manage::ReadEntry {
                at_ms: e.at,
                caller: e.caller,
                key: e.key,
                outcome: match e.outcome {
                    Outcome::Read => manage::Outcome::Read,
                    Outcome::NotFound => manage::Outcome::NotFound,
                    Outcome::NotInScope => manage::Outcome::NotInScope,
                    Outcome::BadKey => manage::Outcome::BadKey,
                },
            })
            .collect())
    }
}

export!(Mod);

#[cfg(test)]
mod tests {
    use super::*;

    /// S469 R1.1: a refused environment read leaves no caller or log record to save.
    #[test]
    fn failed_environment_read_records_nothing() {
        let mut callers = Callers::new();
        let mut log = Vec::new();
        let result = recorded_read(
            &Typed::new(),
            &Scope::parse(Some("jev.key")),
            "jev.key",
            ReadRecord {
                identity: Some("local/consumer"),
                scope_text: Some("jev.key"),
                at: 7,
                callers: &mut callers,
                log: &mut log,
            },
            |_| Err(watane::host::refusal::Code::NotGranted),
        );
        assert!(matches!(
            result,
            Err(watane::host::refusal::Code::NotGranted)
        ));
        assert!(callers.is_empty());
        assert!(log.is_empty());
    }

    /// F-SCOPE-2, F-LOG-1: a bad key logs without recording a caller; a valid read does both.
    #[test]
    fn ac2_bad_key_logs_without_caller() {
        let mut callers = Callers::new();
        let mut log = Vec::new();
        for key in ["Bad Key", "jev.key"] {
            let result = recorded_read(
                &Typed::new(),
                &Scope::parse(Some("jev.key")),
                key,
                ReadRecord {
                    identity: Some("local/consumer"),
                    scope_text: Some("jev.key"),
                    at: 7,
                    callers: &mut callers,
                    log: &mut log,
                },
                |_| Ok::<_, watane::host::refusal::Code>(None),
            );
            assert!(result.is_ok());
            assert_eq!(
                callers.contains_key("local/consumer"),
                key == "jev.key",
                "{key}"
            );
        }
        assert_eq!(log[0].outcome, Outcome::BadKey);
        assert_eq!(log[0].key, None);
        assert_eq!(log[1].outcome, Outcome::NotFound);
        assert_eq!(callers["local/consumer"].scope, "jev.key");
    }

    /// F-SECRET-3: only the vault's own page manages keys; a mod, an agent or the host is refused.
    #[test]
    fn f_secret_3_page_only() {
        assert!(is_page("page"));
        for other in ["mod:consumer", "agent:claude", "host", "", "Page", "page "] {
            assert!(!is_page(other), "{other}");
        }
    }

    /// F-READ-2: an outcome that is not an error never maps to a value.
    #[test]
    fn f_read_2_errors_map_to_cases() {
        assert!(matches!(read_error(Outcome::BadKey), read::Error::BadKey));
        assert!(matches!(
            read_error(Outcome::NotFound),
            read::Error::NotFound
        ));
        assert!(matches!(
            read_error(Outcome::NotInScope),
            read::Error::NotInScope
        ));
    }
}
