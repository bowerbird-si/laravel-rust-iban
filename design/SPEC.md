# IBAN Behaviour Specification

This document specifies the observable behaviour of [`globalcitizen/php-iban`](https://github.com/globalcitizen/php-iban) (`v5.03b`, commit `9f4538ec90777770b12844ba2d12b99ff649263d`, licensed under `LGPL-3.0-only`) for an independent MIT implementation in Rust (`laravel-rust-iban-core` and `laravel-rust-iban`), produced under the two-session process for copyleft upstreams.

## 1. Boundary and Provenance

`globalcitizen/php-iban` is licensed under `LGPL-3.0-only`. `laravel-rust-iban` and `laravel-rust-iban-core` are licensed under `MIT`.

- **Implementers MUST NOT read the PHP package's source code, tests, or data files.**
- Implement exclusively from this specification, the public standards cited in Section 2, independent primary data sources, and the black-box PHP parity fixtures in `conformance/fixtures/`.
- `README.md` MUST keep its `## Provenance` section stating that the package is an independent implementation containing no code from `globalcitizen/php-iban`, and `NOTICE` MUST keep the copyleft notice disclaiming ported code.
- **No BIC scope:** `globalcitizen/php-iban` v5.03b has no BIC functionality. Scope is IBAN validation, formatting, parsing, check digits, national check digits, mistranscription suggestions, and country registry metadata.

---

## 2. Public Standards and Primary Data Sources

### 2.1 Normative Standards

1. **ISO 13616-1:2020** (Structure of the IBAN; preview of clauses 1–7: `https://cdn.standards.iteh.ai/samples/81090/ab77d634b898429f99ee4b13ab8ffe8a/ISO-13616-1-2020.pdf`) and **ISO 13616-2:2020** (registration authority).
   - §5: the IBAN format is `2!a2!n30c`: a two-letter country code, two numeric check digits, and a BBAN of up to 30 characters with one fixed length per country and a bank identifier at a fixed position and length.
   - §4 conventions: `n` digits, `a` upper-case letters, `c` upper- or lower-case alphanumeric characters, `e` blank space; `nn!` fixed length.
   - §5 c): ISO 13616-1 itself permits upper- and lower-case letters in the BBAN.
   - §6.2 (checking): delete blank spaces, move the first four characters to the right-hand end, convert letters to digits (`A=10` … `Z=35`), apply ISO/IEC 7064 MOD 97-10; the IBAN is valid when the remainder is 1.
   - §6.3 (generating): append the country code and `"00"` to the BBAN, convert the letters, apply MOD 97-10; **§6.3.3 NOTE: the check digits can only be in the range `[02..98]`**. A string whose check digits are `00`, `01` or `99` is not a canonical IBAN even when its remainder is 1.
2. **ISO/IEC 7064:2003, MOD 97-10.** Check digits are `98 - (value mod 97)`, a two-digit decimal string from `"02"` to `"98"`.
3. **ECBS EBS 204 and its implementation guidelines ECBS SIG203 V3.2 (August 2003)** — the European supplementary rules the port follows for the electronic format (public copy: `https://www.fisg.it/funzioni/php-iban/docs/ECBS%20standard%20implementation%20guidelines%20SIG203V3.2.pdf`; home `https://www.ecbs.org`).
   - §5.1: only upper-case letters in the BBAN.
   - §5.2: fixed-length BBAN per country.
   - §5.3: explicit bank identification code, fixed in position and length per country.
   - §5.4.1: paper format in groups of four characters separated by a blank. §5.4.2: the tag `IBAN` is printed in paper forms but is not part of the IBAN.
   - §8.2: when capturing an IBAN, delete the preceding tag `IBAN` and all non-alphanumeric characters before validating it.
4. **ECBS TR201 V3.23 (February 2007), Register of European Account Numbers** — national account number structures and check algorithms (`https://www.cnb.cz/export/sites/cnb/cs/platebni-styk/.galleries/iban/download/TR201.pdf`; printed page numbers below). Sections cited here were read on 2026-12-04: Belgium §23–24, France §56–57, Italy §82–85, Netherlands §110–111, Norway §113–115, Montenegro §106–107, Portugal §120–122, Serbia §127–128, Slovak Republic §129–131, Slovenia §133–135, Spain §137–139, and Table 4 notes on territories.

**Electronic (machine) format in this port:** upper-case ASCII letters and digits only (`A-Z`, `0-9`), no separators, no `IBAN` tag — the ECBS EBS 204 form, which also satisfies ISO 13616-1. **Paper (human) format:** the electronic format in groups of four characters separated by one ASCII space, the last group holding one to four characters.

### 2.2 Country Registry Data (SWIFT IBAN Registry)

The [country table](countries.md) and its [machine-readable facts](countries.json) specify all 89
prefixes in the [SWIFT IBAN Registry Release 103 PDF](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf)
(September 2026). Each row cites its page. The files record the IBAN length, BBAN structure, bank and
branch offsets, and the derived account slice used by the port. The BBAN length is the IBAN length
minus four. The notation uses fixed lengths (`!`) and character classes (`n` for digits, `a` for uppercase
letters, `c` for alphanumeric characters, and `e` for a blank). Preserve the published field boundaries
even when adjacent fields have the same class. The electronic validator uses ASCII.

Use `countries.json` as the structural input for deterministic registry generation. Validate the prefix
count, unique prefixes, lengths, and BBAN ranges before emitting the sorted registry. Include the
Release 103 PDF and the supplemental metadata sources in the generator's provenance.

The Release 103 TXT SHA-256 is **to be pinned by a maintainer after a browser download**. Record the
release, download date, and digest of the exact downloaded bytes. Use the TXT to cross-check the
structural facts once it is pinned. The structural table and its use by implementers are independent of
that download. Keep both raw SWIFT files outside Git.

The ports follow Release 103 when it differs from PHP. The strict fixtures record that PHP rejects a
letter in the Brazilian bank identifier, a digit in Brazilian BBAN position 24, and a letter at the start
of the Qatari account slice. Release 103 allows each. PHP accepts a digit in the Salvadoran bank
identifier, where Release 103 requires letters.

The [offset audit](differences.json) records the 11 differences found by comparing the
registered bank and branch positions and the derived account slices with PHP parts across all 89
prefixes. The ports follow the registered positions in every row. France has a blank branch field
in Release 103 and therefore exposes no branch and an account slice beginning at BBAN position 6.
The French RIB check uses the five branch digits at positions 6–10 as defined in ECBS TR201.

### 2.3 Independent Sources for Supplemental Country Metadata

Metadata that the SWIFT registry file does not carry MUST come from independent public primary sources and be merged by the generator script, each field with its source recorded in the generated file's header:

