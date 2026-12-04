#![no_main]

use laravel_rust_iban_core::{Error, to_human_format, to_machine_format, to_obfuscated_format};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let input = String::from_utf8_lossy(bytes);
    match to_machine_format(&input) {
        Ok(machine) => {
            assert!(input.len() <= 1024);
            assert!(machine.len() <= input.len());
            assert!(
                machine
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
            );
            match to_obfuscated_format(&input) {
                Ok(masked) => {
                    let electronic: Vec<_> = masked.bytes().filter(|&byte| byte != b' ').collect();
                    assert!(machine.len() >= 6);
                    assert_eq!(electronic.len(), machine.len());
                    assert_eq!(&electronic[..2], &machine.as_bytes()[..2]);
                    let tail = machine.len() - 4;
                    assert_eq!(&electronic[tail..], &machine.as_bytes()[tail..]);
                    assert!(electronic[2..tail].iter().all(|&byte| byte == b'*'));
                }
                Err(error) => {
                    assert_eq!(error, Error::InvalidLength);
                    assert!(machine.len() < 6);
                }
            }
        }
        Err(error) => {
            assert_eq!(error, Error::InputTooLong);
            assert!(input.len() > 1024);
        }
    }
    let _ = to_human_format(&input);
});
