//! Tests against recorded PHP outputs and specified divergences.

use laravel_rust_iban_core::*;
use serde_json::{Value, json};

fn cases(fixture: &str) -> Vec<Value> {
    let fixture: Value =
        serde_json::from_str(fixture).unwrap_or_else(|error| panic!("invalid fixture JSON: {error}"));
    let Some(cases) = fixture["cases"].as_array() else {
        panic!("fixture has no cases array");
    };
    assert!(!cases.is_empty(), "fixture group contains cases");
    cases.clone()
}

#[test]
fn format_fixtures() {
    for case in cases(include_str!("../../../conformance/fixtures/format.json")) {
        let iban = case["input"]["iban"].as_str().unwrap_or_default();
        let actual = match case["op"].as_str() {
            Some("iban_to_machine_format") => to_machine_format(iban),
            Some("iban_to_human_format") => to_human_format(iban),
            Some("iban_to_obfuscated_format") => to_obfuscated_format(iban),
            op => panic!("unknown operation: {op:?}"),
        };
        match case["id"].as_str().unwrap_or_default() {
            "format-obfuscated-4-chars-php-defect" | "format-obfuscated-2-chars-php-defect" => {
                assert_eq!(actual, Err(Error::InvalidLength), "{}", case["id"]);
            }
            _ => assert_eq!(json!(actual.ok()), case["expected"], "{}", case["id"]),
        }
    }
}

#[test]
fn checksum_fixtures() {
    for case in cases(include_str!("../../../conformance/fixtures/checksum.json")) {
        let input = &case["input"];
        let iban = input["iban"].as_str().unwrap_or_default();
        let numeric = input["numeric"].as_str().unwrap_or_default();
        let actual = match case["op"].as_str() {
            Some("iban_verify_checksum") => json!(verify_checksum(iban)),
            Some("iban_find_checksum") => json!(find_checksum(iban).ok()),
            Some("iban_set_checksum") => json!(set_checksum(iban).ok()),
            Some("iban_checksum_string_replace") => {
                json!(checksum_string_replace(input["value"].as_str().unwrap_or_default()).ok())
            }
            Some("iban_mod97_10" | "iban_mod97_10_no_gmp") => json!(mod97_10(numeric)),
            Some("iban_mod97_10_checksum") => json!(mod97_10_checksum(numeric).ok()),
            op => panic!("unknown operation: {op:?}"),
        };
        let expected = match case["id"].as_str().unwrap_or_default() {
            "checksum-find-empty" | "checksum-set-empty" => Value::Null,
            id if id.ends_with("-noncanonical") => json!(false),
            _ => case["expected"].clone(),
        };
        assert_eq!(actual, expected, "{}", case["id"]);
    }
}

#[test]
fn belgian_parse_errors_and_parts() {
    let iban = Iban::parse(" iban: be68\u{a0}5390-0754-7034").unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(iban.machine_format(), "BE68539007547034");
    assert_eq!(iban.bank(), Some("539"));
    assert_eq!(iban.branch(), None);
    assert_eq!(iban.account(), Some("007547034"));
    assert_eq!(iban.national_check_digits(), Some("34"));
    assert_eq!(
        Iban::parse_strict(&iban.human_format()),
        Err(Error::NotMachineFormat)
    );
    assert_eq!(
        Iban::parse("BE00000000000002"),
        Err(Error::NonCanonicalCheckDigits)
    );
    assert_eq!(Iban::parse("BE69539007547034"), Err(Error::InvalidCheckDigits));
    assert_eq!(Iban::parse("BE46O00123456700"), Err(Error::InvalidStructure));
    assert_eq!(Iban::parse("BE4600012345670"), Err(Error::InvalidLength));
    assert_eq!(Iban::parse("XX82000123456700"), Err(Error::UnknownCountry));
    assert_eq!(Iban::parse(&" ".repeat(1025)), Err(Error::InputTooLong));
}

