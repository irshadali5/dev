use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use moka::sync::Cache;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use thiserror::Error;
use uuid::Uuid;
use webauthn_rs::prelude::{
    AuthenticationResult, CreationChallengeResponse, CredentialID, DiscoverableAuthentication,
    DiscoverableKey, Passkey, PasskeyAuthentication, PasskeyRegistration, PublicKeyCredential,
    RegisterPublicKeyCredential, RequestChallengeResponse, Url, Webauthn, WebauthnBuilder,
    WebauthnError,
};

#[derive(Error, Debug)]
pub enum WebAuthnServiceError {
    #[error("Invalid Relying Party configuration: {0}")]
    InvalidConfig(String),
    #[error("WebAuthn error: {0}")]
    WebAuthn(#[from] WebauthnError),
    #[error("Challenge expired or invalid")]
    ChallengeExpired,
    #[error("No registered passkeys found")]
    NoPasskeys,
    #[error("Credential lookup failed: {0}")]
    Lookup(String),
    #[error("Serialization error: {0}")]
    Serialization(String),
}

#[derive(Clone)]
struct PendingRegistration {
    user_id: Uuid,
    label: String,
    state: PasskeyRegistration,
}

#[derive(Clone)]
enum PendingAuthentication {
    Scoped {
        user_id: Uuid,
        email: String,
        state: PasskeyAuthentication,
    },
    Discoverable {
        state: DiscoverableAuthentication,
    },
}

pub struct WebAuthnService {
    webauthn: Webauthn,
    reg_cache: Cache<String, PendingRegistration>,
    auth_cache: Cache<String, PendingAuthentication>,
}

/// Derives `(rp_id, rp_origin)` from `site_url` with optional env var overrides
/// (`WEBAUTHN_RP_ID`, `WEBAUTHN_RP_ORIGIN`) and a localhost dev fallback.
pub fn parse_rp_config(
    site_url: &str,
    rp_id_override: Option<&str>,
    rp_origin_override: Option<&str>,
) -> Result<(String, Url), WebAuthnServiceError> {
    let origin_raw = rp_origin_override
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| {
            let trimmed = site_url.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        })
        .unwrap_or("http://localhost:3000");

    let rp_origin = Url::parse(origin_raw)
        .or_else(|_| Url::parse("http://localhost:3000"))
        .map_err(|e| WebAuthnServiceError::InvalidConfig(e.to_string()))?;

    let derived_id = rp_origin
        .host_str()
        .filter(|h| !h.is_empty())
        .unwrap_or("localhost")
        .to_string();

    let rp_id = rp_id_override
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or(derived_id);

    Ok((rp_id, rp_origin))
}

pub fn encode_credential_id(cred_id: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(cred_id)
}

impl WebAuthnService {
    pub fn from_config(site_url: &str, rp_name: &str) -> Result<Self, WebAuthnServiceError> {
        let rp_id_env = std::env::var("WEBAUTHN_RP_ID").ok();
        let rp_origin_env = std::env::var("WEBAUTHN_RP_ORIGIN").ok();
        let (rp_id, rp_origin) =
            parse_rp_config(site_url, rp_id_env.as_deref(), rp_origin_env.as_deref())?;
        Self::new_with_ttl(&rp_id, &rp_origin, rp_name, Duration::from_secs(240))
    }

    pub fn new_with_ttl(
        rp_id: &str,
        rp_origin: &Url,
        rp_name: &str,
        ttl: Duration,
    ) -> Result<Self, WebAuthnServiceError> {
        let builder = WebauthnBuilder::new(rp_id, rp_origin)
            .map_err(|e| WebAuthnServiceError::InvalidConfig(e.to_string()))?
            .rp_name(rp_name);
        let webauthn = builder
            .build()
            .map_err(|e| WebAuthnServiceError::InvalidConfig(e.to_string()))?;

        let reg_cache = Cache::builder()
            .max_capacity(1_000)
            .time_to_live(ttl)
            .build();
        let auth_cache = Cache::builder()
            .max_capacity(1_000)
            .time_to_live(ttl)
            .build();

        Ok(Self {
            webauthn,
            reg_cache,
            auth_cache,
        })
    }

    pub fn start_registration(
        &self,
        user_id: Uuid,
        email: &str,
        label: &str,
        existing_credentials: &[Passkey],
    ) -> Result<(String, CreationChallengeResponse), WebAuthnServiceError> {
        let exclude: Vec<CredentialID> = existing_credentials
            .iter()
            .map(|p| p.cred_id().clone())
            .collect();
        let exclude_opt = if exclude.is_empty() {
            None
        } else {
            Some(exclude)
        };

        let (ccr, state) =
            self.webauthn
                .start_passkey_registration(user_id, email, email, exclude_opt)?;

        let challenge_id = Uuid::new_v4().to_string();
        self.reg_cache.insert(
            challenge_id.clone(),
            PendingRegistration {
                user_id,
                label: label.to_string(),
                state,
            },
        );

        Ok((challenge_id, ccr))
    }

    pub fn finish_registration(
        &self,
        challenge_id: &str,
        reg: &RegisterPublicKeyCredential,
    ) -> Result<(Uuid, String, Passkey), WebAuthnServiceError> {
        let pending = self
            .reg_cache
            .remove(challenge_id)
            .ok_or(WebAuthnServiceError::ChallengeExpired)?;

        let passkey = self
            .webauthn
            .finish_passkey_registration(reg, &pending.state)?;

        Ok((pending.user_id, pending.label, passkey))
    }

