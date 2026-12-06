//! Verified recipes from `docs/cookbook.md`.

use std::collections::HashSet;

use laravel::validation::{Rule, Rules, ValidationError};
use laravel_rust_iban::{
    DEFAULT_MESSAGE, Error, Iban, IbanRule, NationalCheck, countries, country, find_national_checksum,
    mistranscription_suggestions, set_national_checksum, verify_national_checksum,
};
use serde_json::{Map, Value, json};

fn input(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(object) => object,
        other => panic!("expected an object, got {other}"),
    }
}

#[test]
fn recipe_parse_store_and_display() -> Result<(), Error> {
    let iban = Iban::parse(" iban: be68-5390-0754-7034 ")?;

    assert_eq!(iban.machine_format(), "BE68539007547034"); // store this
    assert_eq!(iban.to_string(), "BE68539007547034"); // Display is the same
    assert_eq!(iban.human_format(), "BE68 5390 0754 7034"); // print this
    assert_eq!(iban.obfuscated_format(), "BE** **** **** 7034"); // show this
    assert_eq!(format!("{iban:?}"), r#"Iban("BE** **** **** 7034")"#);

    // Read a stored value back strictly: it must already be clean.
    let stored = Iban::parse_strict(iban.machine_format())?;
    assert_eq!(stored, iban);
    assert_eq!(
        Iban::parse_strict("be68 5390 0754 7034"),
        Err(Error::NotMachineFormat)
    );

    let parsed: Iban = "be68 5390 0754 7034".parse()?;
    assert_eq!(parsed, iban);
    Ok(())
}

#[test]
fn recipe_inspect_country_sepa_and_bban() -> Result<(), Error> {
    let gb = Iban::parse("GB29 NWBK 6016 1331 9268 19")?;
    assert_eq!(gb.country().name(), "United Kingdom");
    assert!(gb.country().is_sepa());
    assert!(!gb.country().is_eu_member());
    assert_eq!(gb.bban(), "NWBK60161331926819");
    assert_eq!(gb.bank(), Some("NWBK"));
    assert_eq!(gb.branch(), Some("601613"));
    assert_eq!(gb.account(), Some("31926819"));
    assert_eq!(gb.national_check_digits(), None);

    let de = Iban::parse("DE89 3704 0044 0532 0130 00")?;
    assert!(de.country().is_sepa() && de.country().is_eu_member());
    assert_eq!(de.bank(), Some("37040044"));
    assert_eq!(de.branch(), None);
    assert_eq!(de.account(), Some("0532013000"));

    let be = Iban::parse("BE68 5390 0754 7034")?;
    let parts = be.parts();
    assert_eq!(parts.country, "BE");
    assert_eq!(parts.check_digits, "68");
    assert_eq!(parts.bank, Some("539"));
    assert_eq!(parts.branch, None);
    assert_eq!(parts.account, Some("007547034")); // includes the national check digits
    assert_eq!(parts.national_check_digits, Some("34"));

    let belgium = country("be").expect("Belgium is registered");
    assert_eq!(belgium.iban_length(), 16);
    assert_eq!(belgium.bban_structure(), "3!n7!n2!n");
    assert_eq!(belgium.bank_id_range(), Some(0..=2));
    assert_eq!(belgium.national_check_digits_range(), Some(10..=11));

    let brazil = Iban::parse("BR7672940518367294051836729CA")?;
    assert!(!brazil.country().is_sepa());

    assert!(country("ZZ").is_none());
    assert!(country("BEL").is_none());
    assert_eq!(countries().len(), 89);
    assert!(
        countries()
            .iter()
            .any(|c| c.is_sepa() && !c.is_eu_member() && c.code() == "GB")
    );
    Ok(())
}

#[tokio::test]
async fn recipe_beneficiary_rule_with_custom_message() {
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

    assert!(
        rules
            .validate(&input(json!({"iban": "be68 5390 0754 7034"})))
            .await
            .is_ok()
    );

    for iban in [
        json!("BR7672940518367294051836729CA"),
        json!("not an IBAN"),
        json!(123),
    ] {
        let Err(ValidationError::Invalid(errors)) = rules.validate(&input(json!({"iban": iban}))).await
        else {
            panic!("expected a validation error");
        };
        assert_eq!(
            errors.errors()["iban"],
            ["Enter a SEPA IBAN for the beneficiary account."]
        );
    }

    // Missing and blank values need `required`.
    assert!(rules.validate(&Map::new()).await.is_err());
    assert!(rules.validate(&input(json!({"iban": ""}))).await.is_err());
    assert_eq!(DEFAULT_MESSAGE, "The :attribute must be a valid IBAN.");
}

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

async fn mandate(request: laravel::http::Request) -> laravel::Result<()> {
    let input = request.validate::<MandateInput>().await?;
    let stored = Iban::parse(&input.iban).map(|iban| iban.machine_format().to_owned());
    assert_eq!(stored, Ok("BE68539007547034".to_owned()));
    Ok(())
}

#[tokio::test]
async fn recipe_belgian_direct_debit_request() {
    use laravel::{Application, testing::MakesHttpRequests};

    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_routing(|routes, _| {
            routes.routes(|route| {
                route.post("/mandates", mandate);
            });
        })
        .create();

    app.post("/mandates")
        .json(json!({"iban": "be68 5390 0754 7034"}))
        .await
        .assert_successful();
    // A German IBAN is valid but not Belgian; a Belgian one with wrong national digits fails too.
    for iban in ["DE89370400440532013000", "BE46000123456700"] {
        app.post("/mandates")
            .json(json!({"iban": iban}))
            .await
            .assert_status(422)
            .assert_invalid(&["iban"]);
    }
}

/// One row of a payout file: accepted, or rejected with a reason.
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

#[test]
fn recipe_batch_payout_validation() {
    let rows = [
        "BE68 5390 0754 7034",
        "de89 3704 0044 0532 0130 00",
        "BE68 5390 0754 7035",
        "BR7672940518367294051836729CA",
        "BE46 0001 2345 6700",
        "be68539007547034",
        "XX00 1234",
        "",
    ];
    let (accepted, rejected) = review_payout(&rows);

    let machine: Vec<&str> = accepted.iter().map(Iban::machine_format).collect();
    assert_eq!(machine, ["BE68539007547034", "DE89370400440532013000"]);
    assert_eq!(
        rejected,
        [
            (3, "IBAN check digits are invalid".to_owned()),
            (4, "not a SEPA country".to_owned()),
            (5, "national check digits fail".to_owned()),
            (6, "duplicate".to_owned()),
            (7, "IBAN country is unsupported".to_owned()),
            (8, "IBAN input has an invalid length".to_owned()),
        ]
    );
}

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

#[test]
fn recipe_error_handling_and_repair() -> Result<(), Error> {
    let cases = [
        ("BE68 5390 0754 7035", Error::InvalidCheckDigits),
        ("BE68 5390 0754 703", Error::InvalidLength),
        ("BE01 5390 0754 7034", Error::NonCanonicalCheckDigits),
        ("BE68 5390 0754 703X", Error::InvalidStructure),
        ("B168 5390 0754 7034", Error::InvalidStructure),
        ("XX00 1234", Error::UnknownCountry),
        ("", Error::InvalidLength),
    ];
    for (raw, expected) in cases {
        assert_eq!(Iban::parse(raw), Err(expected), "{raw:?}");
    }
    assert_eq!(Iban::parse(&"A".repeat(1025)), Err(Error::InputTooLong));

    let error = Iban::parse("BE68 5390 0754 7035").unwrap_err();
    assert_eq!(
        user_message(error),
        "The check digits are wrong: look for a typing mistake."
    );
    assert!(!error.to_string().contains("7035")); // messages never repeat account data

    // The international check passes, the national one does not.
    let iban = Iban::parse("BE46 0001 2345 6700")?;
    assert_eq!(iban.national_check(), NationalCheck::Invalid);
    assert_eq!(
        verify_national_checksum("BE46000123456700")?,
        NationalCheck::Invalid
    );
    assert_eq!(find_national_checksum("BE46000123456700")?, "48");
    let repaired = set_national_checksum("BE46000123456700")?;
    assert_eq!(repaired, "BE11000123456748");
    assert_eq!(iban.with_national_check_digits()?.machine_format(), repaired);
    assert_eq!(verify_national_checksum(&repaired)?, NationalCheck::Valid);

    // A suggestion is a guess for a person to confirm, never a correction to apply.
    assert_eq!(
        mistranscription_suggestions("BE68 5390 0754 7O34"),
        ["BE68539007547034"]
    );
    Ok(())
}
