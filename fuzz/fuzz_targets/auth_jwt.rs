#![no_main]

use auth::service::AuthService;
use libfuzzer_sys::fuzz_target;
use std::sync::OnceLock;

static AUTH_SVC: OnceLock<AuthService> = OnceLock::new();

fuzz_target!(|data: &[u8]| {
    if let Ok(token) = std::str::from_utf8(data) {
        let svc = AUTH_SVC.get_or_init(|| {
            let conn = database::get_in_memory_db().expect("in-memory db");
            AuthService::new(conn, "fuzz-test-secret-key".to_string())
        });
        let _ = svc.verify_token(token);
    }
});
