pub mod webauthn;
pub mod crypto;
pub mod service;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_hash_and_verify() {
        let hash = crypto::hash_password("correct-horse-battery-staple")
            .expect("password hashing should succeed");
        assert!(crypto::verify_password("correct-horse-battery-staple", &hash).is_ok());
        assert!(crypto::verify_password("wrong-password", &hash).is_err());
    }

    #[test]
    fn test_invalid_jwt_rejected() {
        let conn = database::get_in_memory_db().expect("in-memory db");
        let svc = service::AuthService::new(conn, "test-secret".to_string());
        assert!(svc.verify_token("not.a.valid.jwt").is_err());
    }
}
