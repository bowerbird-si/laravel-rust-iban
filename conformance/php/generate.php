<?php

// Black-box conformance fixture generator for globalcitizen/php-iban.
// Calls only the package's public procedural functions and PHP_IBAN\IBAN / PHP_IBAN\IBANCountry classes.

declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

$casesDir = dirname(__DIR__) . '/cases';
$outDir = dirname(__DIR__) . '/fixtures';
@mkdir($outDir, 0o755, true);

$installed = json_decode((string) file_get_contents(__DIR__ . '/vendor/composer/installed.json'), true, flags: JSON_THROW_ON_ERROR);
$versions = [];
foreach ($installed['packages'] ?? $installed as $package) {
    $versions[$package['name']] = $package['version'];
}
ksort($versions);

$generatedBy = [
    'format_version' => 1,
    'generator' => 'conformance/php/generate.php',
    'php' => PHP_VERSION,
    'packages' => $versions,
];

$caseFiles = glob($casesDir . '/*.json') ?: [];
sort($caseFiles);

$manifestFiles = [];
$totalCases = 0;

foreach ($caseFiles as $file) {
    $group = basename($file, '.json');
    $spec = json_decode((string) file_get_contents($file), true, flags: JSON_THROW_ON_ERROR);
    $out = [];
    foreach ($spec['cases'] as $case) {
        $input = $case['input'];
        $expected = dispatch($case['op'], $input);
        if ($case['op'] === 'verify_iban_padded') {
            // Keep the composed string in the fixture, so a reader sees the exact input.
            $input = $expected['input'];
            $expected = $expected['result'];
        }
        $entry = [
            'id' => $case['id'],
            'ability' => $case['ability'],
            'op' => $case['op'],
            'input' => $input,
            'expected' => $expected,
        ];
        if (isset($case['notes'])) {
            $entry['notes'] = $case['notes'];
        }
        $out[] = $entry;
    }

    $fixture = [
        'generated_by' => $generatedBy,
        'group' => $group,
        'cases' => $out,
    ];
    $filename = "$group.json";
    file_put_contents(
        "$outDir/$filename",
        json_encode($fixture, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES) . "\n"
    );
    $manifestFiles[$filename] = count($out);
    $totalCases += count($out);
}

$manifest = [
    // `kit parity sync` reads the top-level `format_version` to warn a follower when the format changes.
    'format_version' => 1,
    'generated_by' => $generatedBy,
    'files' => $manifestFiles,
    'total_cases' => $totalCases,
];
file_put_contents(
    "$outDir/manifest.json",
    json_encode($manifest, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES) . "\n"
);

/**
 * @param array<string, mixed> $input
 */

