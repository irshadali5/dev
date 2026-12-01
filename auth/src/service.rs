use chrono::{Duration, Utc};
use database::repositories::UserRepository;
use database::DatabaseConnection;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::crypto::{verify_password, CryptoError};

#[derive(Error, Debug)]
pub enum AuthError {
    #[error("Database error: {0}")]
    Database(String),
    #[error("Invalid credentials")]
    InvalidCredentials,
    #[error("JWT error: {0}")]
    Jwt(#[from] jsonwebtoken::errors::Error),
    #[error("Crypto error: {0}")]
    Crypto(#[from] CryptoError),
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid,
    pub role: String,
    pub exp: usize,
}

pub struct AuthService {
    repo: UserRepository,
    jwt_secret: String,
}

impl AuthService {
    pub fn new(conn: DatabaseConnection, jwt_secret: String) -> Self {
        Self {
            repo: UserRepository::new(conn),
            jwt_secret,
        }
    }

    pub async fn login(&self, email: &str, password: &str) -> Result<String, AuthError> {
        let user = self
            .repo
            .get_user_by_email(email)
            .await
            .map_err(|e| AuthError::Database(e.to_string()))?
            .ok_or(AuthError::InvalidCredentials)?;

        verify_password(password, &user.password_hash)?;

        let expiration = Utc::now()
            .checked_add_signed(Duration::days(7))
            .ok_or(AuthError::InvalidCredentials)?
            .timestamp();

        let claims = Claims {
            sub: user.id,
            role: user.role,
            exp: expiration.max(0) as usize,
        };

        let token = encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )?;

        Ok(token)
    }


    pub fn issue_token(&self, user_id: Uuid, role: &str) -> Result<String, AuthError> {
        let expiration = Utc::now()
            .checked_add_signed(Duration::days(7))
            .ok_or(AuthError::InvalidCredentials)?
            .timestamp();

        let claims = Claims {
            sub: user_id,
            role: role.to_string(),
            exp: expiration.max(0) as usize,
        };

        let token = encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(self.jwt_secret.as_bytes()),
        )?;

        Ok(token)
    }

    pub fn verify_token(&self, token: &str) -> Result<Claims, AuthError> {
        let validation = Validation::new(Algorithm::HS256);
        let token_data = decode::<Claims>(
            token,
            &DecodingKey::from_secret(self.jwt_secret.as_bytes()),
            &validation,
        )?;

        Ok(token_data.claims)
    }
}
