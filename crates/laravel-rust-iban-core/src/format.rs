use crate::{Error, check_raw_length};

/// Converts pasted input to uppercase electronic form without validating it.
/// PHP: `iban_to_machine_format()`.
///
/// ```
/// use laravel_rust_iban_core::to_machine_format;
/// assert_eq!(to_machine_format("iban: be68 5390 0754 7034")?, "BE68539007547034");
/// # Ok::<(), laravel_rust_iban_core::Error>(())
/// ```
pub fn to_machine_format(input: &str) -> Result<String, Error> {
    check_raw_length(input)?;
    let upper = input
        .trim_start_matches([' ', '\t', '\n', '\r', '\u{b}', '\0'])
        .to_ascii_uppercase();
    let body = upper
        .strip_prefix("IIBAN")
        .or_else(|| upper.strip_prefix("IBAN"))
        .unwrap_or(&upper);
    Ok(body
        .bytes()
        .filter(u8::is_ascii_alphanumeric)
        .map(char::from)
        .collect())
}

/// Removes ASCII spaces and groups electronic text by four characters.
/// Use electronic input for defined behavior. PHP: `iban_to_human_format()`.
///
/// ```
/// use laravel_rust_iban_core::to_human_format;
/// assert_eq!(to_human_format("NO9386011117947")?, "NO93 8601 1117 947");
/// # Ok::<(), laravel_rust_iban_core::Error>(())
/// ```
pub fn to_human_format(input: &str) -> Result<String, Error> {
    check_raw_length(input)?;
    Ok(group(input.chars().filter(|&ch| ch != ' ')))
}

pub(crate) fn group(chars: impl Iterator<Item = char>) -> String {
    let mut result = String::new();
    for (index, ch) in chars.enumerate() {
        if index != 0 && index % 4 == 0 {
            result.push(' ');
        }
        result.push(ch);
    }
    result
}

/// Masks everything except the first two and last four electronic characters.
/// PHP: `iban_to_obfuscated_format()`.
///
/// ```
/// use laravel_rust_iban_core::to_obfuscated_format;
/// assert_eq!(to_obfuscated_format("BE68539007547034")?, "BE** **** **** 7034");
/// # Ok::<(), laravel_rust_iban_core::Error>(())
/// ```
pub fn to_obfuscated_format(input: &str) -> Result<String, Error> {
    let input = to_machine_format(input)?;
    if input.len() < 6 {
        return Err(Error::InvalidLength);
    }
    Ok(obfuscate(&input))
}

pub(crate) fn obfuscate(machine: &str) -> String {
    let mask = 2..machine.len().saturating_sub(4);
    group(
        machine
            .chars()
            .enumerate()
            .map(|(index, ch)| if mask.contains(&index) { '*' } else { ch }),
    )
}
