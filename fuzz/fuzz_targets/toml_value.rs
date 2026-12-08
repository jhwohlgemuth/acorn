#![no_main]
use acorn_core::util::{decode_toml_value, encode_toml_value};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = core::str::from_utf8(data) {
        if let Ok(value) = decode_toml_value(text) {
            let encoded = encode_toml_value(&value).expect("decoded TOML has no nulls and encodes");
            assert_eq!(decode_toml_value(&encoded).expect("encoded TOML decodes"), value);
        }
    }
});
