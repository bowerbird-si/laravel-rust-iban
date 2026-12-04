use std::{fmt, str::FromStr};

use crate::{
    Country, Error, check_raw_length,
    checksum::{header, validate_checksum},
    country,
    format::{group, obfuscate},
    to_machine_format,
};

/// An IBAN that passed country, structure and international check digit validation.
/// PHP: `PHP_IBAN\IBAN`.
///
/// ```
/// use laravel_rust_iban_core::Iban;
/// let iban: Iban = "be68 5390 0754 7034".parse()?;
/// assert_eq!(iban.to_string(), "BE68539007547034");
/// # Ok::<(), laravel_rust_iban_core::Error>(())
/// ```
#[derive(Clone, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Iban(String, &'static Country);

/// Parts of an IBAN, borrowed from an `Iban` or owned by the raw extractor.
/// PHP: `iban_get_parts()`.
///
/// ```
/// use laravel_rust_iban_core::Iban;
/// let iban = Iban::parse("BE68539007547034")?;
/// let parts = iban.parts();
/// assert_eq!((parts.country, parts.check_digits, parts.bank), ("BE", "68", Some("539")));
/// # Ok::<(), laravel_rust_iban_core::Error>(())
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
#[non_exhaustive]
pub struct IbanParts<Text> {
    /// Two-letter prefix.
    pub country: Text,
    /// International check digits.
    pub check_digits: Text,
    /// Basic Bank Account Number.
    pub bban: Text,
    /// Bank identifier.
    pub bank: Option<Text>,
    /// Branch identifier.
    pub branch: Option<Text>,
    /// Remainder of the BBAN after the identifiers.
    pub account: Option<Text>,
    /// National check digits where the registry records a position.
    pub national_check_digits: Option<Text>,
}

impl<Text: AsRef<str>> fmt::Debug for IbanParts<Text> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IbanParts")
            .field("country", &self.country.as_ref())
            .finish_non_exhaustive()
    }
}

impl Iban {
    /// Normalizes and validates a pasted IBAN. PHP: `verify_iban()`.
    ///
    /// ```
    /// let iban = laravel_rust_iban_core::Iban::parse("be68 5390 0754 7034")?;
    /// assert_eq!(iban.as_ref(), "BE68539007547034");
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn parse(input: &str) -> Result<Self, Error> {
        Self::from_machine(to_machine_format(input)?)
    }

    /// Validates electronic uppercase ASCII input. PHP: `verify_iban($iban, true)`.
    ///
    /// ```
    /// use laravel_rust_iban_core::{Iban, Error};
    /// assert_eq!(Iban::parse_strict("be68 5390 0754 7034"), Err(Error::NotMachineFormat));
    /// ```
    pub fn parse_strict(input: &str) -> Result<Self, Error> {
        let record = validate_strict(input)?;
        Ok(Self(input.to_owned(), record))
    }

    fn from_machine(machine: String) -> Result<Self, Error> {
        let record = validate_machine(&machine)?;
        Ok(Self(machine, record))
    }

    /// Borrows the electronic form. PHP: `iban_to_machine_format()`.
    ///
    /// ```
    /// let iban = laravel_rust_iban_core::Iban::parse("BE68539007547034")?;
    /// assert_eq!(iban.machine_format(), "BE68539007547034");
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn machine_format(&self) -> &str {
        &self.0
    }

    /// Returns the paper form. PHP: `iban_to_human_format()`.
    ///
    /// ```
    /// let iban = laravel_rust_iban_core::Iban::parse("BE68539007547034")?;
    /// assert_eq!(iban.human_format(), "BE68 5390 0754 7034");
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn human_format(&self) -> String {
        group(self.0.chars())
    }

    /// Masks the account details for display. PHP: `iban_to_obfuscated_format()`.
    ///
    /// ```
    /// let iban = laravel_rust_iban_core::Iban::parse("BE68539007547034")?;
    /// assert_eq!(iban.obfuscated_format(), "BE** **** **** 7034");
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn obfuscated_format(&self) -> String {
        obfuscate(&self.0)
    }

    /// Borrows the prefix. PHP: `iban_get_country_part()`.
    ///
    /// ```
    /// let iban = laravel_rust_iban_core::Iban::parse("BE68539007547034")?;
    /// assert_eq!(iban.country_code(), "BE");
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn country_code(&self) -> &str {
        &self.0[..2]
    }

