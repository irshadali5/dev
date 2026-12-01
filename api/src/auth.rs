use leptos::*;

#[cfg(feature = "ssr")]
pub(crate) fn enforce_rate_limit(scope: &str, max_requests: u32, window_secs: u64) -> bool {
    use axum::http::request::Parts as RequestParts;
    let client_ip = use_context::<RequestParts>()
        .and_then(|parts| {
            parts
                .headers
                .get("x-forwarded-for")
                .or_else(|| parts.headers.get("x-real-ip"))
                .and_then(|v| v.to_str().ok())
                .map(|s| s.split(',').next().unwrap_or("unknown").trim().to_string())
        })
        .unwrap_or_else(|| "global".to_string());
    let key = format!("{}:{}", scope, client_ip);
    shared::RateLimiter::check(&key, max_requests, window_secs)
}

#[cfg(feature = "ssr")]
pub fn get_jwt_secret() -> String {
    use std::env;
    use std::sync::OnceLock;
    
    static SECRET: OnceLock<String> = OnceLock::new();
    
    SECRET.get_or_init(|| {
        match env::var("JWT_SECRET") {
            Ok(val) if !val.trim().is_empty() => val,
            _ => {
                eprintln!("WARNING: JWT_SECRET is not set; using an ephemeral random secret (sessions will reset on restart).");
                uuid::Uuid::new_v4().to_string()
            }
        }
    }).clone()
}

#[cfg(feature = "ssr")]
fn cookie_secure_flag() -> &'static str {
    match std::env::var("COOKIE_SECURE").ok().as_deref() {
        Some("true") | Some("1") => "; Secure",
        Some("false") | Some("0") => "",
        _ => {
            if config::SiteConfig::load().site_url.starts_with("https://") {
                "; Secure"
            } else {
                ""
            }
        }
    }
}

#[cfg(feature = "ssr")]
pub async fn verify_admin_claims() -> Result<auth::service::Claims, ServerFnError> {
    use auth::service::AuthService;
    use axum::http::request::Parts as RequestParts;
    use axum::http::header::COOKIE;

    let req_parts = use_context::<RequestParts>()
        .ok_or_else(|| ServerFnError::new("Request parts not found".to_string()))?;
        
    let mut token = None;
    if let Some(cookie_header) = req_parts.headers.get(COOKIE) {
        if let Ok(cookie_str) = cookie_header.to_str() {
            for cookie in cookie_str.split(';') {
                let cookie = cookie.trim();
                if cookie.starts_with("auth_token=") {
                    token = Some(cookie["auth_token=".len()..].to_string());
                    break;
                }
            }
        }
    }
    
    let token = token.ok_or_else(|| ServerFnError::new("Unauthorized".to_string()))?;
    
    let conn = expect_context::<database::DatabaseConnection>();
    let auth_service = AuthService::new(conn, get_jwt_secret());
    
    let claims = auth_service.verify_token(&token)
        .map_err(|_| ServerFnError::new("Invalid token".to_string()))?;
        
    if claims.role != "admin" {
        return Err(ServerFnError::new("Forbidden".to_string()));
    }
    
    Ok(claims)
}

#[cfg(feature = "ssr")]
pub async fn verify_admin() -> Result<(), ServerFnError> {
    verify_admin_claims().await.map(|_| ())
}

