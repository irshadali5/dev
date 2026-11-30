#![no_main]

use libfuzzer_sys::fuzz_target;
use markdown::MarkdownService;

fuzz_target!(|data: &[u8]| {
    if let Ok(input) = std::str::from_utf8(data) {
        let _html = MarkdownService::parse_to_html(input);
    }
});
