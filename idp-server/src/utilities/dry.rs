use axum::{
    body::Body,
    http::{HeaderValue, Response, header::SET_COOKIE},
};
use base64::prelude::*;
use serde_json::json;
use sha3::{Digest, Sha3_256};
use std::time::SystemTime;
use uuid::{ContextV7, Timestamp, Uuid};

use std::time::UNIX_EPOCH;

pub fn set_cookie(
    response: &mut Response<Body>,
    key: &str,
    value: &str,
    path: &str,
    max_age: usize,
) {
    response.headers_mut().append(
        SET_COOKIE,
        format!("{key}={value}; HttpOnly; SameSite-Lax; Path={path}; Max-Age={max_age}")
            .parse::<HeaderValue>()
            .unwrap(),
    );
}

pub fn generate_rand(size: usize) -> String {
    let mut nonce_bytes = vec![0u128; size];
    rand::fill(&mut nonce_bytes[..]);
    let nonce = nonce_bytes
        .iter()
        .fold(0u128, |acc, &value| (acc << 8) | value as u128);
    nonce.to_string()
}

pub fn parse_cookie(cookie: &str, key: &str) -> Option<String> {
    cookie.split(";").find_map(|c| {
        let mut parts = c.trim().splitn(2, "=");
        match (parts.next(), parts.next()) {
            (Some(part_key), Some(part_value)) if part_key == key => Some(part_value.to_string()),
            _ => None,
        }
    })
}

pub fn auth_nonce() -> String {
    let current = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    BASE64_STANDARD_NO_PAD.encode(Sha3_256::digest(
        json!([generate_rand(32), current]).to_string(),
    ))
}

pub fn generate_ref() -> String {
    let context = ContextV7::new();
    let id = Uuid::new_v7(Timestamp::now(&context));
    BASE64_STANDARD_NO_PAD.encode(Sha3_256::digest(id.to_string()))
}