    /// Returns the registry record. PHP: `IBANCountry` with the IBAN prefix.
    ///
    /// ```
    /// let iban = laravel_rust_iban_core::Iban::parse("BE68539007547034")?;
    /// assert_eq!(iban.country().code(), "BE");
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn country(&self) -> &'static Country {
        self.1
    }

    /// Borrows the international check digits. PHP: `iban_get_checksum_part()`.
    ///
    /// ```
    /// let iban = laravel_rust_iban_core::Iban::parse("BE68539007547034")?;
    /// assert_eq!(iban.check_digits(), "68");
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn check_digits(&self) -> &str {
        &self.0[2..4]
    }

    /// Borrows the BBAN. PHP: `iban_get_bban_part()`.
    ///
    /// ```
    /// let iban = laravel_rust_iban_core::Iban::parse("BE68539007547034")?;
    /// assert_eq!(iban.bban(), "539007547034");
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn bban(&self) -> &str {
        &self.0[4..]
    }

    /// Borrows the bank identifier. PHP: `iban_get_bank_part()`.
    ///
    /// ```
    /// let iban = laravel_rust_iban_core::Iban::parse("BE68539007547034")?;
    /// assert_eq!(iban.bank(), Some("539"));
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn bank(&self) -> Option<&str> {
        self.parts().bank
    }

    /// Borrows the branch identifier. PHP: `iban_get_branch_part()`.
    ///
    /// ```
    /// let iban = laravel_rust_iban_core::Iban::parse("BE68539007547034")?;
    /// assert_eq!(iban.branch(), None);
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn branch(&self) -> Option<&str> {
        self.parts().branch
    }

    /// Borrows the BBAN after the branch or bank identifier. PHP: `iban_get_account_part()`.
    ///
    /// ```
    /// let iban = laravel_rust_iban_core::Iban::parse("BE68539007547034")?;
    /// assert_eq!(iban.account(), Some("007547034"));
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn account(&self) -> Option<&str> {
        self.parts().account
    }

    /// Borrows national check digits when present. PHP: `iban_get_nationalchecksum_part()`.
    ///
    /// ```
    /// let iban = laravel_rust_iban_core::Iban::parse("BE68539007547034")?;
    /// assert_eq!(iban.national_check_digits(), Some("34"));
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn national_check_digits(&self) -> Option<&str> {
        self.parts().national_check_digits
    }

    /// Borrows the individual parts. PHP: `iban_get_parts()`.
    ///
    /// ```
    /// let iban = laravel_rust_iban_core::Iban::parse("BE68539007547034")?;
    /// assert_eq!(iban.parts().bank, Some("539"));
    /// # Ok::<(), laravel_rust_iban_core::Error>(())
    /// ```
    pub fn parts(&self) -> IbanParts<&str> {
        extract(
            self.country_code(),
            self.check_digits(),
            self.bban(),
            Some(self.country()),
        )
    }
}

impl fmt::Debug for Iban {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Iban").field(&self.obfuscated_format()).finish()
    }
}

impl fmt::Display for Iban {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.machine_format())
    }
}

impl AsRef<str> for Iban {
    fn as_ref(&self) -> &str {
        self.machine_format()
    }
}

impl FromStr for Iban {
    type Err = Error;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::parse(input)
    }
}

/// Tests a pasted IBAN. PHP: `verify_iban()`.
///
/// ```
/// assert!(laravel_rust_iban_core::verify("be68 5390 0754 7034"));
/// ```
pub fn verify(input: &str) -> bool {
    Iban::parse(input).is_ok()
}

/// Tests an electronic IBAN. PHP: `verify_iban($iban, true)`.
///
/// ```
/// assert!(!laravel_rust_iban_core::verify_strict("be68 5390 0754 7034"));
/// ```
pub fn verify_strict(input: &str) -> bool {
    validate_strict(input).is_ok()
}

fn validate_strict(input: &str) -> Result<&'static Country, Error> {
    check_raw_length(input)?;
    if !input
        .bytes()
        .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
    {
        return Err(Error::NotMachineFormat);
    }
    validate_machine(input)
}

fn validate_machine(machine: &str) -> Result<&'static Country, Error> {
    let (record, digits, bban) = registered_parts(machine)?;
    validate_checksum(record.code(), digits, bban)?;
    Ok(record)
}

pub(crate) fn registered_parts(machine: &str) -> Result<(&'static Country, &str, &str), Error> {
    let (prefix, digits, bban) = header(machine)?;
    let record = country(prefix).ok_or(Error::UnknownCountry)?;
    if machine.len() != usize::from(record.iban_length()) {
        return Err(Error::InvalidLength);
    }
    if !digits.bytes().all(|byte| byte.is_ascii_digit()) || !record.matches_bban(bban.as_bytes()) {
        return Err(Error::InvalidStructure);
    }
    Ok((record, digits, bban))
}

/// Extracts parts from normalized text without validating its check digits.
/// Unregistered prefixes have no country-specific ranges. PHP: `iban_get_parts()`.
///
/// ```
/// use laravel_rust_iban_core::parts;
/// assert_eq!(parts("be00 5390 0754 7034")?.bank.as_deref(), Some("539"));
/// # Ok::<(), laravel_rust_iban_core::Error>(())
/// ```
pub fn parts(input: &str) -> Result<IbanParts<String>, Error> {
    let machine = to_machine_format(input)?;
    let (prefix, digits, bban) = header(&machine)?;
    let borrowed = extract(prefix, digits, bban, country(prefix));
    Ok(IbanParts {
        country: borrowed.country.to_owned(),
        check_digits: borrowed.check_digits.to_owned(),
        bban: borrowed.bban.to_owned(),
        bank: borrowed.bank.map(str::to_owned),
        branch: borrowed.branch.map(str::to_owned),
        account: borrowed.account.map(str::to_owned),
        national_check_digits: borrowed.national_check_digits.map(str::to_owned),
    })
}

fn extract<'a>(
    prefix: &'a str,
    digits: &'a str,
    bban: &'a str,
    country: Option<&Country>,
) -> IbanParts<&'a str> {
    let bank = country.and_then(Country::bank_id_range);
    let branch = country.and_then(Country::branch_id_range);
    let national = country.and_then(Country::national_check_digits_range);
    let account_start = branch.as_ref().or(bank.as_ref()).map(|range| range.end() + 1);
    IbanParts {
        country: prefix,
        check_digits: digits,
        bban,
        bank: bank.and_then(|range| bban.get(range)),
        branch: branch.and_then(|range| bban.get(range)),
        account: account_start.and_then(|start| bban.get(start..)),
        national_check_digits: national.and_then(|range| bban.get(range)),
    }
}
