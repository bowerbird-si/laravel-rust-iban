use crate::{to_machine_format, verify_strict};

// Group shapes that are easily confused in printed or OCR-captured account numbers.
// The order within each group also determines the order of candidate output.
const LOOK_ALIKES: &[&[u8]] = &[b"0ODQ", b"1IL", b"2Z", b"5S", b"8B", b"6G"];

/// Finds checksum-valid IBANs reachable through the supported visual confusions.
/// The returned suggestions are electronic strings. PHP: `iban_mistranscription_suggestions()`.
///
/// ```
/// use laravel_rust_iban_core::mistranscription_suggestions;
/// assert_eq!(mistranscription_suggestions("BE68539O07547034"), ["BE68539007547034"]);
/// ```
pub fn mistranscription_suggestions(input: &str) -> Vec<String> {
    let Ok(machine) = to_machine_format(input) else {
        return Vec::new();
    };
    if !(5..=34).contains(&machine.len()) {
        return Vec::new();
    }
    let bytes = machine.as_bytes();
    let mut results = Vec::new();
    for (index, &byte) in bytes.iter().enumerate() {
        for replacement in alternatives(byte).filter(|&value| allowed(index, value)) {
            let mut candidate = bytes.to_vec();
            candidate[index] = replacement;
            collect(candidate, &mut results);
        }
    }

    for (index, &byte) in bytes.iter().enumerate() {
        if bytes[..index].contains(&byte) || !bytes[index + 1..].contains(&byte) {
            continue;
        }
        for replacement in alternatives(byte) {
            let candidate = bytes
                .iter()
                .map(|&ch| if ch == byte { replacement } else { ch })
                .collect();
            collect(candidate, &mut results);
        }
    }
    results
}

fn allowed(index: usize, byte: u8) -> bool {
    match index {
        0..=1 => byte.is_ascii_uppercase(),
        2..=3 => byte.is_ascii_digit(),
        _ => true,
    }
}

fn alternatives(byte: u8) -> impl Iterator<Item = u8> {
    LOOK_ALIKES
        .iter()
        .find(|group| group.contains(&byte))
        .into_iter()
        .flat_map(|group| group.iter().copied())
        .filter(move |&replacement| replacement != byte)
}

fn collect(candidate: Vec<u8>, results: &mut Vec<String>) {
    if let Ok(candidate) = String::from_utf8(candidate)
        && verify_strict(&candidate)
        && !results.contains(&candidate)
    {
        results.push(candidate);
    }
}
