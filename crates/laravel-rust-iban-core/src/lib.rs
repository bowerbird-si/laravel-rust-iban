//! Framework-free operations on International Bank Account Numbers.

mod checksum;
mod country;
mod format;
mod iban;
mod national;
mod suggestions;

pub use checksum::{
    checksum_string_replace, find_checksum, mod97_10, mod97_10_checksum, set_checksum, verify_checksum,
};
pub use country::{Country, countries, country};
pub use format::{to_human_format, to_machine_format, to_obfuscated_format};
pub use iban::{Iban, IbanParts, parts, verify, verify_strict};
pub use national::{NationalCheck, find_national_checksum, set_national_checksum, verify_national_checksum};
pub use suggestions::mistranscription_suggestions;

/// An input or validation error. Messages omit account data.
///
/// ```
/// use laravel_rust_iban_core::{Error, find_checksum};
/// assert_eq!(find_checksum(""), Err(Error::InvalidLength));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// The original input exceeds the byte limit.
    InputTooLong,
    /// Strict input contains a byte other than an uppercase letter or digit.
    NotMachineFormat,
    /// The input has an invalid number of electronic characters.
    InvalidLength,
    /// The input has a malformed header or BBAN.
    InvalidStructure,
    /// The country prefix has no registry entry.
    UnknownCountry,
    /// The decimal check digit pair lies outside 02 through 98.
    NonCanonicalCheckDigits,
    /// The check digits fail MOD 97-10.
    InvalidCheckDigits,
    /// National check digits cannot be computed for this account.
    UnsupportedNationalCheck,
    /// The account fails or cannot satisfy the national algorithm.
    InvalidNationalCheckDigits,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InputTooLong => "IBAN input exceeds 1024 bytes",
            Self::NotMachineFormat => "IBAN must use electronic format",
            Self::InvalidLength => "IBAN input has an invalid length",
            Self::InvalidStructure => "IBAN input has an invalid structure",
            Self::UnknownCountry => "IBAN country is unsupported",
            Self::NonCanonicalCheckDigits => "IBAN check digits must be between 02 and 98",
            Self::InvalidCheckDigits => "IBAN check digits are invalid",
            Self::UnsupportedNationalCheck => "IBAN national check is unsupported",
            Self::InvalidNationalCheckDigits => "IBAN national check digits are invalid",
        })
    }
}

impl std::error::Error for Error {}

fn check_raw_length(input: &str) -> Result<(), Error> {
    if input.len() > 1024 {
        return Err(Error::InputTooLong);
    }
    Ok(())
}
