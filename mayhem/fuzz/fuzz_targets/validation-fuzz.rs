#![no_main]

use libfuzzer_sys::fuzz_target;

use vi::validation;

// Syllable validation over arbitrary text. Ported from the original
// validation-fuzz harness: upstream renamed is_valid_word -> is_valid_syllable.
fuzz_target!(|in_string: &str| {
    let _ = validation::is_valid_syllable(in_string);
});