#[test]
fn belgian_national_digits() {
    assert_eq!(
        verify_national_checksum("BE68539007547034"),
        Ok(NationalCheck::Valid)
    );
    assert_eq!(
        verify_national_checksum("BE68539007547035"),
        Ok(NationalCheck::Invalid)
    );
    assert_eq!(find_national_checksum("BE54000000009797").as_deref(), Ok("97"));
    assert_eq!(find_national_checksum("BE96000000000505").as_deref(), Ok("05"));
    assert_eq!(
        set_national_checksum("BE00539007547000").as_deref(),
        Ok("BE68539007547034")
    );
}

#[test]
fn belgian_mistranscriptions() {
    assert_eq!(
        mistranscription_suggestions("BE68539O07547034"),
        ["BE68539007547034"]
    );
    assert_eq!(
        mistranscription_suggestions("BE68539OO7547O34"),
        ["BE68539007547034"]
    );
    assert!(mistranscription_suggestions("BE68").is_empty());
}

#[test]
fn verify_fixtures() {
    for case in cases(include_str!("../../../conformance/fixtures/verify.json")) {
        let iban = case["input"]["iban"].as_str().unwrap_or_default();
        let strict = case["input"]["machine_format_only"].as_bool().unwrap_or_else(|| {
            case["id"]
                .as_str()
                .is_some_and(|id| id.starts_with("verify-strict-"))
        });
        let actual = if strict { verify_strict(iban) } else { verify(iban) };
        let expected = match case["id"].as_str().unwrap_or_default() {
            "verify-be-check-digits-00-noncanonical"
            | "verify-be-check-digits-01-noncanonical"
            | "verify-be-check-digits-99-noncanonical"
            | "verify-strict-fr-lowercase-bban-php-quirk"
            | "verify-be-padded-over-1024-bytes"
            | "verify-aa-iiban-valid"
            | "verify-release-103-sv-wrong-class" => json!(false),
            "verify-release-103-br-alphanumeric-bank"
            | "verify-release-103-br-numeric-account-type"
            | "verify-release-103-qa-alphanumeric-account" => json!(true),
            _ => case["expected"].clone(),
        };
        assert_eq!(json!(actual), expected, "{}", case["id"]);
    }
}

fn parts_snapshot<T: AsRef<str>>(parts: &IbanParts<T>) -> Value {
    let optional = |value: &Option<T>| value.as_ref().map(AsRef::as_ref).unwrap_or_default().to_owned();
    json!({
        "checksum": parts.check_digits.as_ref(),
        "bban": parts.bban.as_ref(),
        "bank": optional(&parts.bank),
        "country": parts.country.as_ref(),
        "branch": optional(&parts.branch),
        "account": optional(&parts.account),
        "nationalchecksum": optional(&parts.national_check_digits),
    })
}

#[test]
fn parts_fixtures() {
    let audit: Value = serde_json::from_str(include_str!("../../../design/differences.json"))
        .expect("offset audit is valid JSON");
    let offset_differences = audit["differences"].as_array().expect("offset differences");
    for case in cases(include_str!("../../../conformance/fixtures/parts.json")) {
        let iban = case["input"]["iban"].as_str().unwrap_or_default();
        let parts = parts(iban).unwrap_or_else(|error| panic!("{}: {error}", case["id"]));
        let snapshot = parts_snapshot(&parts);
        let actual = match case["op"].as_str() {
            Some("iban_get_parts") => snapshot,
            Some("iban_get_country_part") => snapshot["country"].clone(),
            Some("iban_get_checksum_part") => snapshot["checksum"].clone(),
            Some("iban_get_bban_part") => snapshot["bban"].clone(),
            Some("iban_get_bank_part") => snapshot["bank"].clone(),
            Some("iban_get_branch_part") => snapshot["branch"].clone(),
            Some("iban_get_account_part") => snapshot["account"].clone(),
            Some("iban_get_nationalchecksum_part") => snapshot["nationalchecksum"].clone(),
            op => panic!("unknown operation: {op:?}"),
        };
        let id = case["id"].as_str().expect("fixture id");
        let mut expected = case["expected"].clone();
        if id == "parts-all-fr" {
            expected["branch"] = json!("");
            expected["account"] = json!("010050500013M02606");
        } else if let Some(difference) = offset_differences.iter().find(|row| row["fixture"] == id) {
            for field in ["bank", "branch", "account"] {
                assert_eq!(
                    expected[field],
                    slice_at(parts.bban.as_str(), &difference["php"][field])
                );
                expected[field] = slice_at(parts.bban.as_str(), &difference["port"][field]);
            }
            if parts.country == "SK" {
                // Both Slovak checks are implicit in the account segments.
                expected["nationalchecksum"] = json!("");
            }
        }
        assert_eq!(actual, expected, "{id}");
    }
}

