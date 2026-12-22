#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(raw) = std::str::from_utf8(data) {
        let caps = revo_runtime::Capabilities::default();
        let span = revo_source::Span::default();
        let _ = revo_stdlib::call_stdlib(
            "json_parse",
            vec![revo_runtime::Value::Text(raw.to_string())],
            &caps,
            span,
        );
        let _ = revo_stdlib::call_stdlib(
            "csv_parse",
            vec![revo_runtime::Value::Text(raw.to_string())],
            &caps,
            span,
        );
        let _ = revo_stdlib::validate_http_url(raw);
    }
});
