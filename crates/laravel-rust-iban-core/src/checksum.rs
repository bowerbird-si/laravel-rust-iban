use std::fmt::Write as _;

use crate::{Error, check_raw_length, to_machine_format};

/// Checks the international check digits and header, regardless of registry membership.
/// PHP: `iban_verify_checksum()`.
///
/// ```
/// assert!(laravel_rust_iban_core::verify_checksum("BE68539007547034"));
/// ```
pub fn verify_checksum(input: &str) -> bool {
    to_machine_format(input)
        .and_then(|machine| {
            let (country, digits, bban) = header(&machine)?;
            validate_checksum(country, digits, bban)
        })
        .is_ok()
}

/// Computes the international check digits, replacing the existing pair.
/// PHP: `iban_find_checksum()`.
///
/// ```
/// assert_eq!(laravel_rust_iban_core::find_checksum("BE00539007547034")?, "68");
/// # Ok::<(), laravel_rust_iban_core::Error>(())
/// ```
pub fn find_checksum(input: &str) -> Result<String, Error> {
    let machine = to_machine_format(input)?;
    let (country, _, bban) = header(&machine)?;
    Ok(compute_digits(country, bban))
}

/// Returns electronic text with the international check digits recalculated.
/// PHP: `iban_set_checksum()`.
///
/// ```
/// assert_eq!(laravel_rust_iban_core::set_checksum("be99 5390 0754 7034")?, "BE68539007547034");
/// # Ok::<(), laravel_rust_iban_core::Error>(())
/// ```
pub fn set_checksum(input: &str) -> Result<String, Error> {
    let machine = to_machine_format(input)?;
    let (country, _, bban) = header(&machine)?;
    Ok(format!("{country}{}{bban}", compute_digits(country, bban)))
}

/// Replaces uppercase letters with their decimal MOD 97-10 values.
/// PHP: `iban_checksum_string_replace()`.
///
/// ```
/// assert_eq!(laravel_rust_iban_core::checksum_string_replace("A0Z")?, "10035");
/// # Ok::<(), laravel_rust_iban_core::Error>(())
/// ```
pub fn checksum_string_replace(input: &str) -> Result<String, Error> {
    check_raw_length(input)?;
    let mut output = String::with_capacity(input.len());
    for ch in input.chars() {
        if ch.is_ascii_uppercase() {
            let _ = write!(output, "{}", ch as u8 - b'A' + 10);
        } else {
            output.push(ch);
        }
    }
    Ok(output)
}

/// Tests whether the decimal string has a remainder of 1.
/// PHP: `iban_mod97_10()`.
///
/// ```
/// assert!(laravel_rust_iban_core::mod97_10("00098"));
/// ```
pub fn mod97_10(input: &str) -> bool {
    mod97_10_checksum(input) == Ok(1)
}

/// Computes the remainder modulo 97 of up to 1024 decimal digits.
/// PHP: `iban_mod97_10_checksum()`.
///
/// ```
/// assert_eq!(laravel_rust_iban_core::mod97_10_checksum("00098")?, 1);
/// # Ok::<(), laravel_rust_iban_core::Error>(())
/// ```
pub fn mod97_10_checksum(input: &str) -> Result<u8, Error> {
    check_raw_length(input)?;
    if input.is_empty() {
        return Err(Error::InvalidLength);
    }
    if !input.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(Error::InvalidStructure);
    }
    Ok(remainder(input.bytes()))
}

pub(crate) fn header(machine: &str) -> Result<(&str, &str, &str), Error> {
    if !(5..=34).contains(&machine.len()) {
        return Err(Error::InvalidLength);
    }
    let country = &machine[..2];
    if !country.bytes().all(|byte| byte.is_ascii_uppercase()) {
        return Err(Error::InvalidStructure);
    }
    Ok((country, &machine[2..4], &machine[4..]))
}

pub(crate) fn validate_checksum(country: &str, digits: &str, bban: &str) -> Result<(), Error> {
    if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(Error::InvalidStructure);
    }
    if !("02"..="98").contains(&digits) {
        return Err(Error::NonCanonicalCheckDigits);
    }
    if remainder(bban.bytes().chain(country.bytes()).chain(digits.bytes())) != 1 {
        return Err(Error::InvalidCheckDigits);
    }
    Ok(())
}

pub(crate) fn compute_digits(country: &str, bban: &str) -> String {
    let remainder = remainder(bban.bytes().chain(country.bytes()).chain(*b"00"));
    format!("{:02}", 98 - remainder)
}

pub(crate) fn remainder(electronic: impl Iterator<Item = u8>) -> u8 {
    electronic.fold(0_u16, |remainder, byte| {
        let (scale, value) = if byte.is_ascii_uppercase() {
            (100, byte - b'A' + 10)
        } else {
            (10, byte - b'0')
        };
        (scale * remainder + u16::from(value)) % 97
    }) as u8
}
