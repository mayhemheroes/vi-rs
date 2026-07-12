#![no_main]

use libfuzzer_sys::fuzz_target;

use vi::parsing;

// Word/vowel parsing over arbitrary text. Ported from the original
// parsing-fuzz harness: upstream removed parse_word; parse_syllable is its
// replacement (full-word nom parser). parse_vowel is unchanged.
fuzz_target!(|data: (u8, &str)| {
    let (opt, in_string) = data;
    match opt % 4 {
        0 => {
            let _ = parsing::parse_syllable(in_string);
        }
        1 => {
            let _ = parsing::parse_vowel(in_string);
        }
        2 => {
            let _ = parsing::extract_letter_modifications(in_string);
        }
        _ => {
            let _ = parsing::extract_tone(in_string);
        }
    }
});
