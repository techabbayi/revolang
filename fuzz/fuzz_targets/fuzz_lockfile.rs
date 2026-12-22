#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(raw) = std::str::from_utf8(data) {
        let _ = serde_json::from_str::<revo_package_manager::Lockfile>(raw);
        let _ = serde_json::from_str::<revo_package_manager::PackageManifest>(raw);
    }
});
