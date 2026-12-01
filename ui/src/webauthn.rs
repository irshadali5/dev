/// Pure-Rust base64url (no padding) encoder/decoder + WASM WebAuthn browser bridge.
/// Complies with `#![forbid(unsafe_code)]` on both SSR and WASM targets.

const B64_ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub fn b64url_encode(input: &[u8]) -> String {
    let mut out = String::with_capacity((input.len() * 4 + 2) / 3);
    let mut i = 0;
    while i + 3 <= input.len() {
        let n = ((input[i] as u32) << 16) | ((input[i + 1] as u32) << 8) | (input[i + 2] as u32);
        out.push(B64_ALPHABET[((n >> 18) & 63) as usize] as char);
        out.push(B64_ALPHABET[((n >> 12) & 63) as usize] as char);
        out.push(B64_ALPHABET[((n >> 6) & 63) as usize] as char);
        out.push(B64_ALPHABET[(n & 63) as usize] as char);
        i += 3;
    }
    let rem = input.len() - i;
    if rem == 1 {
        let n = (input[i] as u32) << 16;
        out.push(B64_ALPHABET[((n >> 18) & 63) as usize] as char);
        out.push(B64_ALPHABET[((n >> 12) & 63) as usize] as char);
    } else if rem == 2 {
        let n = ((input[i] as u32) << 16) | ((input[i + 1] as u32) << 8);
        out.push(B64_ALPHABET[((n >> 18) & 63) as usize] as char);
        out.push(B64_ALPHABET[((n >> 12) & 63) as usize] as char);
        out.push(B64_ALPHABET[((n >> 6) & 63) as usize] as char);
    }
    out
}

pub fn b64url_decode(input: &str) -> Result<Vec<u8>, String> {
    let clean: Vec<u8> = input
        .bytes()
        .filter(|b| !b.is_ascii_whitespace() && *b != b'=')
        .collect();
    let mut out = Vec::with_capacity((clean.len() * 3) / 4);
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;
    for b in clean {
        let val = match b {
            b'A'..=b'Z' => (b - b'A') as u32,
            b'a'..=b'z' => (b - b'a' + 26) as u32,
            b'0'..=b'9' => (b - b'0' + 52) as u32,
            b'-' | b'+' => 62,
            b'_' | b'/' => 63,
            _ => return Err(format!("Invalid base64url byte: {}", b)),
        };
        buf = (buf << 6) | val;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xFF) as u8);
        }
    }
    Ok(out)
}

#[cfg(not(feature = "ssr"))]
fn b64url_to_uint8array(raw: &str) -> Result<js_sys::Uint8Array, String> {
    let bytes = b64url_decode(raw)?;
    Ok(js_sys::Uint8Array::from(bytes.as_slice()))
}

#[cfg(not(feature = "ssr"))]
fn array_buffer_to_b64url(buf: &js_sys::ArrayBuffer) -> String {
    let bytes = js_sys::Uint8Array::new(buf).to_vec();
    b64url_encode(&bytes)
}

#[cfg(not(feature = "ssr"))]
fn convert_cred_list_ids(public_key: &wasm_bindgen::JsValue, key_name: &str) -> Result<(), String> {
    use wasm_bindgen::JsValue;
    let list_val = js_sys::Reflect::get(public_key, &JsValue::from_str(key_name))
        .unwrap_or(JsValue::UNDEFINED);
    if js_sys::Array::is_array(&list_val) {
        let arr = js_sys::Array::from(&list_val);
        for i in 0..arr.length() {
            let item = arr.get(i);
            if let Ok(id_val) = js_sys::Reflect::get(&item, &JsValue::from_str("id")) {
                if let Some(id_str) = id_val.as_string() {
                    let bytes = b64url_to_uint8array(&id_str)?;
                    let _ = js_sys::Reflect::set(&item, &JsValue::from_str("id"), &bytes);
                }
            }
        }
    }
    Ok(())
}

#[cfg(not(feature = "ssr"))]
fn js_error_to_string(err: wasm_bindgen::JsValue) -> String {
    if let Some(s) = err.as_string() {
        return s;
    }
    if let Ok(msg) = js_sys::Reflect::get(&err, &wasm_bindgen::JsValue::from_str("message")) {
        if let Some(s) = msg.as_string() {
            return s;
        }
    }
    "Passkey operation was cancelled or is not supported by this browser.".to_string()
}

