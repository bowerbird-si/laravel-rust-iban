//! Exercises the rule through Laravel's validation engine.

use laravel::validation::{Rule, Rules, ValidationError};
use laravel_rust_iban::IbanRule;
use serde_json::{Map, Value, json};

fn input(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(object) => object,
        other => panic!("expected an object, got {other}"),
    }
}

#[tokio::test]
async fn optional_and_required_rules() {
    let optional = Rules::new().field("iban", [Rule::from(IbanRule::new())]);
    for value in [json!({}), json!({"iban": null}), json!({"iban": ""})] {
        assert!(optional.validate(&input(value)).await.is_ok());
    }
    let required = Rules::new().field("iban", [Rule::required(), IbanRule::new().into()]);
    assert!(required.validate(&Map::new()).await.is_err());
    assert!(required.validate(&input(json!({"iban": null}))).await.is_err());
    assert!(required.validate(&input(json!({"iban": ""}))).await.is_err());
}

#[tokio::test]
async fn blank_fields_skip_the_rule_and_nonblank_fields_have_a_byte_limit() {
    let optional = Rules::new().field("iban", [Rule::from(IbanRule::new())]);
    let required = Rules::new().field("iban", [Rule::required(), IbanRule::new().into()]);
    let blank = input(json!({"iban": " ".repeat(1025)}));
    assert!(optional.validate(&blank).await.is_ok());
    assert!(required.validate(&blank).await.is_err());

    let value = |padding| input(json!({"iban": format!("{}BE68539007547034", " ".repeat(padding))}));
    assert!(optional.validate(&value(1008)).await.is_ok());
    assert!(optional.validate(&value(1009)).await.is_err());
}

#[tokio::test]
async fn options_and_message() {
    let rules = Rules::new()
        .field(
            "billing_iban",
            [Rule::from(
                IbanRule::new()
                    .strict()
                    .countries(["be"])
                    .sepa_only()
                    .eu_only()
                    .national_check_digits()
                    .message("Check the :attribute."),
            )],
        )
        .label("billing_iban", "bank account");
    assert!(
        rules
            .validate(&input(json!({"billing_iban": "BE68539007547034"})))
            .await
            .is_ok()
    );
    for iban in [
        json!(123),
        json!("be68 5390 0754 7034"),
        json!("BE46000123456700"),
    ] {
        let Err(ValidationError::Invalid(errors)) =
            rules.validate(&input(json!({"billing_iban": iban}))).await
        else {
            panic!("expected a validation error");
        };
        assert_eq!(errors.errors()["billing_iban"], ["Check the bank account."]);
    }
}

#[cfg(feature = "minijinja")]
#[tokio::test]
async fn provider_registers_filters() {
    use laravel::{Application, view::view};
    use laravel_rust_iban::IbanServiceProvider;

    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_providers(|providers| {
            providers.add(IbanServiceProvider);
        })
        .with_views(|views, _| {
            views.namespace("iban_test", concat!(env!("CARGO_MANIFEST_DIR"), "/tests/views"));
        })
        .create();

    app.scope(async || {
        for (input, expected) in [
            (
                json!("be68 5390 0754 7034"),
                "BE68 5390 0754 7034|BE68539007547034|BE** **** **** 7034|true",
            ),
            (json!("not an IBAN"), "|||false"),
            (json!(123), "|||false"),
            (Value::Null, "|||false"),
        ] {
            let html = view("iban_test::filters", json!({"input": input}))
                .render()
                .unwrap_or_else(|error| panic!("{error}"));
            assert_eq!(html.as_str().trim(), expected);
        }
    })
    .await;
}

#[laravel::input]
#[validate(anyone)]
struct BillingInput {
    #[validate(required, IbanRule::new().countries(["BE"]).national_check_digits())]
    iban: String,
}

async fn billing(request: laravel::http::Request) -> laravel::Result<()> {
    let input = request.validate::<BillingInput>().await?;
    assert_eq!(input.iban, "be68 5390 0754 7034");
    Ok(())
}

#[tokio::test]
async fn rule_in_typed_input() {
    use laravel::{Application, testing::MakesHttpRequests};

    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_routing(|routes, _| {
            routes.routes(|route| {
                route.post("/billing", billing);
            });
        })
        .create();

    app.post("/billing")
        .json(json!({"iban": "be68 5390 0754 7034"}))
        .await
        .assert_successful();
    app.post("/billing")
        .json(json!({"iban": "BE46000123456700"}))
        .await
        .assert_status(422)
        .assert_invalid(&["iban"]);
}

#[tokio::test]
async fn country_filters_use_the_registry_flags() {
    let tests = [
        (IbanRule::new().sepa_only(), "GB29NWBK60161331926819", true),
        (IbanRule::new().eu_only(), "GB29NWBK60161331926819", false),
        (IbanRule::new().countries(["be"]), "GB29NWBK60161331926819", false),
        (
            IbanRule::new().sepa_only(),
            "BR7672940518367294051836729CA",
            false,
        ),
        (IbanRule::new(), "DE89370400440532013000", true),
        (
            IbanRule::new().national_check_digits(),
            "DE89370400440532013000",
            false,
        ),
    ];
    for (rule, iban, valid) in tests {
        let rules = Rules::new().field("iban", [Rule::from(rule)]);
        assert_eq!(rules.validate(&input(json!({"iban": iban}))).await.is_ok(), valid);
    }
}
