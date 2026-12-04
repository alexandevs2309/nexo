#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = basilisco::evaluador::http_parsear_request_bytes(data, 1024 * 1024);
});