/// Calls `navigator.credentials.create(options)` in WASM and returns JSON compatible with
/// `webauthn_rs::prelude::RegisterPublicKeyCredential`.
pub async fn create_passkey_credential(options_json: &str) -> Result<String, String> {
    #[cfg(not(feature = "ssr"))]
    {
        use wasm_bindgen::{JsCast, JsValue};
        use wasm_bindgen_futures::JsFuture;

        let window = web_sys::window().ok_or_else(|| "Browser window unavailable.".to_string())?;
        let credentials = window.navigator().credentials();

        let parsed = js_sys::JSON::parse(options_json).map_err(js_error_to_string)?;
        let public_key = js_sys::Reflect::get(&parsed, &JsValue::from_str("publicKey"))
            .map_err(js_error_to_string)?;
        if public_key.is_undefined() || public_key.is_null() {
            return Err("Missing publicKey in registration challenge.".to_string());
        }

        if let Some(ch) = js_sys::Reflect::get(&public_key, &JsValue::from_str("challenge"))
            .ok()
            .and_then(|v| v.as_string())
        {
            let arr = b64url_to_uint8array(&ch)?;
            let _ = js_sys::Reflect::set(&public_key, &JsValue::from_str("challenge"), &arr);
        }

        if let Ok(user_obj) = js_sys::Reflect::get(&public_key, &JsValue::from_str("user")) {
            if let Some(uid) = js_sys::Reflect::get(&user_obj, &JsValue::from_str("id"))
                .ok()
                .and_then(|v| v.as_string())
            {
                let arr = b64url_to_uint8array(&uid)?;
                let _ = js_sys::Reflect::set(&user_obj, &JsValue::from_str("id"), &arr);
            }
        }

        convert_cred_list_ids(&public_key, "excludeCredentials")?;

        let creation_opts: web_sys::CredentialCreationOptions = parsed
            .dyn_into()
            .map_err(|_| "Failed to construct CredentialCreationOptions.".to_string())?;

        let promise = credentials
            .create_with_options(&creation_opts)
            .map_err(js_error_to_string)?;
        let cred_val = JsFuture::from(promise).await.map_err(js_error_to_string)?;
        let pk_cred: web_sys::PublicKeyCredential = cred_val
            .dyn_into()
            .map_err(|_| "Browser did not return a PublicKeyCredential.".to_string())?;

        let response: web_sys::AuthenticatorAttestationResponse = pk_cred
            .response()
            .dyn_into()
            .map_err(|_| "Invalid AuthenticatorAttestationResponse.".to_string())?;

        let payload = serde_json::json!({
            "id": pk_cred.id(),
            "rawId": array_buffer_to_b64url(&pk_cred.raw_id()),
            "type": pk_cred.type_(),
            "response": {
                "attestationObject": array_buffer_to_b64url(&response.attestation_object()),
                "clientDataJSON": array_buffer_to_b64url(&response.client_data_json()),
            },
            "extensions": {}
        });
        serde_json::to_string(&payload).map_err(|e| e.to_string())
    }
    #[cfg(feature = "ssr")]
    {
        let _ = options_json;
        Err("Passkey registration is only available in the browser.".to_string())
    }
}

/// Calls `navigator.credentials.get(options)` in WASM and returns JSON compatible with
/// `webauthn_rs::prelude::PublicKeyCredential`.
pub async fn get_passkey_credential(options_json: &str) -> Result<String, String> {
    #[cfg(not(feature = "ssr"))]
    {
        use wasm_bindgen::{JsCast, JsValue};
        use wasm_bindgen_futures::JsFuture;

        let window = web_sys::window().ok_or_else(|| "Browser window unavailable.".to_string())?;
        let credentials = window.navigator().credentials();

        let parsed = js_sys::JSON::parse(options_json).map_err(js_error_to_string)?;
        let public_key = js_sys::Reflect::get(&parsed, &JsValue::from_str("publicKey"))
            .map_err(js_error_to_string)?;
        if public_key.is_undefined() || public_key.is_null() {
            return Err("Missing publicKey in authentication challenge.".to_string());
        }

        if let Some(ch) = js_sys::Reflect::get(&public_key, &JsValue::from_str("challenge"))
            .ok()
            .and_then(|v| v.as_string())
        {
            let arr = b64url_to_uint8array(&ch)?;
            let _ = js_sys::Reflect::set(&public_key, &JsValue::from_str("challenge"), &arr);
        }

        convert_cred_list_ids(&public_key, "allowCredentials")?;

        let req_opts: web_sys::CredentialRequestOptions = parsed
            .dyn_into()
            .map_err(|_| "Failed to construct CredentialRequestOptions.".to_string())?;

        let promise = credentials
            .get_with_options(&req_opts)
            .map_err(js_error_to_string)?;
        let cred_val = JsFuture::from(promise).await.map_err(js_error_to_string)?;
        let pk_cred: web_sys::PublicKeyCredential = cred_val
            .dyn_into()
            .map_err(|_| "Browser did not return a PublicKeyCredential.".to_string())?;

        let response: web_sys::AuthenticatorAssertionResponse = pk_cred
            .response()
            .dyn_into()
            .map_err(|_| "Invalid AuthenticatorAssertionResponse.".to_string())?;

        let user_handle = response
            .user_handle()
            .map(|buf| array_buffer_to_b64url(&buf));

        let payload = serde_json::json!({
            "id": pk_cred.id(),
            "rawId": array_buffer_to_b64url(&pk_cred.raw_id()),
            "type": pk_cred.type_(),
            "response": {
                "authenticatorData": array_buffer_to_b64url(&response.authenticator_data()),
                "clientDataJSON": array_buffer_to_b64url(&response.client_data_json()),
                "signature": array_buffer_to_b64url(&response.signature()),
                "userHandle": user_handle,
            },
            "extensions": {}
        });
        serde_json::to_string(&payload).map_err(|e| e.to_string())
    }
    #[cfg(feature = "ssr")]
    {
        let _ = options_json;
        Err("Passkey login is only available in the browser.".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_b64url_roundtrip() {
        let samples: &[&[u8]] = &[b"", b"a", b"ab", b"abc", b"hello-webauthn-passkey!"];
        for s in samples {
            let enc = b64url_encode(s);
            assert!(!enc.contains('='));
            let dec = b64url_decode(&enc).expect("decode");
            assert_eq!(dec.as_slice(), *s);
        }
    }
}
