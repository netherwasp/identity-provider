use crate::key_manager::{ECJWK, JWK, JWKS, PubKeySets, RSAJWK};
use base64::prelude::*;
use openssl::{
    bn::{BigNum, BigNumContext},
    ec::{EcGroup, EcKey},
    nid::Nid,
    pkey::PKey,
    rand::rand_bytes,
    rsa::Rsa,
};
use serde_json::json;
use sha3::{Digest, Sha3_256};
use std::{
    collections::HashSet,
    error, fs,
    io::BufWriter,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};
#[derive(Debug, Clone)]
pub struct KeyWorker {
    base_dir: &'static str,
    alg_supported: Vec<&'static str>,
}

impl KeyWorker {
    pub fn new(base_dir: &'static str, alg_supported: Vec<&'static str>) -> Self {
        Self {
            base_dir,
            alg_supported,
        }
    }

    pub fn generate(&self) -> Result<(), Box<dyn error::Error>> {
        fs::create_dir_all(format!("{}/private", self.base_dir))?;
        fs::create_dir_all(format!("{}/public", self.base_dir))?;
        for alg in self.alg_supported.clone().into_iter() {
            let kid = self.find_kid(alg).unwrap_or_else(|| {
                Sha3_256::digest(
                    json!({"creation": SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("System time before UNIX EPOCH!")
                .as_millis(), "alg": alg})
                    .to_string(),
                )
                .to_vec()
                .chunks_exact(16)
                .map(|c| {
                    let num = u128::from_be_bytes(c.try_into().unwrap());
                    format!("{:0>22}", base62::encode(num))
                })
                .collect()
            });
            let priv_key_path_string = format!("{}/private/{}_{}.pem", self.base_dir, alg, kid);
            let pub_key_path_string = format!("{}/public/{}_{}.pem", self.base_dir, alg, kid);
            let secret_path_string = format!("{}/private/{}_{}.key", self.base_dir, alg, kid);
            match alg {
                "RS256" | "RSA-OAEP-256" => {
                    let pkey = if Path::new(priv_key_path_string.as_str()).exists() {
                        tracing::info!("{} private key already exists, loading it", alg);
                        let priv_pem = fs::read(priv_key_path_string.as_str())?;
                        PKey::private_key_from_pem(&priv_pem)?
                    } else {
                        tracing::info!("{} generating a new keypair", alg);
                        let rsa = Rsa::generate(2048)?;
                        let pkey = PKey::from_rsa(rsa)?;
                        tracing::info!("{} generating private key", alg);
                        fs::write(
                            priv_key_path_string.as_str(),
                            pkey.private_key_to_pem_pkcs8()?,
                        )?;
                        pkey
                    };
                    if !Path::new(pub_key_path_string.as_str()).exists() {
                        tracing::info!("{} generating public key", alg);
                        fs::write(pub_key_path_string.as_str(), pkey.public_key_to_pem()?)?;
                    }
                }

                "HS256" | "A128KW" => {
                    if !Path::new(secret_path_string.as_str()).exists() {
                        tracing::info!("{} secret generating...", alg);

                        let mut secret = vec![0u8; if alg == "A128KW" { 16 } else { 32 }];
                        rand_bytes(&mut secret)?;
                        fs::write(secret_path_string.as_str(), secret)?;
                    } else {
                        tracing::info!("{} secret already exists, skipping generation", alg);
                    }
                }

                "ES256" => {
                    let pkey = if Path::new(priv_key_path_string.as_str()).exists() {
                        tracing::info!("{} private key already exists, loading it", alg);
                        let priv_pem = fs::read(priv_key_path_string.as_str())?;
                        PKey::private_key_from_pem(&priv_pem)?
                    } else {
                        tracing::info!("{} generating a new keypair", alg);
                        let ec_key = EcKey::generate(
                            &EcGroup::from_curve_name(Nid::X9_62_PRIME256V1)?.as_ref(),
                        )?;
                        let pkey = PKey::from_ec_key(ec_key)?;
                        tracing::info!("{} generating private key", alg);
                        fs::write(
                            priv_key_path_string.as_str(),
                            pkey.private_key_to_pem_pkcs8()?,
                        )?;
                        pkey
                    };

                    if !Path::new(pub_key_path_string.as_str()).exists() {
                        tracing::info!("{} generating public key", alg);
                        fs::write(pub_key_path_string.as_str(), pkey.public_key_to_pem()?)?;
                    }
                }
                _ => {
                    tracing::warn!("unsupported key algorithm: {}", alg);
                    return Err(format!("unsupported key algorithm: {}", alg).into());
                }
            }
        }

        self.create_jwks()?;
        self.generate_secret()?;
        Ok(())
    }

