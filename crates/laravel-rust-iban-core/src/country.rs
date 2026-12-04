use std::{fmt::Write as _, ops::RangeInclusive};

/// An IBAN country or territory's registry record. PHP: `IBANCountry`.
///
/// ```
/// assert_eq!(laravel_rust_iban_core::country("be").map(|c| c.name()), Some("Belgium"));
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Country {
    code: &'static str,
    name: &'static str,
    sepa: bool,
    eu: bool,
    length: u8,
    structure: &'static str,
    fields: &'static [(usize, u8)],
    bank: Option<(usize, usize)>,
    branch: Option<(usize, usize)>,
    national: Option<(usize, usize)>,
}

mod registry;
use registry::COUNTRIES;

/// Finds a country by its two ASCII letters, ignoring case. PHP: `IBANCountry`.
///
/// ```
/// assert!(laravel_rust_iban_core::country("be").is_some());
/// ```
pub fn country(code: &str) -> Option<&'static Country> {
    if code.len() != 2 || !code.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return None;
    }
    let bytes = code.as_bytes();
    let key = [bytes[0].to_ascii_uppercase(), bytes[1].to_ascii_uppercase()];
    COUNTRIES
        .binary_search_by(|row| row.code.as_bytes().cmp(&key))
        .ok()
        .map(|index| &COUNTRIES[index])
}

/// Returns the registry records in prefix order. PHP: `iban_countries()`.
///
/// ```
/// assert!(laravel_rust_iban_core::countries().iter().any(|c| c.code() == "BE"));
/// ```
pub fn countries() -> &'static [Country] {
    COUNTRIES
}

impl Country {
    /// Returns the electronic prefix. PHP: `IBANCountry` constructor argument.
    ///
    /// ```
    /// let be = laravel_rust_iban_core::country("BE").unwrap();
    /// assert_eq!(be.code(), "BE");
    /// ```
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// Returns the English country name. PHP: `iban_country_get_country_name()`.
    ///
    /// ```
    /// let be = laravel_rust_iban_core::country("BE").unwrap();
    /// assert_eq!(be.name(), "Belgium");
    /// ```
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// Returns the electronic IBAN length. PHP: `iban_country_get_iban_length()`.
    ///
    /// ```
    /// let be = laravel_rust_iban_core::country("BE").unwrap();
    /// assert_eq!(be.iban_length(), 16);
    /// ```
    pub fn iban_length(&self) -> u8 {
        self.length
    }

    /// Returns the electronic BBAN length. PHP: `iban_country_get_bban_length()`.
    ///
    /// ```
    /// let be = laravel_rust_iban_core::country("BE").unwrap();
    /// assert_eq!(be.bban_length(), 12);
    /// ```
    pub fn bban_length(&self) -> u8 {
        self.length - 4
    }

