//! The vault's shared rules: the key form, the environment mapping, the value form and the scope
//! rule (TECHNICAL 3). The scripted fake keeps a byte-identical copy (TECHNICAL 2).

/// The prefix of the environment variables the vault is granted (TECHNICAL 1).
pub const ENV_PREFIX: &str = "WATANE_VAULT_";
/// The longest key, in bytes.
pub const MAX_KEY: usize = 128;
/// The longest value, in bytes.
pub const MAX_VALUE: usize = 16384;

/// A key: `[a-z0-9]+(\.[a-z0-9]+)*`, 1 to 128 bytes.
pub fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= MAX_KEY
        && key.split('.').all(|segment| {
            !segment.is_empty()
                && segment
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// The environment variable of a key: `jev.key` gives `WATANE_VAULT_JEV_KEY`.
pub fn env_of_key(key: &str) -> String {
    format!("{ENV_PREFIX}{}", key.to_ascii_uppercase().replace('.', "_"))
}

/// The key of an environment variable, or none when its name gives no valid key.
pub fn key_of_env(name: &str) -> Option<String> {
    let rest = name.strip_prefix(ENV_PREFIX)?;
    let ok = !rest.is_empty()
        && rest.split('_').all(|segment| {
            !segment.is_empty()
                && segment
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        });
    let key = rest.to_ascii_lowercase().replace('_', ".");
    (ok && valid_key(&key)).then_some(key)
}

/// Why a typed value is refused.
#[derive(Debug, PartialEq, Eq)]
pub enum ValueError {
    /// Empty, too long, or a `${...}` that names no `WATANE_VAULT_` variable of a valid key.
    Bad,
}

/// Checks a typed value. `Ok(Some(variable))` for a reference `${WATANE_VAULT_<NAME>}`,
/// `Ok(None)` for a plain value.
pub fn check_value(value: &str) -> Result<Option<String>, ValueError> {
    if value.is_empty() || value.len() > MAX_VALUE {
        return Err(ValueError::Bad);
    }
    if !value.starts_with("${") {
        return Ok(None);
    }
    let name = value
        .strip_prefix("${")
        .and_then(|v| v.strip_suffix('}'))
        .ok_or(ValueError::Bad)?;
    match key_of_env(name) {
        Some(_) => Ok(Some(name.to_string())),
        None => Err(ValueError::Bad),
    }
}

/// One pattern of a scope.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Pattern {
    All,
    Key(String),
    Under(String),
}

/// A caller's approved scope, read as patterns (TECHNICAL 3). No scope covers nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scope {
    patterns: Vec<Pattern>,
}

impl Scope {
    /// Reads a scope: pieces split on space, tab, LF, CR and `,`; a piece that is not `*`, a key
    /// or `<key>.*` covers nothing.
    pub fn parse(text: Option<&str>) -> Scope {
        let patterns = text
            .unwrap_or("")
            .split([' ', '\t', '\n', '\r', ','])
            .filter_map(|piece| {
                if piece == "*" {
                    Some(Pattern::All)
                } else if let Some(stem) = piece.strip_suffix(".*") {
                    valid_key(stem).then(|| Pattern::Under(stem.to_string()))
                } else {
                    valid_key(piece).then(|| Pattern::Key(piece.to_string()))
                }
            })
            .collect();
        Scope { patterns }
    }

    /// Whether a pattern of this scope covers the key.
    pub fn covers(&self, key: &str) -> bool {
        valid_key(key)
            && self.patterns.iter().any(|p| match p {
                Pattern::All => true,
                Pattern::Key(k) => k == key,
                Pattern::Under(stem) => key
                    .strip_prefix(stem.as_str())
                    .is_some_and(|rest| rest.starts_with('.')),
            })
    }