    pub fn start_scoped_authentication(
        &self,
        user_id: Uuid,
        email: &str,
        creds: &[Passkey],
    ) -> Result<(String, RequestChallengeResponse), WebAuthnServiceError> {
        if creds.is_empty() {
            return Err(WebAuthnServiceError::NoPasskeys);
        }
        let (rcr, state) = self.webauthn.start_passkey_authentication(creds)?;
        let challenge_id = Uuid::new_v4().to_string();
        self.auth_cache.insert(
            challenge_id.clone(),
            PendingAuthentication::Scoped {
                user_id,
                email: email.to_string(),
                state,
            },
        );
        Ok((challenge_id, rcr))
    }

    pub fn start_discoverable_authentication(
        &self,
    ) -> Result<(String, RequestChallengeResponse), WebAuthnServiceError> {
        let (rcr, state) = self.webauthn.start_discoverable_authentication()?;
        let challenge_id = Uuid::new_v4().to_string();
        self.auth_cache.insert(
            challenge_id.clone(),
            PendingAuthentication::Discoverable { state },
        );
        Ok((challenge_id, rcr))
    }

    /// Completes either a scoped or discoverable passkey authentication.
    /// `lookup_by_cred_id` resolves a base64url credential ID into `(user_id, Passkey)`.
    pub fn finish_authentication<F>(
        &self,
        challenge_id: &str,
        auth_cred: &PublicKeyCredential,
        lookup_by_cred_id: F,
    ) -> Result<(Uuid, String, AuthenticationResult), WebAuthnServiceError>
    where
        F: FnOnce(&str) -> Result<Option<(Uuid, Passkey)>, String>,
    {
        let pending = self
            .auth_cache
            .remove(challenge_id)
            .ok_or(WebAuthnServiceError::ChallengeExpired)?;

        match pending {
            PendingAuthentication::Scoped {
                user_id,
                email: _,
                state,
            } => {
                let auth_result = self
                    .webauthn
                    .finish_passkey_authentication(auth_cred, &state)?;
                let cred_id_b64 = encode_credential_id(auth_result.cred_id().as_ref());
                Ok((user_id, cred_id_b64, auth_result))
            }
            PendingAuthentication::Discoverable { state } => {
                let (_user_uuid, raw_cred_id) =
                    self.webauthn.identify_discoverable_authentication(auth_cred)?;
                let cred_id_b64 = encode_credential_id(raw_cred_id);
                let (user_id, passkey) = lookup_by_cred_id(&cred_id_b64)
                    .map_err(WebAuthnServiceError::Lookup)?
                    .ok_or(WebAuthnServiceError::NoPasskeys)?;

                let auth_result = self.webauthn.finish_discoverable_authentication(
                    auth_cred,
                    state,
                    &[DiscoverableKey::from(passkey)],
                )?;
                Ok((user_id, cred_id_b64, auth_result))
            }
        }
    }
}

static GLOBAL_WEBAUTHN: OnceLock<Arc<WebAuthnService>> = OnceLock::new();

pub fn global_webauthn_service() -> Result<Arc<WebAuthnService>, WebAuthnServiceError> {
    if let Some(svc) = GLOBAL_WEBAUTHN.get() {
        return Ok(Arc::clone(svc));
    }
    let cfg = config::SiteConfig::load();
    let svc = Arc::new(WebAuthnService::from_config(&cfg.site_url, &cfg.short_name)?);
    let _ = GLOBAL_WEBAUTHN.set(Arc::clone(&svc));
    Ok(svc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_rp_config_from_site_url() {
        let (rp_id, origin) =
            parse_rp_config("https://irshadali.org", None, None).expect("parse site_url");
        assert_eq!(rp_id, "irshadali.org");
        assert_eq!(origin.as_str(), "https://irshadali.org/");
    }

    #[test]
    fn test_parse_rp_config_env_overrides() {
        let (rp_id, origin) = parse_rp_config(
            "https://irshadali.org",
            Some("localhost"),
            Some("http://localhost:3000"),
        )
        .expect("parse overrides");
        assert_eq!(rp_id, "localhost");
        assert_eq!(origin.as_str(), "http://localhost:3000/");
    }

    #[test]
    fn test_parse_rp_config_localhost_fallback() {
        let (rp_id, origin) = parse_rp_config("", None, None).expect("fallback");
        assert_eq!(rp_id, "localhost");
        assert_eq!(origin.as_str(), "http://localhost:3000/");
    }

    #[test]
    fn test_challenge_cache_expiration() {
        let origin = Url::parse("http://localhost:3000").unwrap();
        let svc = WebAuthnService::new_with_ttl(
            "localhost",
            &origin,
            "Test Admin",
            Duration::from_millis(40),
        )
        .expect("build service");

        let (cid, _ccr) = svc
            .start_registration(Uuid::new_v4(), "admin@example.com", "Test Key", &[])
            .expect("start reg");
        assert!(svc.reg_cache.get(&cid).is_some());

        std::thread::sleep(Duration::from_millis(80));
        svc.reg_cache.run_pending_tasks();
        assert!(svc.reg_cache.get(&cid).is_none());
    }
}
