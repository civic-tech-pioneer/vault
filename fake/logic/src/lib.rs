//! Vault (scripted): serves `read` from fixture values that a page or an agent sets through
//! `script`, with the vault's own rules, and no environment (TECHNICAL 2, 4).
wit_bindgen::generate!({ path: "../wit", world: "vault", generate_all });

// The shared copy also holds what only the vault uses (TECHNICAL 2).
#[allow(dead_code)]
mod rules;

use exports::mods::vault::{read, script};
use rules::Scope;
use std::collections::BTreeMap;
use watane::host::{caller, state};

struct Mod;

type Script = BTreeMap<String, String>;

fn load() -> Script {
    state::get("script")
        .expect("state get")
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save(script: &Script) {
    state::put(
        "script",
        &serde_json::to_vec(script).expect("a map of strings encodes"),
    )
    .expect("state put");
}

/// A page or an agent may set fixture values; a mod may not (F-FAKE-1).
fn may_script(who: &str) -> bool {
    who == "page" || who.starts_with("agent:")
}

fn scripted(who: &str) -> Result<(), script::ScriptError> {
    may_script(who)
        .then_some(())
        .ok_or(script::ScriptError::NotAllowed)
}

/// `script.put` for the caller `who`, on `script`; the gate first (F-FAKE-1).
fn put_as(
    who: &str,
    script: &mut Script,
    key: String,
    value: String,
) -> Result<String, script::ScriptError> {
    scripted(who)?;
    if !rules::valid_key(&key) {
        return Err(script::ScriptError::BadKey);
    }
    // No environment here: a reference is refused like any bad value.
    if rules::check_value(&value) != Ok(None) {
        return Err(script::ScriptError::BadValue);
    }
    let said = format!("set {key}");
    script.insert(key, value);
    Ok(said)
}

/// `script.remove` for the caller `who`, on `script`; the gate first (F-FAKE-1).
fn remove_as(who: &str, script: &mut Script, key: &str) -> Result<String, script::ScriptError> {
    scripted(who)?;
    if !rules::valid_key(key) {
        return Err(script::ScriptError::BadKey);
    }
    // The confirmation says whether there was a value to remove (vault#5 P2.4); never the value.
    Ok(match script.remove(key) {
        Some(_) => format!("removed {key}"),
        None => format!("not set {key}"),
    })
}

/// `script.keys` for the caller `who`; the gate first (F-FAKE-1).
fn keys_as(who: &str, script: &Script) -> Result<Vec<String>, script::ScriptError> {
    scripted(who)?;
    Ok(script.keys().cloned().collect())
}

/// The read decision of the vault, on the script (F-READ-1 to 4).
fn answer(script: &Script, scope: &Scope, key: &str) -> Result<String, read::Error> {
    if !rules::valid_key(key) {
        return Err(read::Error::BadKey);
    }
    if !scope.covers(key) {
        return Err(read::Error::NotInScope);
    }
    script.get(key).cloned().ok_or(read::Error::NotFound)
}

fn covered(script: &Script, scope: &Scope) -> Vec<String> {
    script.keys().filter(|k| scope.covers(k)).cloned().collect()
}

impl read::Guest for Mod {
    async fn get(key: String) -> Result<String, read::Error> {
        let scope = Scope::parse(
            caller::request_scope()
                .expect("caller request scope")
                .as_deref(),
        );
        answer(&load(), &scope, &key)
    }

    async fn keys() -> Vec<String> {
        let scope = Scope::parse(
            caller::request_scope()
                .expect("caller request scope")
                .as_deref(),
        );
        covered(&load(), &scope)
    }
}

impl script::Guest for Mod {
    async fn put(key: String, value: String) -> Result<String, script::ScriptError> {
        let mut script = load();
        let said = put_as(&caller::who().expect("caller who"), &mut script, key, value)?;
        save(&script);
        Ok(said)
    }

    async fn remove(key: String) -> Result<String, script::ScriptError> {
        let mut script = load();
        let said = remove_as(&caller::who().expect("caller who"), &mut script, &key)?;
        save(&script);
        Ok(said)
    }

    async fn keys() -> Result<Vec<String>, script::ScriptError> {
        keys_as(&caller::who().expect("caller who"), &load())
    }
}

export!(Mod);

#[cfg(test)]
mod tests {
    use super::*;

    /// F-FAKE-1: a page or an agent scripts the fake; a mod does not.
    #[test]
    fn f_fake_1_who_may_script() {
        assert!(may_script("page"));
        assert!(may_script("agent:claude"));
        for other in ["mod:consumer", "host", "", "agent"] {
            assert!(!may_script(other), "{other}");
        }
    }

    /// F-FAKE-1: put, remove and keys refuse a mod before anything else, and leave the script
    /// as it was; an agent passes the gate.
    #[test]
    fn f_fake_1_script_gate() {
        let mut script: Script = [("jev.key".to_string(), "fixture-jev".to_string())].into();
        let before = script.clone();
        for who in ["mod:consumer", "host", ""] {
            assert_eq!(
                put_as(who, &mut script, "a.b".into(), "v".into()),
                Err(script::ScriptError::NotAllowed)
            );
            assert_eq!(
                put_as(who, &mut script, "Bad".into(), "v".into()),
                Err(script::ScriptError::NotAllowed)
            );
            assert_eq!(
                remove_as(who, &mut script, "jev.key"),
                Err(script::ScriptError::NotAllowed)
            );
            assert_eq!(keys_as(who, &script), Err(script::ScriptError::NotAllowed));
        }
        assert_eq!(script, before);
        assert_eq!(
            put_as("agent:claude", &mut script, "a.b".into(), "v".into()),
            Ok("set a.b".into())
        );
        assert_eq!(
            keys_as("page", &script),
            Ok(vec!["a.b".to_string(), "jev.key".to_string()])
        );
        assert_eq!(
            remove_as("agent:claude", &mut script, "a.b"),
            Ok("removed a.b".into())
        );
        assert_eq!(script, before);
        // F-FAKE-1 (vault#5 P2.4): removing a key with no fixture value says so and changes nothing.
        assert_eq!(
            remove_as("agent:claude", &mut script, "absent.key"),
            Ok("not set absent.key".into())
        );
        assert_eq!(script, before);
    }

    /// F-FAKE-1, F-READ-1 to 5: the vault's read rules on the script.
    #[test]
    fn f_fake_1_read_rules() {
        let script: Script = [("jev.key", "fixture-jev"), ("gh.token", "fixture-gh")]
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let jev = Scope::parse(Some("jev.key"));
        assert_eq!(answer(&script, &jev, "jev.key"), Ok("fixture-jev".into()));
        assert_eq!(
            answer(&script, &jev, "gh.token"),
            Err(read::Error::NotInScope)
        );
        assert_eq!(answer(&script, &jev, "Bad"), Err(read::Error::BadKey));
        let all = Scope::parse(Some("*"));
        assert_eq!(
            answer(&script, &all, "absent.key"),
            Err(read::Error::NotFound)
        );
        assert_eq!(covered(&script, &jev), vec!["jev.key"]);
        assert_eq!(covered(&script, &all), vec!["gh.token", "jev.key"]);
        assert!(covered(&script, &Scope::parse(None)).is_empty());
    }
}