    /// Returns the BBAN structure in SWIFT notation. PHP: `iban_country_get_bban_format_swift()`.
    ///
    /// ```
    /// let be = laravel_rust_iban_core::country("BE").unwrap();
    /// assert_eq!(be.bban_structure(), "3!n7!n2!n");
    /// ```
    pub fn bban_structure(&self) -> &'static str {
        self.structure
    }

    /// Returns the bank range in the BBAN. PHP: `iban_country_get_bankid_start_offset()` and its stop counterpart.
    ///
    /// ```
    /// let be = laravel_rust_iban_core::country("BE").unwrap();
    /// assert_eq!(be.bank_id_range(), Some(0..=2));
    /// ```
    pub fn bank_id_range(&self) -> Option<RangeInclusive<usize>> {
        self.bank.map(|(start, end)| start..=end)
    }

    /// Returns the branch range in the BBAN. PHP: `iban_country_get_branchid_start_offset()` and its stop counterpart.
    ///
    /// ```
    /// let be = laravel_rust_iban_core::country("BE").unwrap();
    /// assert_eq!(be.branch_id_range(), None);
    /// ```
    pub fn branch_id_range(&self) -> Option<RangeInclusive<usize>> {
        self.branch.map(|(start, end)| start..=end)
    }

    /// Returns the national check digit range in the BBAN. PHP: `iban_country_get_nationalchecksum_start_offset()` and its stop counterpart.
    ///
    /// ```
    /// let be = laravel_rust_iban_core::country("BE").unwrap();
    /// assert_eq!(be.national_check_digits_range(), Some(10..=11));
    /// ```
    pub fn national_check_digits_range(&self) -> Option<RangeInclusive<usize>> {
        self.national.map(|(start, end)| start..=end)
    }

    /// Reports participation in the SEPA schemes. PHP: `iban_country_is_sepa()`.
    ///
    /// ```
    /// let be = laravel_rust_iban_core::country("BE").unwrap();
    /// assert_eq!(be.is_sepa(), true);
    /// ```
    pub fn is_sepa(&self) -> bool {
        self.sepa
    }

    /// Reports European Union membership. PHP: `iban_country_get_is_eu_member()`.
    ///
    /// ```
    /// let be = laravel_rust_iban_core::country("BE").unwrap();
    /// assert_eq!(be.is_eu_member(), true);
    /// ```
    pub fn is_eu_member(&self) -> bool {
        self.eu
    }

    /// Returns the full format in SWIFT notation. PHP: `iban_country_get_iban_format_swift()`.
    ///
    /// ```
    /// let be = laravel_rust_iban_core::country("BE").unwrap();
    /// assert_eq!(be.iban_structure(), "BE2!n3!n7!n2!n");
    /// ```
    pub fn iban_structure(&self) -> String {
        format!("{}2!n{}", self.code, self.structure)
    }

    /// Returns the BBAN structure as an anchored regex. PHP: `iban_country_get_bban_format_regex()`.
    ///
    /// ```
    /// let be = laravel_rust_iban_core::country("BE").unwrap();
    /// assert!(be.bban_pattern().contains("[0-9]{3}"));
    /// ```
    pub fn bban_pattern(&self) -> String {
        let mut pattern = String::from(r"\A");
        self.append_bban_pattern(&mut pattern);
        pattern
    }

    /// Returns the full structure as an anchored regex. PHP: `iban_country_get_iban_format_regex()`.
    ///
    /// ```
    /// let be = laravel_rust_iban_core::country("BE").unwrap();
    /// assert!(be.iban_pattern().contains("BE[0-9]{2}"));
    /// ```
    pub fn iban_pattern(&self) -> String {
        let mut pattern = format!(r"\A{}[0-9]{{2}}", self.code);
        self.append_bban_pattern(&mut pattern);
        pattern
    }

    fn append_bban_pattern(&self, pattern: &mut String) {
        for (width, kind) in self.fields() {
            let class = match kind {
                b'n' => "[0-9]",
                b'a' => "[A-Z]",
                b'c' => "[A-Z0-9]",
                b'e' => "[ ]",
                _ => continue,
            };
            let _ = write!(pattern, "{class}{{{width}}}");
        }
        pattern.push_str(r"\z");
    }

    /// Reports whether SWIFT registers this prefix. PHP: `iban_country_get_country_swift_official()`.
    ///
    /// ```
    /// let be = laravel_rust_iban_core::country("BE").unwrap();
    /// assert_eq!(be.swift_official(), true);
    /// ```
    pub fn swift_official(&self) -> bool {
        true
    }

    pub(crate) fn matches_bban(&self, mut bban: &[u8]) -> bool {
        for (width, kind) in self.fields() {
            let Some((field, rest)) = bban.split_at_checked(width) else {
                return false;
            };
            let valid = match kind {
                b'n' => field.iter().all(u8::is_ascii_digit),
                b'a' => field.iter().all(u8::is_ascii_uppercase),
                b'c' => field.iter().all(u8::is_ascii_alphanumeric),
                b'e' => field.iter().all(|&byte| byte == b' '),
                _ => false,
            };
            if !valid {
                return false;
            }
            bban = rest;
        }
        bban.is_empty()
    }

    fn fields(&self) -> impl Iterator<Item = (usize, u8)> {
        self.fields.iter().copied()
    }
}