| Metadata field | Primary public source |
| --- | --- |
| Country name | Unicode CLDR 49.0.0 English territory names |
| ISO 3166-1 alpha-2 | ISO 3166-1 code list (ISO 3166-2 where the registry lists subdivisions) |
| IANA ccTLD | IANA Root Zone Database (`https://www.iana.org/domains/root/db`) |
| Official currency (ISO 4217 alpha-3) | SIX Group ISO 4217 current currency and funds list |
| Central bank name and URL | Bank for International Settlements central bank directory (`https://www.bis.org/cbanks.htm`) |
| SEPA membership | **EPC409-09 v8.0 (24 December 2025), List of SEPA Scheme Countries** (`https://www.europeanpaymentscouncil.eu/sites/default/files/kb/file/2025-12/EPC409-09%20EPC%20List%20of%20SEPA%20Scheme%20Countries%20v8.0.pdf`). It is authoritative for the port where it differs from the SWIFT registry's SEPA column (it includes `ME` and `MK`). |
| EU / EFTA membership | Official European Union and EFTA member-state lists |

### v0.1.0 registry fields

The first release uses the checked-in [country facts](countries.json) for all 89 prefixes. Their BBAN
structures, lengths and bank and branch ranges come from Release 103. Use the documented national
checksum ranges and derive the account slice, BBAN length, IBAN notation, pattern getters and SWIFT
registration flag from the structural data.

