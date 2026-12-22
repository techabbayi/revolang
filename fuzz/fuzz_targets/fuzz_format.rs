#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(src) = std::str::from_utf8(data) {
        let formatted = revo_format::format_source(src);
        let _ = revo_format::format_source(&formatted);
    }
});
