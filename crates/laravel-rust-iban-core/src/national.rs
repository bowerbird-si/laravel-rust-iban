use crate::{
    Country, Error, Iban,
    checksum::{compute_digits, remainder},
    iban::registered_parts,
    to_machine_format,
};

/// Whether the BBAN satisfies its national check algorithm.
/// PHP: `iban_verify_nationalchecksum()`.
///
/// ```
/// use laravel_rust_iban_core::{NationalCheck, verify_national_checksum};
/// assert_eq!(verify_national_checksum("BE68539007547034"), Ok(NationalCheck::Valid));
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[non_exhaustive]
pub enum NationalCheck {
    /// The national check passes.
    Valid,
    /// The national check fails.
    Invalid,
    /// No algorithm applies to this account.
    Unsupported,
}

impl Iban {
    /// Checks the national algorithm. PHP: `iban_verify_nationalchecksum()`.
    ///
    /// ```
    /// use laravel_rust_iban_core::{Iban, NationalCheck};
    /// let iban = Iban::parse("BE68539007547034")?;
    /// assert_eq!(iban.national_check(), NationalCheck::Valid);
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn national_check(&self) -> NationalCheck {
        verdict(self.country(), self.bban())
    }

    /// Returns a new IBAN with national and international check digits recalculated.
    /// PHP: `iban_set_nationalchecksum()`.
    ///
    /// ```
    /// use laravel_rust_iban_core::{Iban};
    /// let iban = Iban::parse("BE68539007547034")?;
    /// assert_eq!(iban.with_national_check_digits()?, iban);
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn with_national_check_digits(&self) -> Result<Self, Error> {
        Self::parse_strict(&replace(self.country(), self.bban())?)
    }
}

/// Checks the national algorithm independently of international MOD 97-10.
/// PHP: `iban_verify_nationalchecksum()`.
///
/// ```
/// use laravel_rust_iban_core::{NationalCheck, verify_national_checksum};
/// assert_eq!(verify_national_checksum("BE00539007547034"), Ok(NationalCheck::Valid));
/// ```
pub fn verify_national_checksum(input: &str) -> Result<NationalCheck, Error> {
    let machine = to_machine_format(input)?;
    let (country, _, bban) = registered_parts(&machine)?;
    Ok(verdict(country, bban))
}

/// Returns the expected national check digits. PHP: `iban_find_nationalchecksum()`.
///
/// ```
/// assert_eq!(laravel_rust_iban_core::find_national_checksum("BE68539007547000")?, "34");
/// # Ok::<(), laravel_rust_iban_core::Error>(())
/// ```
pub fn find_national_checksum(input: &str) -> Result<String, Error> {
    let machine = to_machine_format(input)?;
    let (country, _, bban) = registered_parts(&machine)?;
    expected_digits(country.code(), bban)
}

/// Returns electronic text with corrected national and international check digits.
/// PHP: `iban_set_nationalchecksum()`.
///
/// ```
/// assert_eq!(laravel_rust_iban_core::set_national_checksum("BE00539007547000")?, "BE68539007547034");
/// # Ok::<(), laravel_rust_iban_core::Error>(())
/// ```
pub fn set_national_checksum(input: &str) -> Result<String, Error> {
    let machine = to_machine_format(input)?;
    let (country, _, bban) = registered_parts(&machine)?;
    replace(country, bban)
}

fn replace(country: &Country, bban: &str) -> Result<String, Error> {
    let mut bban = bban.to_owned();
    if country.code() == "NL" {
        match verdict(country, &bban) {
            NationalCheck::Valid => {}
            NationalCheck::Invalid => return Err(Error::InvalidNationalCheckDigits),
            NationalCheck::Unsupported => return Err(Error::UnsupportedNationalCheck),
        }
    } else {
        let digits = expected_digits(country.code(), &bban)?;
        let range = country
            .national_check_digits_range()
            .ok_or(Error::UnsupportedNationalCheck)?;
        bban.replace_range(range, &digits);
    }
    let code = country.code();
    Ok(format!("{code}{}{bban}", compute_digits(code, &bban)))
}