- `name` uses the default English territory label in [Unicode CLDR 49.0.0](https://github.com/unicode-org/cldr-json/blob/a4b67247b446fd51b475991017a2481911210c60/cldr-json/cldr-localenames-full/main/en/territories.json).
- `is_sepa` follows the IBAN column of [EPC409-09 v8.0, §5](https://www.europeanpaymentscouncil.eu/sites/default/files/kb/file/2025-12/EPC409-09%20EPC%20List%20of%20SEPA%20Scheme%20Countries%20v8.0.pdf), issued 24 December 2025.
- `is_eu_member` follows the [European Union's official list of member states](https://european-union.europa.eu/principles-countries-history/eu-countries_en).

The generator consumes these three fields directly from the checked-in facts. Its source header
records their provenance. The [difference audit](differences.json) records the result of comparing each
membership flag with PHP for all 89 prefixes.

| Decision | Country getter abilities (prefix `iban.country.`) |
| --- | --- |
| Implement and test in v0.1.0 | `list`, `name`, `bban_format_swift`, `bban_format_regex`, `bban_length`, `iban_format_swift`, `iban_format_regex`, `iban_length`, `bank_id_offsets`, `branch_id_offsets`, `national_checksum_offsets`, `swift_official`, `is_sepa`, `is_eu_member` |
| Defer beyond v0.1.0 | `domestic_example`, `bban_example`, `iban_example`, `registry_edition`, `iana`, `iso3166`, `parent_registrar`, `currency_iso4217`, `central_bank_url`, `central_bank_name`, `membership` |

The deferred rows stay `planned` in `parity.toml`, with a reason recording the release scope. The
in-scope rows also stay `planned` until the implementation has tests for them. The generator and
public getters for v0.1.0 require no official example values from SWIFT or PHP. Tests use synthetic
BBANs and IBANs, including the 89-prefix validation fixtures. Supplemental sources for the deferred
abilities are retained for future releases.

### 2.4 Supported Prefixes (Locked)

Both ports use the 89 prefixes in the country table in Section 2.2. The first two characters are a country prefix. A bank name or
bank identifier belongs to the country-specific BBAN layout and never changes the prefix or length
rules. Registry membership alone controls which prefixes are accepted.

- **Non-SWIFT formats are out of scope.** PHP also validates formats that SWIFT does not register (observable through its public API: `AA` returns SWIFT flag `"0"`, fixture `country-swift-official-aa`). The port rejects every prefix that has no row in the SWIFT Release 103 file. This is a deliberate divergence: the port's source of truth has no entry for them. They may be added in a later minor release, one issue per country, each backed by a public central-bank specification and its own fixtures.
- **No territory aliases beyond the registry file.** EPC409-09 v8.0 §5 lists the IBAN country code used for each dependent territory: `FR` for French Guiana, Guadeloupe, Martinique, Mayotte, Réunion, Saint Barthélemy, Saint Martin and Saint-Pierre-et-Miquelon; `FI` for Åland Islands; `GB` for Guernsey, Jersey and the Isle of Man. ECBS TR201 V3.23 Table 4 notes 3 and 4 say the same for the Faroe Islands and Greenland (registered under their own prefix with the Danish structure). PHP additionally accepts separate alias prefixes such as `AX` and `GF` (fixtures `country-parent-registrar-ax`, `natcheck-gf-territory-unwired-in-php`). The port supports a territory prefix only when the SWIFT registry file has a row for it; otherwise the parent's prefix is the only supported one (a documented divergence from PHP).
- **Registry facts differ from PHP's.** PHP's data is a late-2024 snapshot with errors (for example `MA` reporting a BBAN length of 26 for a 28-character IBAN, and an inverted branch identifier range for `NL`). The port follows SWIFT Release 103, EPC409-09 v8.0 and the sources in 2.3, and lists every resulting difference under "Differences from PHP".

---

## 3. Observable Behaviour Specification (All 59 Abilities)

Every ability below corresponds one-to-one with a `[[ability]]` row in `parity.toml`. Where PHP exhibits a defect or quirk, this section records PHP's observed output (proven by `conformance/fixtures/`) and the behaviour the port MUST implement instead.

### 3.1 Core Validation

1. **`iban.verify`** (core) — `verify_iban($iban, false)` / `IBAN::Verify()`
   - Returns `true` when `Iban::parse` succeeds and `false` on any parse error. Parsing checks the
     following conditions in order and returns the first error.
     1. More than 1024 raw bytes gives `InputTooLong`.
     2. Lenient parsing normalises with `iban.format.machine`. Strict parsing checks the raw bytes
        and gives `NotMachineFormat` if any byte is outside ASCII `A–Z` and `0–9`.
     3. Fewer than 5 or more than 34 electronic characters gives `InvalidLength`.
     4. A non-letter in the first two positions gives `InvalidStructure`. A two-letter prefix
        absent from the registry gives `UnknownCountry`.
     5. A length other than the country's exact registered IBAN length gives `InvalidLength`.
     6. A non-digit in the next two positions, or a BBAN that fails the country's registered
        sequence of fixed-width fields, gives `InvalidStructure`.
     7. A numeric pair outside `02..=98` gives `NonCanonicalCheckDigits`. Otherwise a MOD 97-10
        remainder other than 1 gives `InvalidCheckDigits`.
   - A matching checksum cannot repair a country, length or structure error. The synthetic cases
     with IDs ending in `with-valid-mod97` exercise these independent checks.
   - **Check-digit range:** PHP returns `true` for IBANs whose check digits are `00`, `01` or `99` when the remainder is 1 (fixtures `verify-be-check-digits-00-noncanonical`, `-01-`, `-99-`). The port MUST reject them: canonical check digits are `02..=98` (ISO 13616-1:2020 §6.3.3). `iban_find_checksum` never produces them (fixtures `checksum-find-be-02`, `checksum-find-be-98` show PHP's own range).
   - `verify` does **not** check national check digits; that is `iban.national_checksum.verify`.

2. **`iban.verify.machine_format_only`** (core) — `verify_iban($iban, true)` / `IBAN::VerifyMachineFormatOnly()`
   - Returns `true` when `Iban::parse_strict` succeeds. Strict parsing preserves the raw text.
     An uppercase tag joined directly to an otherwise valid IBAN begins with country `IB` or
     `II`. With a blank or colon after the tag, the input fails the machine-format check first.
   - **Observed PHP behaviour (fixture `verify-strict-fr-lowercase-bban-php-quirk`):** PHP returns `true` for `FR1420041010050500013m02606`. ISO 13616-1:2020 §5 permits lower-case letters in BBAN `c` positions, so this is not a standards violation; ECBS SIG203 V3.2 §5.1 restricts the electronic IBAN to upper-case letters.
   - **Port behaviour:** strict mode requires the ECBS electronic format — upper-case `A-Z` and digits only — and rejects every lower-case letter. This is a deliberate divergence from PHP, documented in `parity.toml` and "Differences from PHP". Lenient mode upper-cases the input, so users who paste lower-case IBANs lose nothing.
   - **Input length limit:** the parser counts bytes before trimming or scanning. Fallible
     operations return `InputTooLong`, predicates return `false`, and suggestions return an
     empty list. Laravel skips optional blank values before calling the rule, so those values
     do not reach the parser. Nonblank strings processed by the rule are subject to the cap.
     PHP accepts the oversized padded input in fixture `verify-be-padded-over-1024-bytes`.

### 3.2 Formatting

3. **`iban.format.machine`** (core) — `iban_to_machine_format($iban)` / `IBAN::MachineFormat()`
   - After the raw length check, uppercase ASCII letters and strip leading ASCII space, tab, LF,
     CR, vertical tab and NUL. Strip at most one leading `IIBAN` or `IBAN` tag, with or without a
     separator. Finally, drop each byte outside `A-Z` and `0-9` (ECBS SIG203 V3.2 §8.2).
   - Form feed, non-breaking space and punctuation survive the leading trim. A tag behind one of
     those characters survives tag removal, even though the byte that hid it is dropped later.
     The tag must be contiguous at the tag-removal step. See the `format-machine-*-before-tag`
     cases and `format-machine-tag-with-interior-space`.
   - Observed outputs: `"  iban be68-5390-0754-7034\n"` → `"BE68539007547034"`; `"IIBAN GB29-NWBK-6016-1331-9268 19"` → `"GB29NWBK60161331926819"`; `"IBANIBANBE68539007547034"` → `"IBANBE68539007547034"` (one tag only); `"IBAN"` → `""`; non-breaking spaces (`U+00A0`) are removed like any other non-alphanumeric character (fixture `format-machine-nbsp`).
   - Trailing whitespace is not stripped before the tag removal but is removed with the other non-alphanumeric characters. In Rust, operate on bytes: every byte outside the ASCII ranges is dropped, which also drops all bytes of multi-byte UTF-8 characters.

4. **`iban.format.human`** (core) — `iban_to_human_format($iban)` / `IBAN::HumanFormat()`
   - Groups into blocks of four characters separated by one ASCII space (ECBS SIG203 V3.2 §5.4.1): `"BE68539007547034"` → `"BE68 5390 0754 7034"`; `"NO9386011117947"` → `"NO93 8601 1117 947"`.
   - **Observed PHP quirk (fixture `format-human-unclean-dashes-php-quirk`):** on `"be68-5390"` PHP outputs `"be68 -539 0"`; it removes ASCII spaces only and groups bytes without normalising.
   - **Port behaviour:** provide `Iban::human_format()` on a validated `Iban` (always correct), and make the free function on raw strings remove ASCII spaces and group characters exactly as PHP does, so that clean inputs agree byte for byte. Inputs containing characters outside `A-Z`, `0-9` and space are documented as unspecified for the free function (use `to_machine_format` first).

5. **`iban.format.obfuscated`** (core) — `iban_to_obfuscated_format($iban)` / `IBAN::ObfuscatedFormat()`
   - Normalises to machine format, keeps the first two characters (country code) and the last four, replaces every character between them with `*`, and formats the result in groups of four: `"BE68539007547034"` → `"BE** **** **** 7034"`; `"HU69107000246667654851100005"` → `"HU** **** **** **** **** **** 0005"`; a six-character input `"BE6853"` → `"BE68 53"` (nothing to mask).
   - **Observed PHP defect (fixtures `format-obfuscated-4-chars-php-defect`, `-2-chars-`):** for machine-format lengths of five or less PHP duplicates characters (`"BE68"` → `"BEBE 68"`, `"BE"` → `"BEBE"`).
   - **Port behaviour:** an obfuscated form exists only for a validated `Iban` (at least 15 characters), so the defect cannot occur. The free function returns an error for input shorter than six characters after normalisation. Document the difference.

### 3.3 ISO/IEC 7064 MOD 97-10 Check Digits

6. **`iban.checksum.verify`** (core) — `iban_verify_checksum($iban)` / `IBAN::VerifyChecksum()`
   - Normalises to machine format. Require 5 to 34 characters, two initial letters and two decimal
     check digits in `02..=98`. Move the first four characters to the end and convert letters to
     their decimal values. Return `true` when the remainder is 1. This helper checks arithmetic and
     the header only. Country registration, country-specific length and BBAN structure belong to
     full validation. PHP's arithmetic helper also accepts the three non-canonical pairs when the
     remainder is 1 (fixtures `checksum-verify-be-00-noncanonical`, `-01-`, `-99-`).
7. **`iban.checksum.find`** (core) — `iban_find_checksum($iban)` / `IBAN::FindChecksum()`
   - Sets positions 2–3 to `"00"`, rearranges `bban + country + "00"`, converts letters, and returns `98 - (value mod 97)` as two zero-padded digits: `"SA0080000000608010167519"` → `"03"`; `"BE00539000006393"` → `"98"`.
   - After normalisation, require 5 to 34 characters and an initial pair of letters. The next two
     positions can be any electronic characters, since they are replaced with zeros. Registration
     and country-specific length are outside this helper's contract. PHP returns `"98"` for empty
     input (fixtures `checksum-find-empty`, `checksum-set-empty`), which gives `InvalidLength` in
     the port. A malformed country field gives `InvalidStructure`.
8. **`iban.checksum.set`** (core) — `iban_set_checksum($iban)` / `IBAN::SetChecksum()`
   - Normalises and returns `country + find_checksum + bban`: `"be99 5390 0754 7034"` → `"BE68539007547034"`.
9. **`iban.checksum.string_replace`** — `iban_checksum_string_replace($s)` / `IBAN::ChecksumStringReplace()`
   - Replaces each upper-case letter `A`–`Z` by its decimal value `"10"`–`"35"`; digits and all other characters, including lower-case letters, are untouched (fixtures `checksum-string-replace-alphabet`, `-gb-rearranged`, `-lowercase-untouched`).
10. **`iban.checksum.mod97_10`** — `iban_mod97_10($numeric)`: `true` when the remainder helper
    succeeds and returns 1. Must handle digit strings longer than 64 bits (fixture
    `checksum-mod97-long-over-64bit`, 38 digits).
11. **`iban.checksum.mod97_10_checksum`** — `iban_mod97_10_checksum($numeric)`: return the remainder
    in `0..=96` using digit-by-digit arithmetic (`"539007547034111400"` → `30`). Accept one to
    1024 ASCII digits, including leading zeros. Empty input gives `InvalidLength`, a non-digit
    gives `InvalidStructure` and an oversized input gives `InputTooLong`.
12. **`iban.config.disable_gmp`** — PHP can switch its MOD 97 arithmetic between the GMP extension and a pure-PHP path (fixture `checksum-mod97-no-gmp-long` exercises the second). Both give identical results.
    - **Expected divergence:** the port has one arithmetic path (constant-space modular arithmetic in Rust). Mark `diverged` with that reason.

### 3.4 Component Extraction

All part extractors normalise input to machine format first. Registry offsets are zero-based inclusive indices within the **BBAN** (the part after the four-character `CCDD` header).

13. **`iban.parts.all`** (core) — `iban_get_parts($iban)` / `IBAN::Parts()`: the seven parts together: `checksum`, `bban`, `bank`, `country`, `branch`, `account`, `nationalchecksum` (that is PHP's key order).
14. **`iban.parts.country`** (core) — `iban_get_country_part($iban)` / `IBAN::Country()`: the first two characters.
15. **`iban.parts.checksum`** (core) — `iban_get_checksum_part($iban)` / `IBAN::Checksum()`: characters 2–3.
16. **`iban.parts.bban`** (core) — `iban_get_bban_part($iban)` / `IBAN::BBAN()`: characters 4 to the end.
17. **`iban.parts.bank`** (core) — `iban_get_bank_part($iban)` / `IBAN::Bank()`: the BBAN slice at the country's bank identifier range, or `None` when the country has none (fixture `parts-bank-dz-none`).
18. **`iban.parts.branch`** (core) — `iban_get_branch_part($iban)` / `IBAN::Branch()`: the BBAN slice at the country's branch identifier range, or `None`. The port follows SWIFT's branch identifier position; `NL` has none.
19. **`iban.parts.account`** (core) — `iban_get_account_part($iban)` / `IBAN::Account()`: the BBAN from the end of the branch identifier (or of the bank identifier when there is no branch identifier) to the end of the BBAN, including any trailing national check digits (for `BE68539007547034`: bank `"539"`, account `"007547034"`); `None` when the country has neither identifier.
20. **`iban.parts.national_checksum`** (core) — `iban_get_nationalchecksum_part($iban)` / `IBAN::NationalChecksum()`: the BBAN slice at the country's national check digit range, or `None` (fixtures `parts-natcheck-be`, `-al-single-digit`, `-de-none`).

### 3.5 National Check Digits

The raw national operations use the country and BBAN. A wrong international MOD-97 pair leaves
the national check result unchanged. With `BE69539007547034`, PHP's full IBAN verification returns
`false`, its national verification returns `true`, and its national finder returns the key `34` (an
integer in PHP). Its national setter returns `BE68539007547034`, which repairs the international
pair even though the national key was already correct. With `BE69539007547035`, national verification
returns `false` and the setter repairs both pairs to the same result. See the
`natcheck-be-bad-international-checksum-*` and `natcheck-be-bad-both-checksums-*` fixtures.

National check digit operations take a machine-format IBAN whose length equals the country's registered length. PHP returns `""` when the country has no national check digit algorithm or the length does not match. The port returns a typed verdict: `Valid`, `Invalid`, or `Unsupported` (no algorithm, or a documented exemption).

21. **`iban.national_checksum.verify`** (core) — `iban_verify_nationalchecksum($iban)` / `IBAN::VerifyNationalChecksum()`: whether the national check digit(s) or implicit account check satisfy the country's algorithm.
22. **`iban.national_checksum.find`** — `iban_find_nationalchecksum($iban)` / `IBAN::FindNationalChecksum()`: the expected national check digit string for countries with an explicit check digit slice; unsupported for `NL` (implicit) and `SK` (verify only).
23. **`iban.national_checksum.set`** — `iban_set_nationalchecksum($iban)` / `IBAN::SetNationalChecksum()`: writes the national check digit(s) into the BBAN and **recalculates the IBAN check digits** so the result is a valid IBAN.

The registered formats with both an alphanumeric account field and a PHP national check are
`FR`, `MC`, `IT`, `SM` and `MK`. PHP maps each French or Monegasque account letter to one digit
under the RIB mapping (fixtures `natcheck-fr-rib-letter*`, `natcheck-mc-rib-letter*` and their
digit counterparts). Italy and San Marino use the odd and even CIN weights. North Macedonia uses
a numeric national check as described below.

The eight national check digit families (the 29 countries PHP implements), specified from the public standards:

24. **`iban.national_checksum.be`** (core; priority for Belgian billing) — **Belgium (`BE`)**, ECBS TR201 V3.23 §23
    - The 12-digit BBAN is a 10-digit number followed by two check digits. Divide the first 10 digits by 97: if the remainder is 0 the check digits are `"97"`; otherwise the check digits are the remainder, written as two digits (`"01"`..`"96"`).
    - **Observed PHP defects (fixtures `natcheck-be-rem0-*`, `natcheck-be-single-digit-*`):**
      1. Remainder 0 (`BE54000000009797`): PHP's `verify` returns `false`, `find` returns `0`, `set` returns the 15-character string `"BE5400000000970"`.
      2. Remainder 1 to 9 (`BE96000000000505`): PHP's `find` returns the integer `5` and `set` returns the 15-character string `"BE2400000000055"`.
    - **Port behaviour:** follow TR201 §23 exactly (`"97"` for remainder 0, always two digits). `find` returns a string. Test the four BE cases (two-digit remainder, single-digit remainder, remainder 0, invalid check digits) with fixtures, and record the difference.
25. **`iban.national_checksum.es`** — **Spain (`ES`)**, ECBS TR201 V3.23 §138
    - The 20-digit BBAN is 4-digit bank code + 4-digit branch code + 2 check digits + 10-digit account number. The first check digit validates bank and branch code, the second the account number. Each is a Modulus 11 check with weights `1, 2, 4, 8, 5, 10, 9, 7, 3, 6` applied to a 10-digit string (`"00" + bank + branch`, respectively the account number): the remainder is subtracted from 11; a result of 11 becomes 0 and a result of 10 becomes 1.
26. **`iban.national_checksum.fr_rib`** — **France (`FR`) and Monaco (`MC`)**, ECBS TR201 V3.23 §56
    - The BBAN is 5-digit bank code + 5-digit branch code + 11-character account number + 2-digit key (clé RIB). Composed without separators, with letters converted by `A,J=1; B,K,S=2; C,L,T=3; D,M,U=4; E,N,V=5; F,O,W=6; G,P,X=7; H,Q,Y=8; I,R,Z=9`, the 23-digit number must be divisible by 97.
    - Equivalently the key is `97 - (bank + branch + account as a number) × 100 mod 97`, as two digits `"01"`..`"97"`.
    - PHP also applies this key to other formats it accepts (fixtures `natcheck-bj-uemoa-rib-verify`, `natcheck-ga-cemac-rib-verify`), and returns `""` for the alias prefix `GF` (fixture `natcheck-gf-territory-unwired-in-php`). Only `FR` and `MC` are in the port's scope (Section 2.4).
27. **`iban.national_checksum.it_cin`** — **Italy (`IT`) and San Marino (`SM`)**, ECBS TR201 V3.23 §82–83 (§85: San Marino uses the Italian structure with country code `SM`)
    - The 23-character BBAN starts with the alphabetic check digit (CIN). It is computed over the following 22 characters (5-digit bank code, 5-digit branch code, 12-character account number). The first of the 22 is in an odd position.
    - Odd positions: `0/A=1, 1/B=0, 2/C=5, 3/D=7, 4/E=9, 5/F=13, 6/G=15, 7/H=17, 8/I=19, 9/J=21, K=2, L=4, M=18, N=20, O=11, P=3, Q=6, R=8, S=12, T=14, U=16, V=10, W=22, X=25, Y=24, Z=23`.
    - Even positions: digits use their face values (`0`–`9`), and letters use `A=0` through `Z=25`.
    - The sum mod 26 is the check digit: `0=A` … `25=Z`.
    - Fixtures `natcheck-it-cin-tr201-example-*` record PHP's verdict for four example strings published in TR201 p. 85.
    - The synthetic `natcheck-it-cin-*` cases distinguish the two position mappings. With otherwise zero
      coordinates, `ZA` at the start of the account gives CIN `H`, and `AZ` gives `K`. Replacing a single
      `0` with `A` at either parity leaves the all-zero CIN `L` unchanged.
28. **`iban.national_checksum.mod97_10`** — **ISO/IEC 7064 MOD 97-10 over the whole BBAN**: Montenegro (`ME`, TR201 §107), Portugal (`PT`, §121), Serbia (`RS`, §128), Slovenia (`SI`, §134), also Macedonia (`MK`) and Timor-Leste (`TL`, not in TR201 V3.23)
    - The BBAN, read as a number, must have remainder 1 modulo 97. The two trailing check digits are `98 - (BBAN body × 100 mod 97)`, in the canonical range `"02"`..`"98"`.
    - TR201 pp. 99–101 describe the numeric domestic account and the alphanumeric IBAN layout.
      With a letter in the North Macedonian account positions, PHP's national finder returns the
      empty string and its national verifier returns `false`. Its setter removes the two national digits
      and recalculates the international pair on the resulting short string. This happens even with the
      national pair that letter expansion (`A=10` through `Z=35`) would have produced. Both ports treat
      the national check as unsupported for that valid BBAN structure, and the setter reports unsupported.
      Full IBAN verification still uses the registered alphanumeric format and international MOD-97.
      The `natcheck-mk-letter-*` and `verify-mk-registered-letter-*` fixtures show these results.
    - **Observed PHP defect (fixtures `natcheck-pt-mod97-q0-*`, `natcheck-pt-mod97-q1-*`):** when `(body × 100) mod 97` is 0 or 1, PHP's `find` returns the non-canonical keys `"01"` and `"00"` instead of `"98"` and `"97"`, its `verify` returns `false` for the canonical keys and `true` for the non-canonical ones, and its `set` writes the non-canonical key.
    - **Port behaviour:** produce and require the canonical key (`"98"`, `"97"`). Document the difference.
    - **Observed PHP gap (fixtures `natcheck-rs-bank908-skipped`, `natcheck-si-bank01-skipped`):** PHP returns `""` (no verdict) for every Serbian IBAN with bank code `908` and every Slovenian IBAN whose five-digit registered bank identifier starts with `01`. TR201 §128 publishes a bank `908` account (`908-0000000020501-70`, with the `RS` prefix `RS35908000000002050170`) that satisfies the rule, and §134 states that all Slovenian financial institutions apply it. The synthetic Slovenian case `SI56010001234567874` passes the registered length and both checksum calculations. **Port behaviour:** apply MOD 97-10 uniformly, without bank exemptions. Document the difference.
29. **`iban.national_checksum.nl`** — **Netherlands (`NL`)**, ECBS TR201 V3.23 §110 (11-test)
    - For the 10-digit account number `d0..d9`, `10·d0 + 9·d1 + … + 2·d8 + 1·d9` must be divisible by 11.
    - §110 exempts former Postbank accounts: when the first three digits are zeros (an account number of at most seven significant digits), no validation is possible.
    - **Observed PHP behaviour (fixtures `natcheck-nl-*`):** PHP exempts every IBAN whose bank code is `INGB` instead, returns `""` for `find`, and for `set` returns the IBAN unchanged (with recalculated IBAN check digits) when valid and `""` when invalid.
    - **Port behaviour:** `verify` returns `Valid` / `Invalid`, or `Unsupported` for an account number that starts with three zeros (TR201 §110's structural rule, in place of PHP's bank-code exemption); `find` returns unsupported; `set` returns the IBAN with recalculated IBAN check digits when valid, an error otherwise. Document both differences.
    - TR201 §111 publishes two accounts that show both differences: `NL69INGB0123456789` (its account number passes the 11-test, but PHP returns `""` because of the bank code) and `NL77PSTB0000054321` (its account number starts with three zeros, yet PHP's 11-test returns `true`). Fixtures `natcheck-nl-tr201-ingb-passes-11test-skipped`, `natcheck-nl-tr201-pstb-000-prefix-php-gap`.
30. **`iban.national_checksum.no`** — **Norway (`NO`)**, ECBS TR201 V3.23 §114
    - The 11-digit BBAN is a 10-digit number and one check digit. Weights `5, 4, 3, 2, 7, 6, 5, 4, 3, 2` apply to the ten digits from left to right. The remainder of the sum modulo 11 is subtracted from 11 to give the check digit; remainder 0 gives check digit 0; a remainder of 1 (check digit 10) cannot be used, so such account numbers are invalid.
    - §114 also describes a legacy form (digits 5 and 6 zero) with a different calculation. The port reports `Unsupported` for national operations on that form. International validation still uses the registered structure.
    - **Observed PHP defect (fixtures `natcheck-no-find-corrupted-php-defect`, `natcheck-no-set-corrupted-php-defect`):** on `NO9386011117940` PHP's `find` returns `4` instead of `7`, and `set` returns `"NO7786011117944"`, which then fails PHP's own `verify`.
    - **Port behaviour:** follow TR201 §114. Document the difference.
31. **`iban.national_checksum.sk`** — **Slovakia (`SK`)**, ECBS TR201 V3.23 §130
    - Two Modulus 11 checks, each with remainder 0: the six-digit account number prefix with weights `10, 5, 8, 4, 2, 1`, and the ten-digit basic account number with weights `6, 3, 7, 9, 10, 5, 8, 4, 2, 1`. The BBAN is 4-digit bank code + 6-digit prefix + 10-digit basic account number. Verify only.
    - **Observed PHP gap (fixture `natcheck-sk-invalid-prefix-php-gap`):** PHP checks only the ten-digit basic account number and returns `true` when the prefix fails its check. `find` and `set` are unsupported in PHP too.
    - **Port behaviour:** check both parts as §130 requires. Document the difference.

TR201 V3.23 also documents national check digits for countries PHP does not implement (for example Bosnia and Herzegovina §27, Poland §118). They are outside the parity matrix; add them only as a separate feature with its own design record.

### 3.6 Mistranscription Suggestions

32. **`iban.mistranscription.suggestions`** — `iban_mistranscription_suggestions($iban)` / `IBAN::MistranscriptionSuggestions()`
    - **Contract:**
      1. Normalise input to machine format.
      2. If the length is below 5 or above 34, return no suggestions. PHP returns the single sentinel string `"(supplied iban length insane)"` (fixtures `mistranscription-too-short-php-sentinel`, `-too-long-`); the port returns an empty list and documents the difference.
      3. With an **independently authored** table of visual confusions between upper-case letters and digits (the look-alike pairs a reader or OCR engine mixes up, such as `0`/`O`/`D`/`Q`, `1`/`I`/`L`, `2`/`Z`, `5`/`S`, `8`/`B`, `6`/`G`; never copied from the PHP package):
         - **Single substitution:** for each position, replace its character with each candidate it could have been misread from. In the country positions accept letters only; in the check digit positions accept digits only; in the BBAN accept any candidate. Keep every candidate that passes full `verify`.
         - **Uniform substitution:** for each character that occurs more than once, replace all its occurrences with each candidate. Keep every candidate that passes full `verify`.
      4. Return the suggestions without duplicates, in a deterministic order (PHP's order: position by position, then the uniform substitutions).
    - Observed outputs: `VG96VPVG00000L2345678901` → `["VG96VPVG0000012345678901"]`; `BE68539O07547034` → `["BE68539007547034"]`; `BE68539OO7547O34` → `["BE68539007547034"]`; an input with no checksum-valid neighbour returns `[]`.
    - **Parity note:** because the table is authored independently, the candidate list for an ambiguous input may differ from PHP's while the common look-alike fixes agree. Where a fixture's list differs, mark the ability `diverged` with that reason and describe the independent table under "Differences from PHP".

### 3.7 Country Registry Queries (25 Abilities)

Country lookups accept a two-letter code in any case (`"be"` and `"BE"` are the same country) and return `None` for an unknown code. PHP returns registry strings for most fields (for example lengths as `"16"`, the SEPA and SWIFT flags as `"1"` or `"0"`); the port returns typed values (`u8`, `bool`).

33. **`iban.country.list`** (core) — `iban_countries()` / `IBAN::Countries()`: all supported country codes. PHP lists 125 (fixture `country-list-summary`); the port lists the registered SWIFT Release 103 prefixes (Section 2.4).
34. **`iban.country.name`** (core) — `iban_country_get_country_name($code)` / `IBANCountry::Name()`: the English country name (`"Belgium"`).
35. **`iban.country.domestic_example`** — `iban_country_get_domestic_example($code)` / `IBANCountry::DomesticExample()`: an example of the domestic notation (`"539-0075470-34"`). PHP's strings are editorial; the port returns `None` unless a primary source supplies one.
36. **`iban.country.bban_example`** — `iban_country_get_bban_example($code)` / `IBANCountry::BBANExample()`: the registry's example BBAN (`"539007547034"`).
37. **`iban.country.bban_format_swift`** — `iban_country_get_bban_format_swift($code)` / `IBANCountry::BBANFormatSWIFT()`: the BBAN structure in SWIFT notation (`"3!n7!n2!n"`).
38. **`iban.country.bban_format_regex`** — `iban_country_get_bban_format_regex($code)` / `IBANCountry::BBANFormatRegex()`: an anchored regular expression for the BBAN structure, derived from SWIFT notation. The oracle fixtures record whether synthetic strings match the PHP pattern.
39. **`iban.country.bban_length`** (core) — `iban_country_get_bban_length($code)` / `IBANCountry::BBANLength()`: the BBAN length (`iban_length - 4`; 12 for `BE`). PHP reports 26 for `MA` (fixture `country-bban-length-ma-php-defect`).
40. **`iban.country.iban_example`** — `iban_country_get_iban_example($code)` / `IBANCountry::IBANExample()`: the registry's example IBAN (`"BE68539007547034"`).
41. **`iban.country.iban_format_swift`** — `iban_country_get_iban_format_swift($code)` / `IBANCountry::IBANFormatSWIFT()`: the IBAN structure in SWIFT notation (`"BE2!n3!n7!n2!n"`).
42. **`iban.country.iban_format_regex`** — `iban_country_get_iban_format_regex($code)` / `IBANCountry::IBANFormatRegex()`: an anchored regular expression for the whole IBAN.
43. **`iban.country.iban_length`** (core) — `iban_country_get_iban_length($code)` / `IBANCountry::IBANLength()`: the IBAN length (15 to 34; 16 for `BE`).
44. **`iban.country.bank_id_offsets`** — `iban_country_get_bankid_start_offset` / `_stop_offset` / `IBANCountry::BankIDStartOffset()` / `BankIDStopOffset()`: the bank identifier's zero-based inclusive BBAN range (`BE`: 0 to 2; `IT`: 1 to 5), or `None`.
45. **`iban.country.branch_id_offsets`** — `iban_country_get_branchid_start_offset` / `_stop_offset` / `IBANCountry::BranchIDStartOffset()` / `BranchIDStopOffset()`: the branch identifier's zero-based inclusive BBAN range (`GB`: 4 to 9), or `None` (`BE`, and `NL`: PHP reports start 4 and stop 3 for `NL`, fixture `country-branch-id-offsets-nl-php-defect`).
46. **`iban.country.national_checksum_offsets`** — `iban_country_get_nationalchecksum_start_offset` / `_stop_offset` / `IBANCountry::NationalChecksumStartOffset()` / `NationalChecksumStopOffset()`: the national check digits' zero-based inclusive BBAN range (`BE`: 10 to 11; `IT`: 0 to 0), or `None` (`DE`).
47. **`iban.country.registry_edition`** — `iban_country_get_registry_edition($code)` / `IBANCountry::RegistryEdition()`: the registry edition in which the country's format was last changed (PHP: a date such as `"2011-06-20"`; the port: the SWIFT Release 103 edition or date, from the registry file).
48. **`iban.country.swift_official`** — `iban_country_get_country_swift_official($code)` / `IBANCountry::SWIFTOfficial()`: whether SWIFT registers the format. In the port it is `true` for every supported country; `false` only for an unknown code.
49. **`iban.country.is_sepa`** (core) — `iban_country_is_sepa($code)` / `IBANCountry::IsSEPA()`: SEPA membership per EPC409-09 v8.0 (`BE` and `VA`: yes; `BR`: no).
50. **`iban.country.iana`** — `iban_country_get_iana($code)` / `IBANCountry::IANA()`: the lower-case IANA country-code top-level domain (`"uk"` for `GB`, `"be"` for `BE`), or `None` where none exists (`XK`).
51. **`iban.country.iso3166`** — `iban_country_get_iso3166($code)` / `IBANCountry::ISO3166()`: the ISO 3166-1 alpha-2 code (`"GB"`), or `None` for a prefix that is not an ISO 3166-1 code (`XK`).
52. **`iban.country.parent_registrar`** — `iban_country_get_parent_registrar($code)` / `IBANCountry::ParentRegistrar()`: the country code whose registry entry covers the territory. The port returns it when the registry states one (`DK` for `FO` and `GL`, ECBS TR201 V3.23 Table 4 note 3) and `None` otherwise. PHP also returns `"FI"` for `AX` and `"FR"` for the French territories; those prefixes are not supported by the port (Section 2.4). Fixtures: `country-parent-registrar-ax`, `country-parent-registrar-fo`, `country-parent-registrar-be-none`.
53. **`iban.country.currency_iso4217`** — `iban_country_get_currency_iso4217($code)` / `IBANCountry::CurrencyISO4217()`: the ISO 4217 alpha-3 currency code (`"EUR"` for `BE`, `"GBP"` for `GB`), or `None`.
54. **`iban.country.central_bank_url`** — `iban_country_get_central_bank_url($code)` / `IBANCountry::CentralBankURL()`: the central bank's website as an `https://` URL, or `None`. PHP returns `"http://www.nbb.be/"`; switching to `https://` is a deliberate difference to document.
55. **`iban.country.central_bank_name`** — `iban_country_get_central_bank_name($code)` / `IBANCountry::CentralBankName()`: the central bank's name, or `None`.
56. **`iban.country.membership`** — `iban_country_get_membership($code)` / `IBANCountry::Membership()`: a typed enum with the values PHP spells `eu_member`, `efta_member`, `other_member`, `non_member` (`BE`: EU, `CH`: EFTA, `GB`: other, `BR`: none).
57. **`iban.country.is_eu_member`** — `iban_country_get_is_eu_member($code)` / `IBANCountry::IsEuMember()`: `true` iff membership is EU.

### 3.8 Object-Oriented Wrappers

58. **`iban.oo.iban_wrapper`** — `PHP_IBAN\IBAN`: an object holding one IBAN string with one method per procedural ability.
    - **Observed PHP quirk (fixture `oo-iban-override-args-php-quirk`):** `Verify($other)` and `VerifyMachineFormatOnly($other)` validate `$other`, while `Country($other)`, `Checksum($other)` and `NationalChecksum($other)` ignore their argument and answer for the object's own IBAN.
    - **Port behaviour:** the `Iban` type's methods take no IBAN argument. Document the difference.
59. **`iban.oo.country_wrapper`** — `PHP_IBAN\IBANCountry`: an object holding one country code with one method per country query (the `Country` type in the port).

---

## 4. PHP Defects and Gaps, and the Port's Behaviour

| Area | Observed PHP v5.03b output (fixtures) | Port behaviour |
| --- | --- | --- |
| `BE` national check digits, remainder 0 | `verify` `false`, `find` `0`, `set` `"BE5400000000970"` | `"97"` (TR201 §23) |
| `BE` national check digits, remainder 1–9 | `find` `5`, `set` `"BE2400000000055"` | two digits, `"05"` (TR201 §23) |
| `NO` national check digits | on `NO9386011117940`: `find` `4`, `set` `"NO7786011117944"` | `7`; TR201 §114 |
| National MOD 97-10 key, remainder 0 or 1 | `"01"`, `"00"`; canonical key rejected | `"98"`, `"97"` |
| `RS` bank `908`, `SI` bank `01` | `""` (no verdict) | MOD 97-10 applied (TR201 §128, §134) |
| `SK` prefix | not checked | both Modulus 11 checks (TR201 §130) |
| `NL` `INGB` accounts | `""` (no verdict) for the whole bank | 11-test unless the account starts with three zeros (TR201 §110) |
| IBAN check digits `00`, `01`, `99` | full and checksum-only verification can return `true` | rejected (ISO 13616-1:2020 §6.3.3) |
| Strict mode, lower-case BBAN letters | `true` | rejected (ECBS SIG203 V3.2 §5.1) |
| Obfuscated format, five characters or fewer | duplicated characters | error; valid IBANs only |
| Mistranscriptions, length below 5 or above 34 | `["(supplied iban length insane)"]` | empty list |
| Checksum of empty input | `"98"` | error |
| Inputs longer than 1024 bytes | accepted | rejected with an error |
| Registry data | 125 prefixes, alias and unofficial prefixes, stale flags and errors | SWIFT Release 103, EPC409-09 v8.0, primary sources (Section 2.4) |
| GMP switch | two arithmetic paths | one path |
| OO wrapper arguments | some ignored | methods without IBAN arguments |

---

## 5. Rust Design and Laravel for Rust Contract (`laravel-rust 0.2`)

### 5.1 Crates

Follow `STANDARDS.md` sections 1, 7 and 8.

- **`laravel-rust-iban-core`** — the framework-free library (for example in `crates/core`).
  - `#![forbid(unsafe_code)]`, `#![deny(missing_docs)]`, `clippy::unwrap_used` and `clippy::expect_used` denied; edition 2024; MSRV 1.99; `license = "MIT"`.
  - No runtime dependencies: the SWIFT descriptors are checked byte by byte and the arithmetic fits in `u32`/`u64` remainders.
  - A typed, `#[non_exhaustive]` error enum exposes the parse errors in Section 3.1. Use fixed
    display messages that omit the input.

    | Variant | Message |
    | --- | --- |
    | `InputTooLong` | `IBAN input exceeds 1024 bytes` |
    | `NotMachineFormat` | `IBAN must use electronic format` |
    | `InvalidLength` | `IBAN input has an invalid length` |
    | `InvalidStructure` | `IBAN input has an invalid structure` |
    | `UnknownCountry` | `IBAN country is unsupported` |
    | `NonCanonicalCheckDigits` | `IBAN check digits must be between 02 and 98` |
    | `InvalidCheckDigits` | `IBAN check digits are invalid` |
  - Value types:
    - `Iban`: a validated IBAN (`FromStr`, `Display` in machine format, `AsRef<str>`, `Clone`, `Debug`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`), constructed leniently (`Iban::parse`) or strictly (`Iban::parse_strict`), with methods `machine_format`, `human_format`, `obfuscated_format`, `country_code`, `country`, `check_digits`, `bban`, `bank`, `branch`, `account`, `national_check_digits`, `parts`, `national_check` (the typed verdict) and `with_national_check_digits`.
    - `IbanParts`, `Country` (`&'static` registry record with accessors for the v0.1.0 fields in §2.3), `NationalCheck` (`Valid`, `Invalid`, `Unsupported`).
  - Free functions for callers migrating from PHP, operating on `&str`: `verify`, `verify_strict`, `to_machine_format`, `to_human_format`, `to_obfuscated_format`, `verify_checksum`, `find_checksum`, `set_checksum`, `checksum_string_replace`, `mod97_10`, `mod97_10_checksum`, `parts`, `verify_national_checksum`, `find_national_checksum`, `set_national_checksum`, `mistranscription_suggestions`, `countries`, `country`.
  - The generated registry table carries a provenance header: source, SWIFT release and date, PDF URL, generator script, and the sources of the supplemental metadata.
  - Every public item's rustdoc names the PHP equivalent (`PHP: verify_iban()`).
- **`laravel-rust-iban`** — the thin adapter (for example in `crates/laravel`).
  - Depends on `laravel-rust-iban-core` (same version, released in lockstep) and on `laravel-rust = { version = "0.2", default-features = false }`; re-exports the core.

### 5.2 Validation Rule

- **`IbanRule`** implementing `laravel::validation::ValidationRule` (an async `validate(&self, field: &Field<'_>) -> Result<(), RuleError>` and an `implicit` flag that defaults to `false`) and `From<IbanRule> for laravel::validation::Rule`, so it can be used in `#[laravel::input]` structs next to the framework's rules.
  - Builder: `new()` (lenient, any supported country); `strict()` (machine format only); `countries(["BE", "NL"])` (restrict the country codes, any case); `sepa_only()`; `eu_only()`; `national_check_digits()` (also require `NationalCheck::Valid`, so `Invalid` and `Unsupported` both reject); `message("…")` to replace the default message `"The :attribute must be a valid IBAN."`.
  - Not implicit: a missing, null or empty value passes unless `required` is also present. A non-string value is rejected with the rule's message.

### 5.3 Service Provider and Templates

- **`IbanServiceProvider`** implementing `laravel::foundation::ServiceProvider`. With the `minijinja` feature (`laravel-rust/minijinja`) it registers four filters: `iban_human`, `iban_machine`, `iban_obfuscated` and `iban_valid`; without it the provider only re-exports the rule. Invalid input renders as the empty string for the three formatting filters and `false` for `iban_valid`.
- **`examples/quickstart.rs`**: a runnable program mirrored in the README.

### 5.4 Belgian Billing Coverage

IBAN validation is used for Belgian billing. Unit tests and conformance tests MUST cover `BE` thoroughly:
- valid BE IBANs in electronic, grouped, dashed, lower-case and `IBAN`-tagged notation, and with non-breaking spaces;
- a wrong IBAN check digit, non-canonical check digits (`00`, `01`, `99`), a wrong length (15 or 17 characters), a letter in the numeric BBAN;
- the national check digits: a two-digit remainder, a single-digit remainder (`01`..`09`, two characters in `set`), remainder 0 (`97`), and an invalid value;
- parts (`bank`, `account`, national check digits), SEPA (`true`), EU (`true`), lengths (16 and 12).

---

## 6. Black-Box PHP Conformance Fixtures

`laravel-rust-iban` owns the shared PHP parity fixtures in `conformance/fixtures/`. `laravel-go-iban` copies them with `scripts/kit parity sync` and uses the same ability ids.

- **Layout:** `conformance/php/composer.json` and `composer.lock` pin `globalcitizen/php-iban` `v5.03b`; `conformance/php/generate.php` calls only its public procedural functions and its two public classes; `conformance/cases/*.json` holds the inputs in eight groups (`verify`, `format`, `checksum`, `parts`, `national_checksum`, `mistranscriptions`, `country`, `oo`); `conformance/fixtures/*.json` and `manifest.json` are generated in the pinned PHP image named in `parity.toml`.
- **Format (`format_version` 1):** `manifest.json` has a top-level `format_version` (which `kit parity sync` reads), `generated_by` (`format_version`, `generator`, `php`, `packages`), `files` (case count per group) and `total_cases`. Each group file has `generated_by`, `group` and `cases`; each case has `id`, `ability`, `op`, `input`, `expected` and an optional `notes`. Non-ASCII characters are written as `\uXXXX` escapes.
- `country.json` queries a representative sample of countries. Example queries record presence,
  BBAN length or electronic validity. Pattern queries record a boolean match on a synthetic input.
- The `verify-release-103-*` cases include a synthetic structural and MOD-97 positive, a short
  input, and a character-class violation for each of the 89 prefixes. Their BBANs were constructed
  from the Release 103 facts. The length negatives and the alphanumeric class mutations have a
  freshly computed international pair, so the structural failure can be checked independently.
  For Moldova, where every BBAN position is alphanumeric, the class case uses punctuation.
  The fixtures record PHP's results, including the Release 103 differences in Section 2.2.
- The national checksum cases use the registered IBAN lengths, with the deliberate short-input case
  `natcheck-find-wrong-length-be`. Cases outside Release 103 use the lengths recognized by PHP.
- `[fixtures] count` in `parity.toml` is the number of cases summed over the group files, equal to `total_cases`.

---

## 7. Session and Handover Log

| Role | Date | Scope and boundary |
| --- | --- | --- |
| Spec writer (Rust, fixture owner) | 2026-12-04 | Inspected `globalcitizen/php-iban` `v5.03b` (`9f4538ec90777770b12844ba2d12b99ff649263d`) to inventory its 59 public abilities; wrote this specification, `parity.toml`, the black-box generator in `conformance/` and the cases; generated the fixtures in the pinned PHP 8.4.27 image; deleted the local upstream checkout. Wrote no Rust implementation code. |
| Spec handover | 2026-12-04 | Clarified the validation and error contract, added synthetic boundary cases, and refreshed the shared PHP fixtures. |
| Implementer (Rust) | 2026-12-04 | Implemented the core and Laravel adapter from this spec, the independently transcribed country facts and the recorded PHP fixture outputs. Used no PHP package source, tests or data. Routed unresolved details back to the spec writer. |
| Spec handover | 2026-12-04 | Transcribed the Release 103 structural facts from SWIFT's PDF and added the 89-prefix, CIN and raw national-operation cases. |
| Maintainer confirmation | 2026-12-05 | Approved the 89-country SWIFT Release 103 scope, distribution of the cited structural facts under MIT with the raw registry excluded from Git, and the independently authored visual-confusion table. |

The Release 103 TXT digest awaits the maintainer's browser download. This follow-up does not block release.
