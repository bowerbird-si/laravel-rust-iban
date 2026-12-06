# Troubleshooting

Look up every `Error` variant, the check order, country and length failures, BBAN vs MOD 97-10 errors and whitespace rules.

## Error reference

`Error` is `#[non_exhaustive]`. Its messages never contain the input, so they are safe to log.

| Variant | Message | Raised when | Fix |
| --- | --- | --- | --- |
| `InputTooLong` | `IBAN input exceeds 1024 bytes` | The raw input is longer than 1024 bytes, checked before any other work | Reject oversized fields before parsing |
| `NotMachineFormat` | `IBAN must use electronic format` | `parse_strict` or `verify_strict` met a byte other than `A`–`Z` or `0`–`9` | Normalise with `Iban::parse`, or fix the stored data |
| `InvalidLength` | `IBAN input has an invalid length` | Fewer than 5 or more than 34 electronic characters, or not the country's IBAN length | Check the length in the [country registry](countries.md) |
| `InvalidStructure` | `IBAN input has an invalid structure` | The first two characters are not letters, the check digits are not digits, or the BBAN does not fit the country's structure | Look for a letter where a digit belongs, such as `O` for `0` |
| `UnknownCountry` | `IBAN country is unsupported` | The prefix is not one of the 89 registered prefixes | Use the country's real prefix, for example `FR` for French overseas departments |
| `NonCanonicalCheckDigits` | `IBAN check digits must be between 02 and 98` | The check digits are `00`, `01` or `99` | Recompute them with `find_checksum` or `set_checksum` |
| `InvalidCheckDigits` | `IBAN check digits are invalid` | MOD 97-10 does not leave a remainder of 1 | Look for a typing mistake in any character |
| `UnsupportedNationalCheck` | `IBAN national check is unsupported` | A national function ran on a country without a national algorithm, on Slovakia, or on an account the algorithm cannot handle | Use `national_check()`, which returns `NationalCheck::Unsupported` instead of an error |
| `InvalidNationalCheckDigits` | `IBAN national check digits are invalid` | The account fails or cannot satisfy the national algorithm: a Norwegian account whose check digit would be 10, or a Dutch account that fails the 11-test | Correct the account number |

## The order of checks

`Iban::parse` and `Iban::parse_strict` stop at the first failing check:

1. `InputTooLong`, from the raw input.
2. `NotMachineFormat`, for strict parsing only.
3. `InvalidLength`, when fewer than 5 or more than 34 characters remain.
4. `InvalidStructure`, when the first two characters are not upper-case letters.
5. `UnknownCountry`, when the prefix has no registry entry.
6. `InvalidLength`, again, when the length differs from the country's.
7. `InvalidStructure`, when the check digits are not digits or the BBAN does not fit the country's structure.
8. `NonCanonicalCheckDigits`, when the check digits are `00`, `01` or `99`.
9. `InvalidCheckDigits`, when MOD 97-10 fails.

## A country or length error

- A wrong length is checked against the registered length of the country, not against a general limit. A Belgian IBAN has 16 characters, a German one 22 and a British one 22. Count the electronic characters, without spaces.
- `InvalidLength` for input with fewer than five characters comes before the country lookup. An empty string is `InvalidLength`, not `UnknownCountry`.
- An unregistered prefix is `UnknownCountry`, and the free function `parts` returns the header without country-specific parts for it. Territories use their parent's prefix: French overseas departments use `FR`, the Åland Islands `FI`, and Guernsey, Jersey and the Isle of Man `GB`.
- `country("BEL")` and other codes that are not exactly two ASCII letters return `None`; the lookup ignores case.

## BBAN failures versus MOD 97-10 failures

`InvalidStructure` and `InvalidCheckDigits` mean different things:

- `InvalidStructure` is raised first. The BBAN has a letter where the country's structure needs a digit, or the other way round. A typo such as `O` for `0` usually shows up here, because the structure check runs before the checksum.
- `InvalidCheckDigits` means the characters have the right shape but the international check digits do not match them. Either the check digits or another character is wrong.
- `Iban::parse` checks only the international check digits. A valid IBAN can still fail its national check: `iban.national_check()` returns `NationalCheck::Invalid`. See [National check digits](national-check-digits.md).
- A suggestion from `mistranscription_suggestions` is a guess to show a person, never a correction to apply.

## Whitespace, case and tags

- `Iban::parse`, `verify` and `to_machine_format` upper-case ASCII letters, remove leading spaces, tabs, line breaks, vertical tabs and NUL bytes, remove one leading `IBAN` or `IIBAN` tag, and drop every other byte that is not a letter or digit. That includes dashes, dots and non-breaking spaces.
- `parse_strict` and `verify_strict` accept only upper-case `A`–`Z` and `0`–`9`: lower case, spaces and a tag are `NotMachineFormat`.
- The 1024-byte limit applies to the raw input, before normalisation, so a long run of padding can make a valid IBAN fail with `InputTooLong`.
- `to_human_format` only removes ASCII spaces and groups the rest by four. It keeps dashes and lower case, so parse first when formatting pasted input.
- `to_obfuscated_format` needs six characters after normalisation and returns `InvalidLength` for fewer. `Iban::obfuscated_format` always works.

## Common problems

### `IbanRule` lets an empty field through

Laravel skips the rule for missing and blank values. Add `Rule::required()` for mandatory fields. A blank string longer than 1024 bytes also passes the rule, so check `str::len()` yourself if you store raw input.

### `IbanRule` rejects a number

A non-string value other than null fails with the rule's message. Send the IBAN as a JSON string.

### `countries` or `national_check_digits` rejects a good IBAN

- A second call to `countries` replaces the first list instead of adding to it.
- The conditions combine with AND: `sepa_only()` plus `countries(["CH"])` accepts only countries that are in both.
- `national_check_digits()` fails `NationalCheck::Unsupported` as well as `Invalid`. Most countries have no national check, so combine it with `countries` for the countries that do.

### A valid Dutch, Norwegian or Macedonian IBAN is `Unsupported`

Dutch accounts that start with `000`, Norwegian accounts with zeros in positions five and six of the BBAN (a legacy calculation), and North Macedonian BBANs with letters pass the international check and return `NationalCheck::Unsupported`. Note also that some valid Dutch accounts issued since July 2020 fail the legacy eleven-test (`NationalCheck::Invalid`). Slovak accounts are verified but cannot be set or found.

### `set_national_checksum` returns an error for a Dutch IBAN

The Dutch setter only recalculates the international check digits, and only when the account passes the 11-test. Otherwise it returns `InvalidNationalCheckDigits`, or `UnsupportedNationalCheck` for an account starting with `000`.

### `account()` includes more than the account number

The account part runs from the end of the branch identifier, or the bank identifier when there is no branch, to the end of the BBAN. It includes any trailing national check digits.

### The template filters are missing

`IbanServiceProvider` adds `iban_human`, `iban_machine`, `iban_obfuscated` and `iban_valid` only with the `minijinja` feature. Without the feature the provider registers nothing.

### A valid IBAN is rejected by the bank

A valid IBAN has a correct format, country, length and check digits. It does not prove that the account exists, belongs to the payee or takes part in a particular payment scheme.

## Next steps

- [Getting started](getting-started.md) — parse a pasted IBAN and match `Error` variants.
- [Working with IBANs](ibans.md) — formats, parts, strict parsing, and check digits.
- [National check digits](national-check-digits.md) — per-country algorithms and edge cases.
- [Validation and templates](validation.md) — `IbanRule` options and MiniJinja filters.
- [Cookbook](cookbook.md) — tested recipes for SEPA payouts, masking, and form validation.
