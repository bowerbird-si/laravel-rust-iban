# Cookbook

Tested Rust recipes for storing and displaying IBANs, inspecting countries and bank parts, Laravel validation rules, batch payout files and error handling.

Runnable versions of these recipes are compiled and checked in `crates/laravel-rust-iban/tests/cookbook.rs`.

## Parse pasted input and store it

`Iban::parse` accepts what people paste: any case, spaces, dashes, a leading `IBAN` tag. Store `machine_format()`, print `human_format()` on paper and show `obfuscated_format()` on screen. The `Debug` output of an `Iban` is masked, so a logged value does not leak the account:

```rust
use laravel_rust_iban::{Error, Iban};

let iban = Iban::parse(" iban: be68-5390-0754-7034 ")?;

assert_eq!(iban.machine_format(), "BE68539007547034"); // store this
assert_eq!(iban.human_format(), "BE68 5390 0754 7034"); // print this
assert_eq!(iban.obfuscated_format(), "BE** **** **** 7034"); // show this
assert_eq!(format!("{iban:?}"), r#"Iban("BE** **** **** 7034")"#);

// Read a stored value back strictly: it must already be clean.
let stored = Iban::parse_strict(iban.machine_format())?;
assert_eq!(stored, iban);
assert_eq!(Iban::parse_strict("be68 5390 0754 7034"), Err(Error::NotMachineFormat));
```

`Iban` also implements `FromStr`, `Display` (the electronic form) and `AsRef<str>`. Use `parse_strict` for data that should already be clean, such as a database column, so a bad row shows up as an error instead of being silently repaired.

## Inspect the country, SEPA status and bank parts

A parsed `Iban` carries its registry record and splits the BBAN with the country's positions. Bank, branch and national check digits are `None` where the country does not define them:

```rust
use laravel_rust_iban::{Iban, country};

let gb = Iban::parse("GB29 NWBK 6016 1331 9268 19")?;
assert_eq!(gb.country().name(), "United Kingdom");
assert!(gb.country().is_sepa());
assert!(!gb.country().is_eu_member());
assert_eq!(gb.bank(), Some("NWBK"));
assert_eq!(gb.branch(), Some("601613"));
assert_eq!(gb.account(), Some("31926819"));

let be = Iban::parse("BE68 5390 0754 7034")?;
let parts = be.parts();
assert_eq!(parts.bank, Some("539"));
assert_eq!(parts.branch, None);
assert_eq!(parts.account, Some("007547034")); // includes the national check digits
assert_eq!(parts.national_check_digits, Some("34"));

let belgium = country("be").expect("Belgium is registered");
assert_eq!(belgium.iban_length(), 16);
assert_eq!(belgium.bban_structure(), "3!n7!n2!n");
assert_eq!(belgium.bank_id_range(), Some(0..=2)); // zero-based, inclusive, in the BBAN
assert!(country("ZZ").is_none());
```

`is_sepa()` and `is_eu_member()` are separate flags: the United Kingdom is in SEPA but not in the EU. A SEPA country flag does not prove that an individual account takes part in a particular payment scheme.

## Validate a beneficiary field in Laravel for Rust

Add `Rule::required()` for mandatory fields, because Laravel skips the rule for missing and blank values. `message` replaces the default `The :attribute must be a valid IBAN.`, and a label for the field fills in `:attribute`:

```rust
use laravel::validation::{Rule, Rules};
use laravel_rust_iban::IbanRule;

let rules = Rules::new()
    .field(
        "iban",
        [
            Rule::required(),
            IbanRule::new()
                .sepa_only()
                .message("Enter a SEPA IBAN for the :attribute.")
                .into(),
        ],
    )
    .label("iban", "beneficiary account");
// "be68 5390 0754 7034" passes; a Brazilian IBAN, "not an IBAN" and 123 fail with:
// Enter a SEPA IBAN for the beneficiary account.
```

For typed request input, put the rule in a `#[validate(...)]` attribute. This one accepts only Belgian accounts whose national check digits pass, which is what a Belgian direct debit mandate needs. A German IBAN or a Belgian IBAN with wrong national digits returns a 422:

```rust
use laravel_rust_iban::IbanRule;

#[laravel::input]
#[validate(anyone)]
struct MandateInput {
    #[validate(
        required,
        IbanRule::new()
            .countries(["BE"])
            .national_check_digits()
            .message("Enter a Belgian bank account number.")
    )]
    iban: String,
}
```

