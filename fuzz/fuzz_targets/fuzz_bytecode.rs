#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(module) = serde_json::from_slice::<revo_bytecode::BytecodeModule>(data) {
        let _ = revo_bytecode::validate_module(&module);
    }
});