fn slice_at(bban: &str, positions: &Value) -> Value {
    match positions.as_array() {
        Some(positions) => {
            let [start, end] = positions.as_slice() else {
                panic!("expected inclusive BBAN positions");
            };
            let (Some(start), Some(end)) = (start.as_u64(), end.as_u64()) else {
                panic!("expected numeric BBAN positions");
            };
            json!(&bban[(start as usize - 1)..end as usize])
        }
        None => json!(""),
    }
}

#[test]
fn national_checksum_fixtures() {
    for case in cases(include_str!(
        "../../../conformance/fixtures/national_checksum.json"
    )) {
        let iban = case["input"]["iban"].as_str().unwrap_or_default();
        let id = case["id"].as_str().expect("national fixture id");
        let expected = match id {
            "natcheck-be-rem0-verify-php-defect"
            | "natcheck-pt-mod97-q0-canonical-98-verify"
            | "natcheck-pt-mod97-q1-canonical-97-verify"
            | "natcheck-rs-bank908-skipped"
            | "natcheck-si-bank01-skipped"
            | "natcheck-nl-tr201-ingb-passes-11test-skipped" => json!(true),
            "natcheck-pt-mod97-q0-noncanonical-01-verify"
            | "natcheck-pt-mod97-q1-noncanonical-00-verify"
            | "natcheck-sk-invalid-prefix-php-gap" => json!(false),
            "natcheck-be-rem0-find-php-defect" | "natcheck-pt-mod97-q1-find" => json!("97"),
            "natcheck-be-single-digit-find-php-defect" => json!("05"),
            "natcheck-be-rem0-set-php-defect" => json!("BE54000000009797"),
            "natcheck-be-single-digit-set-php-defect" => json!("BE96000000000505"),
            "natcheck-pt-mod97-q0-find" => json!("98"),
            "natcheck-pt-mod97-q0-set" => json!("PT50000000000000000009798"),
            "natcheck-pt-mod97-q1-set" => json!("PT50000000000000000006597"),
            "natcheck-no-find-corrupted-php-defect" => json!("7"),
            "natcheck-no-set-corrupted-php-defect" => json!("NO9386011117947"),
            "natcheck-mk-letter-a-verify"
            | "natcheck-mk-letter-z-verify"
            | "natcheck-mk-letter-a-set"
            | "natcheck-mk-letter-z-set"
            | "natcheck-nl-tr201-pstb-000-prefix-php-gap"
            | "natcheck-bj-uemoa-rib-verify"
            | "natcheck-ga-cemac-rib-verify" => json!(""),
            _ if case["op"] == "iban_find_nationalchecksum" && case["expected"].is_number() => {
                json!(case["expected"].to_string())
            }
            _ => case["expected"].clone(),
        };
        match case["op"].as_str() {
            Some("iban_verify_nationalchecksum") => {
                let expected = match id {
                    "natcheck-bj-uemoa-rib-verify"
                    | "natcheck-ga-cemac-rib-verify"
                    | "natcheck-gf-territory-unwired-in-php" => Err(Error::UnknownCountry),
                    _ if expected == true => Ok(NationalCheck::Valid),
                    _ if expected == false => Ok(NationalCheck::Invalid),
                    _ if expected == "" => Ok(NationalCheck::Unsupported),
                    _ => panic!("{id}: unexpected national verdict {expected}"),
                };
                assert_eq!(verify_national_checksum(iban), expected, "{id}");
            }
            Some("iban_find_nationalchecksum" | "iban_set_nationalchecksum") => {
                let actual = if case["op"] == "iban_find_nationalchecksum" {
                    find_national_checksum(iban)
                } else {
                    set_national_checksum(iban)
                };
                let expected = expected.as_str().expect("expected national digits or IBAN");
                let expected = match id {
                    "natcheck-find-wrong-length-be" => Err(Error::InvalidLength),
                    _ if expected.is_empty() => Err(Error::UnsupportedNationalCheck),
                    _ => Ok(expected),
                };
                assert_eq!(actual.as_deref(), expected.as_deref(), "{id}");
            }
            op => panic!("unknown operation: {op:?}"),
        }
    }
}

