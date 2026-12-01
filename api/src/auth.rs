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

