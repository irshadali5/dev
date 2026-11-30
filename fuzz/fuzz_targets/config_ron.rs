#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(raw) = std::str::from_utf8(data) {
        let _ = ron::from_str::<config::SiteConfig>(raw);
        let _ = ron::from_str::<domain::models::HomeConfig>(raw);
        let _ = ron::from_str::<domain::models::UsesConfig>(raw);
        let _ = ron::from_str::<domain::models::SiteProfile>(raw);
    }
});
