use std::{
    collections::HashMap,
    error,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use josekit::{
    jws::{ES256, JwsHeader, JwsSigner, JwsVerifier, RS256},
    jwt::{self, JwtPayload, encode_with_signer},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::key_manager::KeyWorker;

#[derive(Debug, Clone)]
pub struct TokenSigners(Arc<HashMap<&'static str, Signer>>);

impl TokenSigners {
    pub fn new<const N: usize>(
        kw: &KeyWorker,
        algs: [&'static str; N],
    ) -> Result<Self, Box<dyn error::Error>> {
        let mut signers_map = HashMap::new();
        for alg in algs {
            signers_map.insert(alg, Signer::new(&kw, alg)?);
        }
        Ok(Self(Arc::new(signers_map)))
    }
    pub fn get(&self, alg: &'static str) -> Option<&Signer> {
        self.0.get(alg)
    }
}

#[derive(Debug, Clone)]
pub struct Signer {
    header: JwsHeader,
    private_key: Arc<dyn JwsSigner>,
    public_key: Arc<dyn JwsVerifier>,
}

impl Signer {
    pub fn new(kw: &KeyWorker, alg: &'static str) -> Result<Self, Box<dyn error::Error>> {
        let (kid, priv_pem, pub_pem) = kw.load_keys(alg)?;
        let (private_key, public_key): (Arc<dyn JwsSigner>, Arc<dyn JwsVerifier>) = match alg {
            "ES256" => (
                Arc::new(ES256.signer_from_pem(priv_pem.clone())?),
                Arc::new(ES256.verifier_from_pem(pub_pem.clone())?),
            ),
            "RS256" => (
                Arc::new(RS256.signer_from_pem(priv_pem.clone())?),
                Arc::new(RS256.verifier_from_pem(pub_pem.clone())?),
            ),
            _ => return Err(format!("unsupported signing alg: {alg}").into()),
        };
        let mut header = JwsHeader::new();
        header.set_algorithm(alg.to_string());
        header.set_token_type("JWT");
        header.set_key_id(kid);

        Ok(Self {
            header,
            private_key,
            public_key,
        })
    }

    pub fn sign<T: Serialize>(&self, claims: T) -> Result<String, Box<dyn error::Error>> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let Value::Object(mut map) =
            json!({ "iss": "cyclops_identifier", "iat": now,"nbf": now, "exp": now + 900})
        else {
            return Err("Header Claim not an object".into());
        };
        let Value::Object(caller) = serde_json::to_value(claims)? else {
            return Err("claims must serialize to a JSON object".into());
        };
        map.extend(caller);
        let payload = JwtPayload::from_map(map)?;
        Ok(encode_with_signer(
            &payload,
            &self.header,
            &*self.private_key,
        )?)
    }

    pub fn unsign<T: DeserializeOwned>(&self, jwt: &str) -> Result<T, Box<dyn error::Error>> {
        let (payload, _header) = jwt::decode_with_verifier(jwt, &*self.public_key)?;
        let now = SystemTime::now();
        if let Some(exp) = payload.expires_at() {
            if exp <= now {
                return Err("token expired".into());
            }
        }
        if let Some(nbf) = payload.not_before() {
            if nbf > now {
                return Err("token not yet valid".into());
            }
        }
        let map: serde_json::Map<String, Value> = payload.into();
        Ok(serde_json::from_value(Value::Object(map))?)
    }
}
