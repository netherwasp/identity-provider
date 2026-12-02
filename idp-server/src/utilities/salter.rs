use std::{env, path::Path};

use crate::key_manager::load_secret;
use argon2::{Argon2, Params, PasswordHash, PasswordHasher, PasswordVerifier};
use base64::{Engine as _, engine::general_purpose::STANDARD_NO_PAD};
use password_hash::phc::SaltString;
use sha3::{Digest, Sha3_256};

#[derive(Debug, Clone)]
pub struct Salter {
    secret: Vec<u8>,
}

impl Salter {
    pub fn new() -> Result<Self, String> {
        let key_path = env::var("KEY_PATH").expect("Missing KEY_PATH");
        let secret =
            load_secret(Path::new(&key_path)).map_err(|e| format!("Failed to load secret: {e}"))?;
        Ok(Self { secret })
    }

    fn argon2_builder(&self) -> Result<Argon2<'_>, String> {
        Argon2::new_with_secret(
            &self.secret,
            argon2::Algorithm::Argon2id,
            argon2::Version::V0x13,
            Params::default(),
        )
        .map_err(|e| format!("Argon2 init error: {e}"))
    }

    pub fn hash(&self, password_hash: String) -> Result<String, String> {
        // let password = STANDARD_NO_PAD.encode(Sha3_256::digest(password_hash).to_vec());

        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|e| format!("RNG error: {e}"))?;
        let salt = SaltString::from_b64(&STANDARD_NO_PAD.encode(Sha3_256::digest(bytes).to_vec()))
            .map_err(|e| format!("Salt error: {e}"))?;
        self.argon2_builder()?
            .hash_password_with_salt(password_hash.as_bytes(), salt.as_bytes())
            .map(|h| h.to_string())
            .map_err(|e| format!("Password hashing failed: {e:?}"))
    }

    pub fn verify(&self, password_hash: String, salt: String) -> Result<bool, String> {
        let parsed = PasswordHash::new(&salt).map_err(|_| "Invalid credentials".to_string())?;

        if self
            .argon2_builder()?
            .verify_password(password_hash.as_bytes(), &parsed)
            .map_err(|_| "Invalid credentials".to_string())
            .is_ok()
        {
            Ok(true)
        } else {
            Ok(false)
        }
    }

    pub fn test(&self) {
        let raw_password = STANDARD_NO_PAD.encode(Sha3_256::digest("testing......!!!!!").to_vec());
        tracing::info!("raw_password: {raw_password:?}");
        let stored = self.hash(raw_password.clone()).unwrap_or_default();
        tracing::info!("stored: {stored:?}");
        let verify = self.verify(raw_password, stored).unwrap_or_default();
        tracing::info!("verified: {verify:?}")
    }
}

// pub fn hash(password: String) -> Result<String, String> {
//     let key_path = env::var("KEY_PATH").expect("Missing KEY_PATH");
//     let secret = load_secret(Path::new(&key_path)).expect("Missing base directory");
//     let argon2 = Argon2::new_with_secret(
//         &secret,
//         argon2::Algorithm::Argon2id,
//         argon2::Version::V0x13,
//         Params::default(),
//     )
//     .expect("Argon2 failed to load");

//     let pass_raw = STANDARD_NO_PAD.encode(Sha3_256::digest(password).to_vec());

//     let mut bytes = [0u8; 32];
//     getrandom::fill(&mut bytes).map_err(|e| format!("RNG error: {e}"))?;
//     let salt = SaltString::from_b64(&STANDARD_NO_PAD.encode(Sha3_256::digest(bytes).to_vec()))
//         .map_err(|e| format!("Salt error: {e}"))?;

//     let password_hash = argon2
//         .hash_password_with_salt(pass_raw.as_bytes(), salt.as_bytes())
//         .map_err(|e| format!("Password hashing failed: {e:?}"))?
//         .to_string();
//     Ok(password_hash)
// }

// pub fn verify(password: String, password_hash: String) -> Result<(), String> {
//     let key_path = env::var("KEY_PATH").expect("Missing KEY_PATH");
//     let secret = load_secret(Path::new(&key_path)).expect("Missing base directory");
//     let argon2 = Argon2::new_with_secret(
//         &secret,
//         argon2::Algorithm::Argon2id,
//         argon2::Version::V0x13,
//         Params::default(),
//     )
//     .expect("Argon2 failed to load");

//     let parsed_hash = PasswordHash::new(&password_hash).map_err(|e| format!("Passowrd Hash error: {e:?}"))?;

//     let res = argon2.verify_password(password.as_bytes(), &parsed_hash).map_err(|e| format!("Password Verifier error: {e:?}"))?
// }