#[test]
fn mistranscription_fixtures() {
    for case in cases(include_str!(
        "../../../conformance/fixtures/mistranscriptions.json"
    )) {
        let iban = case["input"]["iban"].as_str().unwrap_or_default();
        let expected = match case["id"].as_str().unwrap_or_default() {
            "mistranscription-too-short-php-sentinel" | "mistranscription-too-long-php-sentinel" => json!([]),
            _ => case["expected"].clone(),
        };
        assert_eq!(
            json!(mistranscription_suggestions(iban)),
            expected,
            "{}",
            case["id"]
        );
    }
}

fn offsets(range: Option<std::ops::RangeInclusive<usize>>) -> Value {
    match range {
        Some(range) => json!({"start": range.start().to_string(), "stop": range.end().to_string()}),
        None => json!({"start": "", "stop": ""}),
    }
}

fn flag(value: bool) -> Value {
    json!(if value { "1" } else { "0" })
}

#[test]
fn country_fixtures() {
    for case in cases(include_str!("../../../conformance/fixtures/country.json")) {
        let input = &case["input"];
        let code = input["country"].as_str().unwrap_or_default();
        let value = input["value"].as_str().unwrap_or_default();
        let record = country(code);
        let id = case["id"].as_str().unwrap_or_default();
        if matches!(
            case["ability"].as_str().unwrap_or_default(),
            "iban.country.domestic_example"
                | "iban.country.bban_example"
                | "iban.country.iban_example"
                | "iban.country.registry_edition"
                | "iban.country.iana"
                | "iban.country.iso3166"
                | "iban.country.parent_registrar"
                | "iban.country.currency_iso4217"
                | "iban.country.central_bank_url"
                | "iban.country.central_bank_name"
                | "iban.country.membership"
        ) {
            continue;
        }
        let actual = match case["op"].as_str() {
            Some("iban_countries_summary") => {
                let present = input["check_codes"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(|code| (code.to_owned(), json!(country(code).is_some())))
                    .collect::<serde_json::Map<_, _>>();
                json!({"count": countries().len(), "present": present})
            }
            Some("iban_country_get_country_name") => record.map_or(json!(false), |row| json!(row.name())),
            Some("iban_country_get_bban_format_swift") => json!(record.map(Country::bban_structure)),
            Some("iban_country_bban_format_matches") => {
                json!(matches_pattern(record.map(Country::bban_pattern), value))
            }
            Some("iban_country_get_bban_length") => {
                record.map_or(json!(false), |row| json!(row.bban_length().to_string()))
            }
            Some("iban_country_get_iban_format_swift") => json!(record.map(Country::iban_structure)),
            Some("iban_country_iban_format_matches") => {
                json!(matches_pattern(record.map(Country::iban_pattern), value))
            }
            Some("iban_country_get_iban_length") => {
                record.map_or(json!(false), |row| json!(row.iban_length().to_string()))
            }
            Some("iban_country_get_bankid_offsets") => offsets(record.and_then(Country::bank_id_range)),
            Some("iban_country_get_branchid_offsets") => offsets(record.and_then(Country::branch_id_range)),
            Some("iban_country_get_nationalchecksum_offsets") => {
                offsets(record.and_then(Country::national_check_digits_range))
            }
            Some("iban_country_get_country_swift_official") => {
                flag(record.is_some_and(Country::swift_official))
            }
            Some("iban_country_is_sepa") => flag(record.is_some_and(Country::is_sepa)),
            Some("iban_country_get_is_eu_member") => json!(record.is_some_and(Country::is_eu_member)),
            op => panic!("unknown operation: {op:?}"),
        };
        let expected = match id {
            "country-list-summary" => json!({"count": 89, "present": {
                "BE": true, "DE": true, "FR": true, "GB": true, "NL": true, "ES": true,
                "IT": true, "NO": true, "SK": true, "AA": false, "XK": true, "FK": true,
                "LY": true, "MN": true, "SO": true, "ZZ": false
            }}),
            "country-bban-length-ma-php-defect" => json!(false),
            "country-branch-id-offsets-nl-php-defect" => offsets(None),
            _ => case["expected"].clone(),
        };
        assert_eq!(actual, expected, "{id}");
    }
}

fn matches_pattern(pattern: Option<String>, value: &str) -> bool {
    pattern.is_some_and(|pattern| {
        regex::Regex::new(&pattern)
            .unwrap_or_else(|error| panic!("{pattern}: {error}"))
            .is_match(value)
    })
}

#[test]
fn object_fixtures() {
    for case in cases(include_str!("../../../conformance/fixtures/oo.json")) {
        let input = &case["input"];
        let expected = &case["expected"];
        let text = input["iban"].as_str().unwrap_or_default();
        let id = case["id"].as_str().unwrap_or_default();
        match case["op"].as_str() {
            Some("oo_iban_snapshot") => {
                let iban = Iban::parse(text).unwrap_or_else(|error| panic!("{id}: {error}"));
                let actual = json!({
                    "verify": true,
                    "verify_machine_format_only": verify_strict(text),
                    "machine_format": iban.machine_format(),
                    "human_format": iban.human_format(),
                    "obfuscated_format": iban.obfuscated_format(),
                    "country": iban.country_code(),
                    "checksum": iban.check_digits(),
                    "bban": iban.bban(),
                    "bank": iban.bank().unwrap_or_default(),
                    "branch": iban.branch().unwrap_or_default(),
                    "account": iban.account().unwrap_or_default(),
                    "national_checksum": iban.national_check_digits().unwrap_or_default(),
                    "verify_checksum": verify_checksum(iban.as_ref()),
                    "find_checksum": find_checksum(iban.as_ref()).ok(),
                    "parts": parts_snapshot(&iban.parts()),
                    "verify_national_checksum": iban.national_check() == NationalCheck::Valid,
                    "find_national_checksum": find_national_checksum(iban.as_ref()).ok(),
                    "countries_count": countries().len(),
                });
                let mut expected = expected.clone();
                expected["countries_count"] = json!(89);
                expected["find_national_checksum"] = json!("34");
                assert_eq!(actual, expected, "{id}");
            }
            Some("oo_iban_set_checksum") => {
                let corrected = set_checksum(text).unwrap_or_else(|error| panic!("{id}: {error}"));
                assert_eq!(json!(corrected), *expected, "{id}");
                assert!(Iban::parse_strict(&corrected).is_ok(), "{id}");
            }
            Some("oo_iban_set_national_checksum") => {
                let corrected = set_national_checksum(text).unwrap_or_else(|error| panic!("{id}: {error}"));
                assert_eq!(json!(corrected), *expected, "{id}");
                let iban = Iban::parse_strict(&corrected).unwrap_or_else(|error| panic!("{id}: {error}"));
                assert_eq!(iban.with_national_check_digits(), Ok(iban), "{id}");
            }
            Some("oo_iban_override_args") => {
                let initial = input["initial"].as_str().unwrap_or_default();
                let other = input["override"].as_str().unwrap_or_default();
                let iban = Iban::parse(initial).unwrap_or_else(|error| panic!("{id}: {error}"));
                assert_eq!(json!(verify(other)), expected["verify_with_arg"], "{id}");
                assert_eq!(
                    json!(verify_strict(other)),
                    expected["verify_machine_with_arg"],
                    "{id}"
                );
                assert_eq!(json!(iban.country_code()), expected["country_with_arg"], "{id}");
                assert_eq!(json!(iban.check_digits()), expected["checksum_with_arg"], "{id}");
                assert_eq!(
                    json!(iban.national_check_digits()),
                    expected["national_checksum_with_arg"],
                    "{id}"
                );
            }
            Some("oo_country_snapshot") => {
                let code = input["country"].as_str().unwrap_or_default();
                let record = country(code);
                if id == "oo-country-unknown-snapshot" {
                    assert!(record.is_none());
                    continue;
                }
                let row = record.unwrap_or_else(|| panic!("{id}: missing registry row"));
                let bank = offsets(row.bank_id_range());
                let branch = offsets(row.branch_id_range());
                let national = offsets(row.national_check_digits_range());
                let actual = json!({
                    "code": row.code(),
                    "name": row.name(),
                    "bban_length": row.bban_length().to_string(),
                    "iban_length": row.iban_length().to_string(),
                    "swift_official": flag(row.swift_official()),
                    "is_sepa": flag(row.is_sepa()),
                    "is_eu_member": row.is_eu_member(),
                    "bank_id_start": bank["start"],
                    "bank_id_stop": bank["stop"],
                    "branch_id_start": branch["start"],
                    "branch_id_stop": branch["stop"],
                    "national_checksum_start": national["start"],
                    "national_checksum_stop": national["stop"],
                });
                for (field, value) in actual.as_object().expect("country snapshot is an object") {
                    assert_eq!(*value, expected[field], "{id}: {field}");
                }
            }
            op => panic!("unknown operation: {op:?}"),
        }
    }
}

#[test]
fn registry_rows_are_self_consistent() {
    let facts: Value = serde_json::from_str(include_str!("../../../design/countries.json"))
        .expect("country facts are valid JSON");
    let facts = facts["countries"]
        .as_array()
        .expect("country facts form an array");
    for fact in facts {
        let code = fact["country"].as_str().expect("country code");
        let row = country(code).expect("registry row");
        assert_eq!(json!(row.name()), fact["name"], "{code}");
        assert_eq!(json!(row.is_sepa()), fact["is_sepa"], "{code}");
        assert_eq!(json!(row.is_eu_member()), fact["is_eu_member"], "{code}");
    }
    let rows = countries();
    assert_eq!(rows.len(), 89);
    assert!(rows.windows(2).all(|pair| pair[0].code() < pair[1].code()));
    for row in rows {
        let code = row.code();
        assert_eq!(country(code), Some(row), "{code}");
        assert!((15..=34).contains(&row.iban_length()), "{code}");
        for range in [
            row.bank_id_range(),
            row.branch_id_range(),
            row.national_check_digits_range(),
        ]
        .into_iter()
        .flatten()
        {
            assert!(
                range.start() <= range.end() && *range.end() < usize::from(row.bban_length()),
                "{code}"
            );
        }
    }
}

#[test]
fn arithmetic_validates_raw_input_before_scanning() {
    assert_eq!(mod97_10_checksum(&"0".repeat(1024)), Ok(0));
    assert_eq!(mod97_10_checksum(&"0".repeat(1025)), Err(Error::InputTooLong));
    assert_eq!(mod97_10_checksum(""), Err(Error::InvalidLength));
    assert_eq!(mod97_10_checksum("٣"), Err(Error::InvalidStructure));
    assert_eq!(find_checksum("1E00539007547034"), Err(Error::InvalidStructure));
    assert_eq!(find_checksum("BEXY000123456700").as_deref(), Ok("46"));
    assert!(!verify_checksum("BEXY000123456700"));
}

#[test]
fn diagnostic_debug_redacts_the_account_body() {
    let iban = Iban::parse("BE68539007547034").expect("Belgian fixture parses");
    assert_eq!(format!("{iban:?}"), "Iban(\"BE** **** **** 7034\")");
    assert_eq!(format!("{:?}", iban.parts()), "IbanParts { country: \"BE\", .. }");
    let owned_parts = parts(iban.as_ref()).expect("extract parts");
    assert_eq!(format!("{owned_parts:?}"), "IbanParts { country: \"BE\", .. }");
    assert_eq!(
        Error::InvalidCheckDigits.to_string(),
        "IBAN check digits are invalid"
    );
}

#[test]
fn implicit_or_impossible_national_digits() {
    assert_eq!(
        set_national_checksum("NL00ABNA0417164300").as_deref(),
        Ok("NL91ABNA0417164300")
    );
    assert_eq!(
        set_national_checksum("NL00ABNA0417164301"),
        Err(Error::InvalidNationalCheckDigits)
    );
    assert_eq!(
        set_national_checksum("NL00PSTB0000054321"),
        Err(Error::UnsupportedNationalCheck)
    );
    assert_eq!(find_national_checksum("NO0000001000020").as_deref(), Ok("0"));
    assert_eq!(
        find_national_checksum("NO0000001000080"),
        Err(Error::InvalidNationalCheckDigits)
    );
}

#[test]
fn legacy_norwegian_account_can_pass_international_checks_only() {
    let text = set_checksum("NO0000000000000").expect("international checksum is calculable");
    let iban = Iban::parse_strict(&text).expect("electronic structure is registered");
    assert_eq!(iban.national_check(), NationalCheck::Unsupported);
    assert_eq!(verify_national_checksum(&text), Ok(NationalCheck::Unsupported));
    assert_eq!(
        find_national_checksum(&text),
        Err(Error::UnsupportedNationalCheck)
    );
    assert_eq!(set_national_checksum(&text), Err(Error::UnsupportedNationalCheck));
}

#[test]
fn release_103_country_patterns() {
    let mut matched = 0;
    for case in cases(include_str!("../../../conformance/fixtures/verify.json")) {
        let id = case["id"].as_str().expect("verify fixture id");
        let (expected, structure) = match id {
            "verify-release-103-br-alphanumeric-bank" | "verify-release-103-br-numeric-account-type" => {
                (true, "8!c5!n10!n1!c1!c")
            }
            "verify-release-103-qa-alphanumeric-account" => (true, "4!a21!c"),
            "verify-release-103-sv-wrong-class" => (false, "4!a20!n"),
            _ => continue,
        };
        let iban = case["input"]["iban"].as_str().expect("electronic IBAN");
        let prefix = &iban[..2];
        let row = country(prefix).expect("registered prefix");
        assert_eq!(row.bban_structure(), structure, "{id}");
        assert_eq!(row.iban_structure(), format!("{prefix}2!n{structure}"), "{id}");
        assert_eq!(
            matches_pattern(Some(row.bban_pattern()), &iban[4..]),
            expected,
            "{id}"
        );
        assert_eq!(matches_pattern(Some(row.iban_pattern()), iban), expected, "{id}");
        assert_ne!(json!(expected), case["expected"], "{id}");
        matched += 1;
    }
    assert_eq!(matched, 4);
}