    pub fn create_jwks(&self) -> Result<(), Box<dyn error::Error>> {
        let jwks_path = Path::new(self.base_dir).join("jwks.json");
        let public_key_path = Path::new(self.base_dir).join("public");

        let mut public_key_sets: Vec<PubKeySets> = Vec::new();
        for entry in fs::read_dir(public_key_path)?.flatten() {
            let path = entry.path();
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let Some((alg, kid)) = stem.split_once('_') else {
                continue;
            };
            public_key_sets.push(PubKeySets {
                alg: alg.to_owned(),
                kid: kid.to_owned(),
                bytes: fs::read(&path)?,
            });
        }
        public_key_sets.sort_by(|a, b| a.kid.cmp(&b.kid));

        let expected_kids: HashSet<String> =
            public_key_sets.iter().map(|k| k.kid.clone()).collect();

        if is_jwks_up_to_date(&jwks_path, &expected_kids) {
            tracing::info!("jwks.json is already up to date");
            return Ok(());
        }

        let keys = public_key_sets
            .iter()
            .map(|key_set| match key_set.alg.as_str() {
                "RS256" => {
                    let pkey = Rsa::public_key_from_pem(&key_set.bytes)?;
                    Ok(JWK::RSA(RSAJWK {
                        kty: "RSA".to_string(),
                        r#use: "sig".to_string(),
                        kid: key_set.kid.clone(),
                        alg: key_set.alg.clone(),
                        n: BASE64_URL_SAFE_NO_PAD.encode(pkey.n().to_vec()),
                        e: BASE64_URL_SAFE_NO_PAD.encode(pkey.e().to_vec()),
                    }))
                }
                "RSA-OAEP-256" => {
                    let pkey = Rsa::public_key_from_pem(&key_set.bytes)?;
                    Ok(JWK::RSA(RSAJWK {
                        kty: "RSA".to_string(),
                        r#use: "enc".to_string(),
                        kid: key_set.kid.clone(),
                        alg: key_set.alg.clone(),
                        n: BASE64_URL_SAFE_NO_PAD.encode(pkey.n().to_vec()),
                        e: BASE64_URL_SAFE_NO_PAD.encode(pkey.e().to_vec()),
                    }))
                }
                "ES256" => {
                    let pkey = EcKey::public_key_from_pem(&key_set.bytes)?;
                    let mut ctx = BigNumContext::new()?;
                    let mut x = BigNum::new()?;
                    let mut y = BigNum::new()?;
                    pkey.public_key()
                        .affine_coordinates(pkey.group(), &mut x, &mut y, &mut ctx)?;
                    Ok(JWK::EC(ECJWK {
                        kty: "EC".to_string(),
                        r#use: "sig".to_string(),
                        kid: key_set.kid.clone(),
                        alg: key_set.alg.clone(),
                        crv: "P-256".to_string(),
                        x: BASE64_URL_SAFE_NO_PAD.encode(x.to_vec()),
                        y: BASE64_URL_SAFE_NO_PAD.encode(y.to_vec()),
                    }))
                }
                _ => {
                    tracing::warn!("unsupported key algorithm: {}", key_set.alg);
                    return Err(format!("unsupported key algorithm: {}", key_set.alg).into());
                }
            })
            .collect::<Result<Vec<JWK>, Box<dyn error::Error>>>()?;

        let file = fs::File::create(format!("{}/jwks.json", self.base_dir))?;
        let writer = BufWriter::new(file);

        serde_json::to_writer_pretty(writer, &JWKS { keys })?;

        Ok(())
    }

    pub fn load_keys(
        &self,
        alg: &str,
    ) -> Result<(String, Vec<u8>, Vec<u8>), Box<dyn error::Error>> {
        let kid = self
            .find_kid(alg)
            .ok_or(format!("No algorithm found {alg}"))?;
        let priv_pem = fs::read(format!("{}/private/{}_{}.pem", self.base_dir, alg, kid))?;
        let pub_pem = fs::read(format!("{}/public/{}_{}.pem", self.base_dir, alg, kid))?;
        Ok((kid, priv_pem, pub_pem))
    }

    fn generate_secret(&self) -> Result<(), Box<dyn error::Error>> {
        tracing::info!("Generating Secret");
        let secret_key_path = format!("{}/private/pepper.key", self.base_dir);
        if Path::new(&secret_key_path).exists() {
            tracing::info!("Secret already created.");
            return Ok(());
        }

        let ec_key = EcKey::generate(&EcGroup::from_curve_name(Nid::X9_62_PRIME256V1)?.as_ref())?;
        let pkey = PKey::from_ec_key(ec_key)?;
        fs::write(secret_key_path.as_str(), pkey.private_key_to_pem_pkcs8()?)?;
        Ok(())
    }

    fn find_kid(&self, alg: &str) -> Option<String> {
        ["public", "private"].iter().find_map(|dir| {
            fs::read_dir(format!("{}/{}", self.base_dir, dir))
                .ok()?
                .flatten()
                .find_map(|e| {
                    let p = e.path();
                    let (a, kid) = p.file_stem()?.to_str()?.split_once('_')?;
                    (a == alg).then(|| kid.to_owned())
                })
        })
    }
}

pub fn load_secret(base_dir: &Path) -> Result<Vec<u8>, Box<dyn error::Error>> {
    let secret_key_path = base_dir.join("private").join("pepper.key");
    let secret = PKey::private_key_from_pem(&std::fs::read(secret_key_path)?)?
        .private_key_to_der()
        .map_err(|e| format!("Failed to load secret {e:?}"))?;
    Ok(secret)
}

fn is_jwks_up_to_date(jwks_path: &Path, expected_kids: &HashSet<String>) -> bool {
    let Ok(content) = fs::read_to_string(jwks_path) else {
        return false;
    };
    let Ok(jwks) = serde_json::from_str::<JWKS>(&content) else {
        return false;
    };

    let jwks_kids: HashSet<String> = jwks.keys.into_iter().map(|k| k.kid().to_owned()).collect();

    // True only if the exact same set of keys exists in both places
    !expected_kids.is_empty() && jwks_kids == *expected_kids
}