#[server(CheckAuth, "/api")]
pub async fn check_auth() -> Result<bool, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        Ok(verify_admin().await.is_ok())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(Login, "/api")]
pub async fn login(email: String, password: String) -> Result<bool, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        if !enforce_rate_limit("login", 10, 60) {
            return Err(ServerFnError::new("Too many login attempts. Please wait a minute.".to_string()));
        }
        use auth::service::AuthService;
        use leptos_axum::ResponseOptions;

        let conn = expect_context::<database::DatabaseConnection>();
        let secret = get_jwt_secret();
        
        let audit_repo = database::repositories::AuditRepository::new(conn.clone());
        let auth_service = AuthService::new(conn, secret);
        match auth_service.login(&email, &password).await {
            Ok(token) => {
                let _ = audit_repo.record_event("login", &email, "success").await;
                if let Some(resp_options) = use_context::<ResponseOptions>() {
                    let secure = cookie_secure_flag();
                    resp_options.insert_header(
                        axum::http::header::SET_COOKIE,
                        axum::http::HeaderValue::from_str(&format!(
                            "auth_token={}; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800{}",
                            token, secure
                        )).unwrap(),
                    );
                }
                let wants_html = use_context::<axum::http::request::Parts>()
                    .and_then(|parts| {
                        parts
                            .headers
                            .get(axum::http::header::ACCEPT)
                            .and_then(|v| v.to_str().ok())
                            .map(|accept| accept.contains("text/html"))
                    })
                    .unwrap_or(false);
                if wants_html {
                    leptos_axum::redirect("/admin");
                }
                Ok(true)
            },
            Err(e) => {
                let _ = audit_repo.record_event("login", &email, "failed").await;
                Err(ServerFnError::new(e.to_string()))
            }
        }
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(Logout, "/api")]
pub async fn logout() -> Result<bool, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        use leptos_axum::ResponseOptions;
        if let Some(resp_options) = use_context::<ResponseOptions>() {
            let secure = cookie_secure_flag();
            resp_options.insert_header(
                axum::http::header::SET_COOKIE,
                axum::http::HeaderValue::from_str(&format!(
                    "auth_token=; Path=/; HttpOnly; SameSite=Strict; Max-Age=0{}",
                    secure
                )).unwrap(),
            );
        }
        Ok(true)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(ChangePassword, "/api")]
pub async fn change_password(current_password: String, new_password: String) -> Result<bool, ServerFnError> {
    if new_password.len() < 8 {
        return Err(ServerFnError::new("New password must be at least 8 characters.".to_string()));
    }
    #[cfg(feature = "ssr")]
    {
        let claims = verify_admin_claims().await?;
        let conn = expect_context::<database::DatabaseConnection>();
        let repo = database::repositories::UserRepository::new(conn);
        let user = repo
            .get_user_by_id(claims.sub)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?
            .ok_or_else(|| ServerFnError::new("User not found".to_string()))?;

        auth::crypto::verify_password(&current_password, &user.password_hash)
            .map_err(|_| ServerFnError::new("Current password is incorrect.".to_string()))?;

        let new_hash = auth::crypto::hash_password(&new_password)
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        repo.update_password_hash(user.id, &new_hash)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit_repo = database::repositories::AuditRepository::new(
            expect_context::<database::DatabaseConnection>(),
        );
        let _ = audit_repo.record_event("change_password", &user.email, "success").await;
        Ok(true)
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}


#[server(BeginPasskeyRegistration, "/api")]
pub async fn begin_passkey_registration(
    label: String,
) -> Result<domain::models::PasskeyChallengeResponse, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let claims = verify_admin_claims().await?;
        let conn = expect_context::<database::DatabaseConnection>();
        let user_repo = database::repositories::UserRepository::new(conn.clone());
        let user = user_repo
            .get_user_by_id(claims.sub)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?
            .ok_or_else(|| ServerFnError::new("Admin user not found".to_string()))?;

        let pk_repo = database::repositories::PasskeyRepository::new(conn);
        let existing_records = pk_repo
            .list_for_user(user.id)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let existing_passkeys: Vec<webauthn_rs::prelude::Passkey> = existing_records
            .iter()
            .filter_map(|r| serde_json::from_str(&r.passkey_json).ok())
            .collect();

        let svc = auth::webauthn::global_webauthn_service()
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let clean_label = if label.trim().is_empty() {
            "Admin Passkey".to_string()
        } else {
            label.trim().to_string()
        };
        let (challenge_id, ccr) = svc
            .start_registration(user.id, &user.email, &clean_label, &existing_passkeys)
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        let options_json =
            serde_json::to_string(&ccr).map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(domain::models::PasskeyChallengeResponse {
            challenge_id,
            options_json,
        })
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = label;
        unreachable!()
    }
}

