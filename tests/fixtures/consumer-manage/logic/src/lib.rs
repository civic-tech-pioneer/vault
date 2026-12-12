//! A mod caller that proves the vault refuses manage outside its own page (TECHNICAL 2, 6).
wit_bindgen::generate!({ path: "../wit", world: "consumer-manage", generate_all });

use exports::mods::consumer_manage::probe::Guest;
use mods::vault::manage;

struct Mod;

impl Guest for Mod {
    async fn set(key: String, value: String) -> String {
        match manage::set(key, value).await {
            Ok(()) => "ok".into(),
            Err(manage::ManageError::NotPage) => "err:not-page".into(),
            Err(manage::ManageError::BadKey) => "err:bad-key".into(),
            Err(manage::ManageError::BadValue) => "err:bad-value".into(),
            Err(manage::ManageError::NotTyped) => "err:not-typed".into(),
        }
    }
}

export!(Mod);
