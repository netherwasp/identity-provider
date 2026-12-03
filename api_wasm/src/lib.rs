use wasm_bindgen::prelude::*;
mod api_client;
mod shared;
use api_client::{ApiClient, clear_csrf, get_csrf, set_csrf};

use shared::interfaces::{AuthLogin, CsrfJson};

use crate::shared::interfaces::AuthRegister;

const HOST_IDP: &str = "http://127.0.0.1:3000";
const HOST_AUTH: &str = "http://127.0.0.1:4000";

#[wasm_bindgen]
pub async fn ensure_csrf() -> Result<String, String> {
    if let Some(token) = get_csrf() {
        return Ok(token);
    }

    let api = ApiClient::new(HOST_IDP);
    match api.with_cookie().get_csrf().await {
        Ok((_, Some(token))) => {
            set_csrf(token.clone());
            Ok(token)
        }
        Ok((_, None)) => Err("No X-CSRF-Token in response header".into()),
        Err(e) => {
            clear_csrf();
            Err(e)
        }
    }
}

#[wasm_bindgen]
pub async fn login_request(json_string: &str) -> Result<JsValue, JsValue> {
    let api = ApiClient::new(HOST_IDP);

    match serde_json::from_str::<AuthLogin>(json_string) {
        Ok(mut auth_json) => {
            let response = api
                .with_cookie()
                .with_csrf()
                .await?
                .request(
                    "POST",
                    "/auth/login",
                    Some(
                        serde_json::to_string::<AuthLogin>(&auth_json.hash_password())
                            .map_err(|e| {
                                JsValue::from_str(&format!(
                                    "Failed to serialize login payload: {e:?}"
                                ))
                            })?
                            .as_str(),
                    ),
                )
                .await?;

            Ok(response.into())
        }
        _ => Err(format!("Failed to parse login payload").into()),
    }
}

#[wasm_bindgen]
pub async fn registration_request(json_string: &str) -> Result<JsValue, JsValue> {
    let api = ApiClient::new(HOST_IDP);
    match serde_json::from_str::<AuthRegister>(json_string) {
        Ok(mut auth_json) => {
            let response = api
                .with_cookie()
                .with_csrf()
                .await?
                .request(
                    "POST",
                    "/auth/register",
                    Some(
                        serde_json::to_string::<AuthRegister>(&auth_json.hash_password())
                            .map_err(|e| {
                                JsValue::from_str(&format!(
                                    "Failed to serialize register payload: {e:?}"
                                ))
                            })?
                            .as_str(),
                    ),
                )
                .await?;
            Ok(response.into())
        }
        _ => Err(format!("Failed to parse register payload").into()),
    }
}
