//! A fixture consumer of the vault's read interface (TECHNICAL 2): it reports what the vault
//! answers, for the live test and the demo.
wit_bindgen::generate!({ path: "../wit", world: "consumer-scoped", generate_all });

use exports::mods::consumer_scoped::probe::Guest;
use mods::vault::read;

struct Mod;

impl Guest for Mod {
    async fn get(key: String) -> String {
        match read::get(key).await {
            Ok(value) => format!("ok:{value}"),
            Err(read::Error::NotFound) => "err:not-found".into(),
            Err(read::Error::NotInScope) => "err:not-in-scope".into(),
            Err(read::Error::BadKey) => "err:bad-key".into(),
        }
    }

    async fn keys() -> Vec<String> {
        read::keys().await
    }
}

export!(Mod);
