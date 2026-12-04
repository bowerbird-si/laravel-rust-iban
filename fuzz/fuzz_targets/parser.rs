#![no_main]

use laravel_rust_iban_core::{
    Iban, NationalCheck, find_checksum, find_national_checksum, mistranscription_suggestions,
    set_national_checksum, verify_national_checksum,
};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let input = String::from_utf8_lossy(bytes);
    if let Ok(parsed) = Iban::parse(&input) {
        assert_eq!(Iban::parse_strict(parsed.as_ref()).as_ref(), Ok(&parsed));
        assert_eq!(Iban::parse(&parsed.human_format()).as_ref(), Ok(&parsed));
        assert_eq!(parsed.country().iban_length() as usize, parsed.as_ref().len());
        let _ = parsed.parts();
        let _ = parsed.national_check();
        let _ = parsed.with_national_check_digits();
    }
    let _ = find_checksum(&input);
    let _ = find_national_checksum(&input);
    let _ = verify_national_checksum(&input);
    if let Ok(repaired) = set_national_checksum(&input) {
        let iban = Iban::parse_strict(&repaired).expect("national repair yields an electronic IBAN");
        assert_eq!(iban.national_check(), NationalCheck::Valid);
    }
    assert!(
        mistranscription_suggestions(&input)
            .iter()
            .all(|value| Iban::parse_strict(value).is_ok())
    );
});