The rule validates the raw string and keeps it as sent. In the handler, call `Iban::parse` on the validated value to get the typed `Iban` and store its `machine_format()`. A second call to `countries` replaces the first list, and `national_check_digits()` rejects countries that have no national check as well as accounts that fail it.

## Check a batch payout file

Parse every row, then apply your own rules with the parsed `Iban`. `Iban` implements `Hash` and `Eq`, so a `HashSet` finds duplicates whatever the spelling:

```rust
use std::collections::HashSet;
use laravel_rust_iban::{Iban, NationalCheck};

fn review_payout(rows: &[&str]) -> (Vec<Iban>, Vec<(usize, String)>) {
    let mut seen = HashSet::new();
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();
    for (index, raw) in rows.iter().enumerate() {
        let line = index + 1;
        match Iban::parse(raw) {
            Err(error) => rejected.push((line, error.to_string())),
            Ok(iban) if !iban.country().is_sepa() => {
                rejected.push((line, "not a SEPA country".to_owned()));
            }
            Ok(iban) if iban.national_check() == NationalCheck::Invalid => {
                rejected.push((line, "national check digits fail".to_owned()));
            }
            Ok(iban) if !seen.insert(iban.clone()) => {
                rejected.push((line, "duplicate".to_owned()));
            }
            Ok(iban) => accepted.push(iban),
        }
    }
    (accepted, rejected)
}
```

With a Belgian IBAN, a lower-case German IBAN, a mistyped check digit, a Brazilian account, a Belgian account with wrong national digits, a repeat of the first row, an unknown country prefix and an empty row, the function accepts the first two and rejects the other six. The error messages never contain the account number, so the rejection list is safe to log or to show to the person who uploaded the file. A valid IBAN is not proof that the account exists or belongs to the payee.

## Turn errors into messages and repair test data

`Error` is `#[non_exhaustive]`: end every `match` with a wildcard arm. Parsing returns the first problem it finds, in a fixed order, so group the variants by what the user can do about them:

```rust
use laravel_rust_iban::Error;

fn user_message(error: Error) -> &'static str {
    match error {
        Error::InputTooLong | Error::InvalidLength => "Check the length of the IBAN.",
        Error::UnknownCountry => "This country is not supported.",
        Error::InvalidCheckDigits | Error::NonCanonicalCheckDigits => {
            "The check digits are wrong: look for a typing mistake."
        }
        Error::NotMachineFormat | Error::InvalidStructure => {
            "The account number does not fit the country's format."
        }
        _ => "This IBAN cannot be used.",
    }
}
```

When an IBAN passes the international check but fails the national one, compute the digits the account should have. This is for fixing fixtures and test data, not for repairing a customer's number:

```rust
use laravel_rust_iban::{
    Iban, NationalCheck, find_national_checksum, mistranscription_suggestions,
    set_national_checksum, verify_national_checksum,
};

let iban = Iban::parse("BE46 0001 2345 6700")?;
assert_eq!(iban.national_check(), NationalCheck::Invalid);
assert_eq!(find_national_checksum("BE46000123456700")?, "48");

let repaired = set_national_checksum("BE46000123456700")?;
assert_eq!(repaired, "BE11000123456748"); // both check digit pairs recalculated
assert_eq!(verify_national_checksum(&repaired)?, NationalCheck::Valid);

// For a scanned or typed IBAN, offer the candidates and let a person choose:
assert_eq!(mistranscription_suggestions("BE68 5390 0754 7O34"), ["BE68539007547034"]);
```

Suggestions are guesses. Show them to the user and never apply one automatically. See [Troubleshooting](troubleshooting.md) for every error variant and the checks that run before it.

## Next steps

- [Getting started](getting-started.md) — crate options, parsing, and error handling.
- [Working with IBANs](ibans.md) — formats, parts, and strict electronic validation.
- [Validation and templates](validation.md) — `IbanRule` and `IbanServiceProvider` filters.
- [Migrating from PHP](migrating-from-php.md) — map `globalcitizen/php-iban` calls to Rust.
- [Troubleshooting](troubleshooting.md) — error reference, check order, and common pitfalls.