    /// The patterns that name a whole key, sorted and unique.
    pub fn whole_keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = self
            .patterns
            .iter()
            .filter_map(|p| match p {
                Pattern::Key(k) => Some(k.clone()),
                _ => None,
            })
            .collect();
        keys.sort();
        keys.dedup();
        keys
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// F-KEY-1: the key form.
    #[test]
    fn f_key_1_key_form() {
        for good in ["jev.key", "gh.token", "a", "a1.b2.c3", &"a".repeat(128)] {
            assert!(valid_key(good), "{good}");
        }
        for bad in [
            "",
            "Jev.key",
            "jev..key",
            ".jev",
            "jev.",
            "jev_key",
            "jev-key",
            "jev key",
            "*",
            "jev.*",
            "é",
            &"a".repeat(129),
        ] {
            assert!(!valid_key(bad), "{bad}");
        }
    }

    /// F-KEY-4: the environment mapping, both ways, one to one.
    #[test]
    fn f_key_4_environment_mapping() {
        assert_eq!(env_of_key("jev.key"), "WATANE_VAULT_JEV_KEY");
        assert_eq!(
            key_of_env("WATANE_VAULT_GH_TOKEN").as_deref(),
            Some("gh.token")
        );
        assert_eq!(key_of_env("WATANE_VAULT_X1").as_deref(), Some("x1"));
        for ignored in [
            "WATANE_VAULT_",
            "WATANE_VAULT__X",
            "WATANE_VAULT_X_",
            "WATANE_VAULT_x",
            "WATANE_VAULT_X-Y",
            "WATANE_OTHER_X",
            "HOME",
        ] {
            assert_eq!(key_of_env(ignored), None, "{ignored}");
        }
        for key in ["jev.key", "a.b.c", "x1"] {
            assert_eq!(key_of_env(&env_of_key(key)).as_deref(), Some(key));
        }
    }

    /// F-KEY-6, F-KEY-7: the value form and references.
    #[test]
    fn f_key_6_f_key_7_value_form() {
        assert_eq!(check_value("s3cret"), Ok(None));
        assert_eq!(check_value(&"v".repeat(MAX_VALUE)), Ok(None));
        assert_eq!(check_value(""), Err(ValueError::Bad));
        assert_eq!(
            check_value(&"v".repeat(MAX_VALUE + 1)),
            Err(ValueError::Bad)
        );
        assert_eq!(
            check_value("${WATANE_VAULT_JEV_KEY}"),
            Ok(Some("WATANE_VAULT_JEV_KEY".into()))
        );
        for bad in [
            "${HOME}",
            "${WATANE_VAULT_}",
            "${JEV_KEY}",
            "${x",
            "${WATANE_VAULT_X}y",
        ] {
            assert_eq!(check_value(bad), Err(ValueError::Bad), "{bad}");
        }
        for plain in ["x}", "a${WATANE_VAULT_X}", "{\"k\":1}"] {
            assert_eq!(check_value(plain), Ok(None), "{plain}");
        }
    }

    /// F-SCOPE-1: patterns, separators, and what covers nothing.
    #[test]
    fn f_scope_1_patterns() {
        let s = Scope::parse(Some("jev.key, github.*\n\tother"));
        assert!(s.covers("jev.key"));
        assert!(s.covers("github.token"));
        assert!(s.covers("github.a.b"));
        assert!(!s.covers("github"));
        assert!(!s.covers("githubx.token"));
        assert!(s.covers("other"));
        assert!(!s.covers("jev.key2"));
        assert!(!s.covers("jev"));
        assert_eq!(
            s.whole_keys(),
            vec!["jev.key".to_string(), "other".to_string()]
        );

        let all = Scope::parse(Some("*"));
        assert!(all.covers("anything.at.all"));
        assert!(!all.covers("Bad"));
        assert!(all.whole_keys().is_empty());

        for nothing in [
            None,
            Some(""),
            Some("JEV.KEY"),
            Some("jev.**"),
            Some("*.key"),
            Some("jev*"),
        ] {
            let s = Scope::parse(nothing);
            assert!(!s.covers("jev.key"), "{nothing:?}");
            assert!(s.whole_keys().is_empty(), "{nothing:?}");
        }
    }
}