#[server(FinishPasskeyRegistration, "/api")]
pub async fn finish_passkey_registration(
    challenge_id: String,
    label: String,
    credential_json: String,
) -> Result<domain::models::PasskeySummary, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let claims = verify_admin_claims().await?;
        let reg: webauthn_rs::prelude::RegisterPublicKeyCredential =
            serde_json::from_str(&credential_json)
                .map_err(|e| ServerFnError::new(format!("Invalid credential JSON: {}", e)))?;

        let svc = auth::webauthn::global_webauthn_service()
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let (user_id, pending_label, passkey) = svc
            .finish_registration(&challenge_id, &reg)
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        if user_id != claims.sub {
            return Err(ServerFnError::new("Challenge user mismatch".to_string()));
        }

        let cred_id_b64 = auth::webauthn::encode_credential_id(passkey.cred_id().as_slice());
        let passkey_json =
            serde_json::to_string(&passkey).map_err(|e| ServerFnError::new(e.to_string()))?;
        let final_label = if label.trim().is_empty() {
            pending_label
        } else {
            label.trim().to_string()
        };

        let conn = expect_context::<database::DatabaseConnection>();
        let pk_repo = database::repositories::PasskeyRepository::new(conn.clone());
        let rec = pk_repo
            .insert_passkey(user_id, &cred_id_b64, &passkey_json, &final_label)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit
            .record_event("register_passkey", &final_label, "success")
            .await;

        Ok(domain::models::PasskeySummary {
            id: rec.id,
            label: rec.label,
            created_at: rec.created_at,
            last_used_at: rec.last_used_at,
        })
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (challenge_id, label, credential_json);
        unreachable!()
    }
}

#[server(ListMyPasskeys, "/api")]
pub async fn list_my_passkeys() -> Result<Vec<domain::models::PasskeySummary>, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let claims = verify_admin_claims().await?;
        let conn = expect_context::<database::DatabaseConnection>();
        let pk_repo = database::repositories::PasskeyRepository::new(conn);
        let list = pk_repo
            .list_for_user(claims.sub)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(list
            .into_iter()
            .map(|r| domain::models::PasskeySummary {
                id: r.id,
                label: r.label,
                created_at: r.created_at,
                last_used_at: r.last_used_at,
            })
            .collect())
    }
    #[cfg(not(feature = "ssr"))]
    {
        unreachable!()
    }
}

#[server(DeleteMyPasskey, "/api")]
pub async fn delete_my_passkey(id: String) -> Result<(), ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        let claims = verify_admin_claims().await?;
        let pk_id = uuid::Uuid::parse_str(id.trim())
            .map_err(|_| ServerFnError::new("Invalid passkey ID".to_string()))?;
        let conn = expect_context::<database::DatabaseConnection>();
        let pk_repo = database::repositories::PasskeyRepository::new(conn.clone());
        pk_repo
            .delete_for_user(pk_id, claims.sub)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;
        let audit = database::repositories::AuditRepository::new(conn);
        let _ = audit.record_event("delete_passkey", &id, "success").await;
        Ok(())
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = id;
        unreachable!()
    }
}

#[server(BeginPasskeyLogin, "/api")]
pub async fn begin_passkey_login(
    email: Option<String>,
) -> Result<domain::models::PasskeyChallengeResponse, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        if !enforce_rate_limit("login", 10, 60) {
            return Err(ServerFnError::new(
                "Too many login attempts. Please wait a minute.".to_string(),
            ));
        }
        let svc = auth::webauthn::global_webauthn_service()
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        let clean_email = email
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_lowercase);

        let (challenge_id, rcr) = if let Some(addr) = clean_email {
            let conn = expect_context::<database::DatabaseConnection>();
            let user_repo = database::repositories::UserRepository::new(conn.clone());
            let user = user_repo
                .get_user_by_email(&addr)
                .await
                .map_err(|e| ServerFnError::new(e.to_string()))?
                .ok_or_else(|| {
                    ServerFnError::new("No passkeys found for this account.".to_string())
                })?;

            let pk_repo = database::repositories::PasskeyRepository::new(conn);
            let records = pk_repo
                .list_for_user(user.id)
                .await
                .map_err(|e| ServerFnError::new(e.to_string()))?;
            let passkeys: Vec<webauthn_rs::prelude::Passkey> = records
                .iter()
                .filter_map(|r| serde_json::from_str(&r.passkey_json).ok())
                .collect();

            svc.start_scoped_authentication(user.id, &user.email, &passkeys)
                .map_err(|e| ServerFnError::new(e.to_string()))?
        } else {
            svc.start_discoverable_authentication()
                .map_err(|e| ServerFnError::new(e.to_string()))?
        };

        let options_json =
            serde_json::to_string(&rcr).map_err(|e| ServerFnError::new(e.to_string()))?;
        Ok(domain::models::PasskeyChallengeResponse {
            challenge_id,
            options_json,
        })
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = email;
        unreachable!()
    }
}

