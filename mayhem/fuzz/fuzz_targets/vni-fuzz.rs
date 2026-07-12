#![no_main]

use libfuzzer_sys::fuzz_target;

// VNI input-method transform over arbitrary text (same code path as the
// original vni-fuzz harness; vni::transform_buffer still exists upstream).
fuzz_target!(|in_string: &str| {
    let mut result = String::new();
    vi::vni::transform_buffer(in_string.chars(), &mut result);
});