function dispatch(string $op, array $input): mixed
{
    return match ($op) {
        // Core validation
        'verify_iban' => verify_iban(
            (string) $input['iban'],
            (bool) ($input['machine_format_only'] ?? false)
        ),
        // A padded input: composed here so the case file stays readable.
        'verify_iban_padded' => (function (string $iban, int $padBytes, string $padChar): array {
            $padded = $iban . str_repeat($padChar, max(0, $padBytes - strlen($iban)));
            return ['input' => ['iban' => $padded], 'result' => verify_iban($padded)];
        })((string) $input['iban'], (int) $input['pad_bytes'], (string) $input['pad_char']),

        // Formatting
        'iban_to_machine_format' => iban_to_machine_format((string) $input['iban']),
        'iban_to_human_format' => iban_to_human_format((string) $input['iban']),
        'iban_to_obfuscated_format' => iban_to_obfuscated_format((string) $input['iban']),

        // Checksums
        'iban_verify_checksum' => iban_verify_checksum((string) $input['iban']),
        'iban_find_checksum' => iban_find_checksum((string) $input['iban']),
        'iban_set_checksum' => iban_set_checksum((string) $input['iban']),
        'iban_checksum_string_replace' => iban_checksum_string_replace((string) $input['value']),
        'iban_mod97_10' => iban_mod97_10((string) $input['numeric']),
        'iban_mod97_10_checksum' => iban_mod97_10_checksum((string) $input['numeric']),
        'iban_mod97_10_no_gmp' => (function (string $numeric) use (&$__disable_iiban_gmp_extension): bool {
            $prev = $__disable_iiban_gmp_extension;
            $__disable_iiban_gmp_extension = true;
            try {
                return iban_mod97_10($numeric);
            } finally {
                $__disable_iiban_gmp_extension = $prev;
            }
        })((string) $input['numeric']),

        // Parts
        'iban_get_parts' => iban_get_parts((string) $input['iban']),
        'iban_get_country_part' => iban_get_country_part((string) $input['iban']),
        'iban_get_checksum_part' => iban_get_checksum_part((string) $input['iban']),
        'iban_get_bban_part' => iban_get_bban_part((string) $input['iban']),
        'iban_get_bank_part' => iban_get_bank_part((string) $input['iban']),
        'iban_get_branch_part' => iban_get_branch_part((string) $input['iban']),
        'iban_get_account_part' => iban_get_account_part((string) $input['iban']),
        'iban_get_nationalchecksum_part' => iban_get_nationalchecksum_part((string) $input['iban']),

        // National checksums
        'iban_verify_nationalchecksum' => iban_verify_nationalchecksum((string) $input['iban']),
        'iban_find_nationalchecksum' => iban_find_nationalchecksum((string) $input['iban']),
        'iban_set_nationalchecksum' => iban_set_nationalchecksum((string) $input['iban']),

        // Mistranscriptions
        'iban_mistranscription_suggestions' => array_values(iban_mistranscription_suggestions((string) $input['iban'])),

        // Country registry queries
        'iban_countries_summary' => (function (array $checkCodes): array {
            $all = iban_countries();
            $present = [];
            foreach ($checkCodes as $code) {
                $present[$code] = in_array($code, $all, true);
            }
            return [
                'count' => count($all),
                'present' => $present,
            ];
        })($input['check_codes']),
        'iban_country_get_country_name' => iban_country_get_country_name((string) $input['country']),
        'iban_country_get_domestic_example_present' => iban_country_get_domestic_example((string) $input['country']) !== '',
        'iban_country_get_bban_example_length' => strlen(iban_country_get_bban_example((string) $input['country'])),
        'iban_country_get_bban_format_swift' => iban_country_get_bban_format_swift((string) $input['country']),
        'iban_country_bban_format_matches' => preg_match(
            '/' . iban_country_get_bban_format_regex((string) $input['country']) . '/',
            (string) $input['value'],
        ) === 1,
        'iban_country_get_bban_length' => iban_country_get_bban_length((string) $input['country']),
        'iban_country_get_iban_example_valid' => verify_iban(iban_country_get_iban_example((string) $input['country']), true),
        'iban_country_get_iban_format_swift' => iban_country_get_iban_format_swift((string) $input['country']),
        'iban_country_iban_format_matches' => preg_match(
            '/' . iban_country_get_iban_format_regex((string) $input['country']) . '/',
            (string) $input['value'],
        ) === 1,
        'iban_country_get_iban_length' => iban_country_get_iban_length((string) $input['country']),
        'iban_country_get_bankid_offsets' => [
            'start' => iban_country_get_bankid_start_offset((string) $input['country']),
            'stop' => iban_country_get_bankid_stop_offset((string) $input['country']),
        ],
        'iban_country_get_branchid_offsets' => [
            'start' => iban_country_get_branchid_start_offset((string) $input['country']),
            'stop' => iban_country_get_branchid_stop_offset((string) $input['country']),
        ],
        'iban_country_get_nationalchecksum_offsets' => [
            'start' => iban_country_get_nationalchecksum_start_offset((string) $input['country']),
            'stop' => iban_country_get_nationalchecksum_stop_offset((string) $input['country']),
        ],
        'iban_country_get_registry_edition' => iban_country_get_registry_edition((string) $input['country']),
        'iban_country_get_country_swift_official' => iban_country_get_country_swift_official((string) $input['country']),
        'iban_country_is_sepa' => iban_country_is_sepa((string) $input['country']),
        'iban_country_get_iana' => iban_country_get_iana((string) $input['country']),
        'iban_country_get_iso3166' => iban_country_get_iso3166((string) $input['country']),
        'iban_country_get_parent_registrar' => iban_country_get_parent_registrar((string) $input['country']),
        'iban_country_get_currency_iso4217' => iban_country_get_currency_iso4217((string) $input['country']),
        'iban_country_get_central_bank_url' => iban_country_get_central_bank_url((string) $input['country']),
        'iban_country_get_central_bank_name' => iban_country_get_central_bank_name((string) $input['country']),
        'iban_country_get_membership' => iban_country_get_membership((string) $input['country']),
        'iban_country_get_is_eu_member' => iban_country_get_is_eu_member((string) $input['country']),

        // Object-oriented wrappers
        'oo_iban_snapshot' => (function (string $iban): array {
            $obj = new PHP_IBAN\IBAN($iban);
            return [
                'verify' => $obj->Verify(),
                'verify_machine_format_only' => $obj->VerifyMachineFormatOnly(),
                'machine_format' => $obj->MachineFormat(),
                'human_format' => $obj->HumanFormat(),
                'obfuscated_format' => $obj->ObfuscatedFormat(),
                'country' => $obj->Country(),
                'checksum' => $obj->Checksum(),
                'bban' => $obj->BBAN(),
                'bank' => $obj->Bank(),
                'branch' => $obj->Branch(),
                'account' => $obj->Account(),
                'national_checksum' => $obj->NationalChecksum(),
                'verify_checksum' => $obj->VerifyChecksum(),
                'find_checksum' => $obj->FindChecksum(),
                'parts' => $obj->Parts(),
                'verify_national_checksum' => $obj->VerifyNationalChecksum(),
                'find_national_checksum' => $obj->FindNationalChecksum(),
                'countries_count' => count($obj->Countries()),
            ];
        })((string) $input['iban']),
        'oo_iban_set_checksum' => (function (string $iban): string {
            $obj = new PHP_IBAN\IBAN($iban);
            $obj->SetChecksum();
            return $obj->iban;
        })((string) $input['iban']),
        'oo_iban_set_national_checksum' => (function (string $iban): string {
            $obj = new PHP_IBAN\IBAN($iban);
            $obj->SetNationalChecksum();
            return $obj->iban;
        })((string) $input['iban']),
        'oo_iban_override_args' => (function (string $initial, string $override): array {
            $obj = new PHP_IBAN\IBAN($initial);
            return [
                'verify_with_arg' => $obj->Verify($override),
                'verify_machine_with_arg' => $obj->VerifyMachineFormatOnly($override),
                'country_with_arg' => $obj->Country($override),
                'checksum_with_arg' => $obj->Checksum($override),
                'national_checksum_with_arg' => $obj->NationalChecksum($override),
            ];
        })((string) $input['initial'], (string) $input['override']),
        'oo_country_snapshot' => (function (string $code): array {
            $c = new PHP_IBAN\IBANCountry($code);
            return [
                'code' => $c->Code(),
                'name' => $c->Name(),
                'bban_length' => $c->BBANLength(),
                'iban_length' => $c->IBANLength(),
                'swift_official' => $c->SWIFTOfficial(),
                'is_sepa' => $c->IsSEPA(),
                'is_eu_member' => $c->IsEuMember(),
                'membership' => $c->Membership(),
                'iana' => $c->IANA(),
                'iso3166' => $c->ISO3166(),
                'parent_registrar' => $c->ParentRegistrar(),
                'currency_iso4217' => $c->CurrencyISO4217(),
                'bank_id_start' => $c->BankIDStartOffset(),
                'bank_id_stop' => $c->BankIDStopOffset(),
                'branch_id_start' => $c->BranchIDStartOffset(),
                'branch_id_stop' => $c->BranchIDStopOffset(),
                'national_checksum_start' => $c->NationalChecksumStartOffset(),
                'national_checksum_stop' => $c->NationalChecksumStopOffset(),
            ];
        })((string) $input['country']),

        default => throw new InvalidArgumentException("unknown op: $op"),
    };
}