#[server(FinishPasskeyLogin, "/api")]
pub async fn finish_passkey_login(
    challenge_id: String,
    credential_json: String,
) -> Result<bool, ServerFnError> {
    #[cfg(feature = "ssr")]
    {
        if !enforce_rate_limit("login", 10, 60) {
            return Err(ServerFnError::new(
                "Too many login attempts. Please wait a minute.".to_string(),
            ));
        }
        use auth::service::AuthService;
        use leptos_axum::ResponseOptions;

        let auth_cred: webauthn_rs::prelude::PublicKeyCredential =
            serde_json::from_str(&credential_json)
                .map_err(|e| ServerFnError::new(format!("Invalid assertion JSON: {}", e)))?;

        let conn = expect_context::<database::DatabaseConnection>();
        let pk_repo = database::repositories::PasskeyRepository::new(conn.clone());
        let all_records = pk_repo
            .list_all()
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        let svc = auth::webauthn::global_webauthn_service()
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        let (user_id, cred_id_b64, auth_result) = svc
            .finish_authentication(&challenge_id, &auth_cred, |cid| {
                let found = all_records.iter().find(|r| r.credential_id == cid);
                match found {
                    Some(rec) => {
                        let pk: webauthn_rs::prelude::Passkey =
                            serde_json::from_str(&rec.passkey_json)
                                .map_err(|e| e.to_string())?;
                        Ok(Some((rec.user_id, pk)))
                    }
                    None => Ok(None),
                }
            })
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        // Update stored passkey counter & backup flags
        if let Some(rec) = all_records.iter().find(|r| r.credential_id == cred_id_b64) {
            if let Ok(mut pk) = serde_json::from_str::<webauthn_rs::prelude::Passkey>(&rec.passkey_json) {
                pk.update_credential(&auth_result);
                if let Ok(updated_json) = serde_json::to_string(&pk) {
                    let _ = pk_repo
                        .update_passkey_after_auth(&cred_id_b64, &updated_json)
                        .await;
                }
            }
        }

        let user_repo = database::repositories::UserRepository::new(conn.clone());
        let user = user_repo
            .get_user_by_id(user_id)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?
            .ok_or_else(|| ServerFnError::new("User account not found".to_string()))?;

        let auth_service = AuthService::new(conn.clone(), get_jwt_secret());
        let token = auth_service
            .issue_token(user.id, &user.role)
            .map_err(|e| ServerFnError::new(e.to_string()))?;

        let audit_repo = database::repositories::AuditRepository::new(conn);
        let _ = audit_repo
            .record_event("passkey_login", &user.email, "success")
            .await;

        if let Some(resp_options) = use_context::<ResponseOptions>() {
            let secure = cookie_secure_flag();
            resp_options.insert_header(
                axum::http::header::SET_COOKIE,
                axum::http::HeaderValue::from_str(&format!(
                    "auth_token={}; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800{}",
                    token, secure
                ))
                .unwrap(),
            );
        }

        Ok(true)
    }
    #[cfg(not(feature = "ssr"))]
    {
        let _ = (challenge_id, credential_json);
        unreachable!()
    }
}