fn verdict(country: &Country, bban: &str) -> NationalCheck {
    let valid = match country.code() {
        "NL" => {
            let account = &bban.as_bytes()[4..];
            if account.starts_with(b"000") {
                return NationalCheck::Unsupported;
            }
            weighted(account, &[10, 9, 8, 7, 6, 5, 4, 3, 2, 1]).is_multiple_of(11)
        }
        "SK" => {
            let bytes = bban.as_bytes();
            weighted(&bytes[4..10], &[10, 5, 8, 4, 2, 1]).is_multiple_of(11)
                && weighted(&bytes[10..], &[6, 3, 7, 9, 10, 5, 8, 4, 2, 1]).is_multiple_of(11)
        }
        code => match expected_digits(code, bban) {
            Ok(digits) => {
                country
                    .national_check_digits_range()
                    .and_then(|range| bban.get(range))
                    == Some(digits.as_str())
            }
            Err(Error::InvalidNationalCheckDigits) => false,
            Err(_) => return NationalCheck::Unsupported,
        },
    };
    if valid {
        NationalCheck::Valid
    } else {
        NationalCheck::Invalid
    }
}

fn expected_digits(code: &str, bban: &str) -> Result<String, Error> {
    let bytes = bban.as_bytes();
    match code {
        "BE" => {
            let value = remainder(bytes[..10].iter().copied());
            Ok(format!("{:02}", if value == 0 { 97 } else { value }))
        }
        "ES" => {
            let weights = [1, 2, 4, 8, 5, 10, 9, 7, 3, 6];
            let key = |value| match 11 - value % 11 {
                11 => 0,
                10 => 1,
                key => key,
            };
            let bank_branch = key(weighted(&bytes[..8], &weights[2..]));
            let account = key(weighted(&bytes[10..], &weights));
            Ok(format!("{bank_branch}{account}"))
        }
        "FR" | "MC" => {
            const LETTER_VALUES: &[u8; 26] = b"12345678912345678923456789";
            let body = bytes[..21].iter().map(|&byte| {
                if byte.is_ascii_uppercase() {
                    LETTER_VALUES[usize::from(byte - b'A')]
                } else {
                    byte
                }
            });
            Ok(format!("{:02}", 97 - remainder(body.chain(*b"00"))))
        }
        "IT" | "SM" => {
            const ODD: [u16; 26] = [
                1, 0, 5, 7, 9, 13, 15, 17, 19, 21, 2, 4, 18, 20, 11, 3, 6, 8, 12, 14, 16, 10, 22, 25, 24, 23,
            ];
            let sum: u16 = bytes[1..]
                .iter()
                .enumerate()
                .map(|(index, &byte)| {
                    let value = if byte.is_ascii_digit() {
                        byte - b'0'
                    } else {
                        byte - b'A'
                    };
                    if index.is_multiple_of(2) {
                        ODD[usize::from(value)]
                    } else {
                        u16::from(value)
                    }
                })
                .sum();
            Ok(char::from(b'A' + (sum % 26) as u8).to_string())
        }
        "ME" | "MK" | "PT" | "RS" | "SI" | "TL" => {
            let body = &bytes[..bytes.len() - 2];
            if !body.iter().all(u8::is_ascii_digit) {
                return Err(Error::UnsupportedNationalCheck);
            }
            Ok(format!(
                "{:02}",
                98 - remainder(body.iter().copied().chain(*b"00"))
            ))
        }
        "NO" => {
            if &bytes[4..6] == b"00" {
                return Err(Error::UnsupportedNationalCheck);
            }
            let sum = weighted(&bytes[..10], &[5, 4, 3, 2, 7, 6, 5, 4, 3, 2]);
            match (11 - sum % 11) % 11 {
                10 => Err(Error::InvalidNationalCheckDigits),
                key => Ok(key.to_string()),
            }
        }
        _ => Err(Error::UnsupportedNationalCheck),
    }
}

fn weighted(bytes: &[u8], weights: &[u16]) -> u16 {
    bytes
        .iter()
        .zip(weights)
        .map(|(&byte, &weight)| u16::from(byte - b'0') * weight)
        .sum()
}
