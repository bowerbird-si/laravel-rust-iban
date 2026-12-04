# IBAN structure by country

The 89 registered prefixes below come from the September 2026 edition of the SWIFT IBAN Registry.
Each row cites the page used to transcribe its country code, IBAN length, BBAN structure, and bank
and branch positions. [Machine-readable facts](countries.json) use the same positions and sources.

The ranges are one-based and inclusive within the BBAN. Subtract one from both ends for the port's
zero-based accessors. A dash means the registry supplies no value for that identifier.
**Account** is the slice returned by the ports' account helper. It starts after the branch when one
is registered, otherwise after the bank, and runs to the end of the BBAN. It can include national
check digits and other BBAN fields. SWIFT does not define a separate account range in these rows.

| Prefix | IBAN length | BBAN structure | Bank | Branch | Account | Sources |
| --- | ---: | --- | --- | --- | --- | --- |
| `AD` | 24 | `4!n4!n12!c` | `1–4` | `5–8` | `9–20` | [SWIFT 103 p. 8](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=8) |
| `AE` | 23 | `3!n16!n` | `1–3` | — | `4–19` | [SWIFT 103 p. 9](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=9) |
| `AL` | 28 | `8!n16!c` | `1–3` | `4–8` | `9–24` | [SWIFT 103 p. 10](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=10) |
| `AT` | 20 | `5!n11!n` | `1–5` | — | `6–16` | [SWIFT 103 p. 11](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=11) |
| `AZ` | 28 | `4!a20!c` | `1–4` | — | `5–24` | [SWIFT 103 p. 12](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=12) |
| `BA` | 20 | `3!n3!n8!n2!n` | `1–3` | `4–6` | `7–16` | [SWIFT 103 p. 13](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=13) |
| `BE` | 16 | `3!n7!n2!n` | `1–3` | — | `4–12` | [SWIFT 103 p. 14](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=14) |
| `BG` | 22 | `4!a4!n2!n8!c` | `1–4` | `5–8` | `9–18` | [SWIFT 103 p. 15](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=15) |
| `BH` | 22 | `4!a14!c` | `1–4` | — | `5–18` | [SWIFT 103 p. 16](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=16) |
| `BI` | 27 | `5!n5!n11!n2!n` | `1–5` | `6–10` | `11–23` | [SWIFT 103 p. 17](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=17) |
| `BR` | 29 | `8!c5!n10!n1!c1!c` | `1–8` | `9–13` | `14–25` | [SWIFT 103 p. 18](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=18) |
| `BY` | 28 | `4!c4!n16!c` | `1–4` | — | `5–24` | [SWIFT 103 p. 19](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=19) |
| `CH` | 21 | `5!n12!c` | `1–5` | — | `6–17` | [SWIFT 103 p. 20](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=20) |
| `CR` | 22 | `4!n14!n` | `1–4` | — | `5–18` | [SWIFT 103 p. 21](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=21) |
| `CY` | 28 | `3!n5!n16!c` | `1–3` | `4–8` | `9–24` | [SWIFT 103 p. 22](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=22) |
| `CZ` | 24 | `4!n16!n` | `1–4` | — | `5–20` | [SWIFT 103 p. 23](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=23) |
| `DE` | 22 | `8!n10!n` | `1–8` | — | `9–18` | [SWIFT 103 p. 24](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=24) |
| `DJ` | 27 | `5!n5!n11!n2!n` | `1–5` | `6–10` | `11–23` | [SWIFT 103 p. 25](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=25) |
| `DK` | 18 | `4!n9!n1!n` | `1–4` | — | `5–14` | [SWIFT 103 p. 26](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=26) |
| `DO` | 28 | `4!c20!n` | `1–4` | — | `5–24` | [SWIFT 103 p. 27](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=27) |
| `EE` | 20 | `2!n14!n` | `1–2` | — | `3–16` | [SWIFT 103 p. 28](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=28) |
| `EG` | 29 | `4!n4!n17!n` | `1–4` | `5–8` | `9–25` | [SWIFT 103 p. 29](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=29) |
| `ES` | 24 | `4!n4!n1!n1!n10!n` | `1–4` | `5–8` | `9–20` | [SWIFT 103 p. 30](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=30) |
| `FI` | 18 | `3!n11!n` | `1–3` | — | `4–14` | [SWIFT 103 p. 31](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=31) |
| `FK` | 18 | `2!a12!n` | `1–2` | — | `3–14` | [SWIFT 103 p. 32](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=32) |
| `FO` | 18 | `4!n9!n1!n` | `1–4` | — | `5–14` | [SWIFT 103 p. 33](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=33) |
| `FR` | 27 | `5!n5!n11!c2!n` | `1–5` | — | `6–23` | [SWIFT 103 p. 34](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=34) |
| `GB` | 22 | `4!a6!n8!n` | `1–4` | `5–10` | `11–18` | [SWIFT 103 p. 35](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=35) |
| `GE` | 22 | `2!a16!n` | `1–2` | — | `3–18` | [SWIFT 103 p. 36](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=36) |
| `GI` | 23 | `4!a15!c` | `1–4` | — | `5–19` | [SWIFT 103 p. 37](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=37) |
| `GL` | 18 | `4!n9!n1!n` | `1–4` | — | `5–14` | [SWIFT 103 p. 38](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=38) |
| `GR` | 27 | `3!n4!n16!c` | `1–3` | `4–7` | `8–23` | [SWIFT 103 p. 39](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=39) |
| `GT` | 28 | `4!c20!c` | `1–4` | — | `5–24` | [SWIFT 103 p. 40](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=40) |
| `HN` | 28 | `4!a20!n` | `1–4` | — | `5–24` | [SWIFT 103 p. 41](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=41) |
| `HR` | 21 | `7!n10!n` | `1–7` | — | `8–17` | [SWIFT 103 p. 42](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=42) |
| `HU` | 28 | `3!n4!n1!n15!n1!n` | `1–3` | `4–7` | `8–24` | [SWIFT 103 p. 43](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=43) |
| `IE` | 22 | `4!a6!n8!n` | `1–4` | `5–10` | `11–18` | [SWIFT 103 p. 44](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=44) |
| `IL` | 23 | `3!n3!n13!n` | `1–3` | `4–6` | `7–19` | [SWIFT 103 p. 45](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=45) |
| `IQ` | 23 | `4!a3!n12!n` | `1–4` | `5–7` | `8–19` | [SWIFT 103 p. 46](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=46) |
| `IS` | 26 | `4!n2!n6!n10!n` | `1–2` | `3–4` | `5–22` | [SWIFT 103 p. 47](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=47) |
| `IT` | 27 | `1!a5!n5!n12!c` | `2–6` | `7–11` | `12–23` | [SWIFT 103 p. 48](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=48) |
| `JO` | 30 | `4!a4!n18!c` | `1–4` | `5–8` | `9–26` | [SWIFT 103 p. 49](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=49) |
| `KW` | 30 | `4!a22!c` | `1–4` | — | `5–26` | [SWIFT 103 p. 50](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=50) |
| `KZ` | 20 | `3!n13!c` | `1–3` | — | `4–16` | [SWIFT 103 p. 51](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=51) |
| `LB` | 28 | `4!n20!c` | `1–4` | — | `5–24` | [SWIFT 103 p. 52](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=52) |
| `LC` | 32 | `4!a24!c` | `1–4` | — | `5–28` | [SWIFT 103 p. 53](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=53) |
| `LI` | 21 | `5!n12!c` | `1–5` | — | `6–17` | [SWIFT 103 p. 54](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=54) |
| `LT` | 20 | `5!n11!n` | `1–5` | — | `6–16` | [SWIFT 103 p. 55](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=55) |
| `LU` | 20 | `3!n13!c` | `1–3` | — | `4–16` | [SWIFT 103 p. 56](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=56) |
| `LV` | 21 | `4!a13!c` | `1–4` | — | `5–17` | [SWIFT 103 p. 57](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=57) |
| `LY` | 25 | `3!n3!n15!n` | `1–3` | `4–6` | `7–21` | [SWIFT 103 p. 58](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=58) |
| `MC` | 27 | `5!n5!n11!c2!n` | `1–5` | `6–10` | `11–23` | [SWIFT 103 p. 59](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=59) |
| `MD` | 24 | `2!c18!c` | `1–2` | — | `3–20` | [SWIFT 103 p. 60](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=60) |
| `ME` | 22 | `3!n13!n2!n` | `1–3` | — | `4–18` | [SWIFT 103 p. 61](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=61) |
| `MK` | 19 | `3!n10!c2!n` | `1–3` | — | `4–15` | [SWIFT 103 p. 62](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=62) |
| `MN` | 20 | `4!n12!n` | `1–4` | — | `5–16` | [SWIFT 103 p. 63](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=63) |
| `MR` | 27 | `5!n5!n11!n2!n` | `1–5` | `6–10` | `11–23` | [SWIFT 103 p. 64](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=64) |
| `MT` | 31 | `4!a5!n18!c` | `1–4` | `5–9` | `10–27` | [SWIFT 103 p. 65](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=65) |
| `MU` | 30 | `4!a2!n2!n12!n3!n3!a` | `1–6` | `7–8` | `9–26` | [SWIFT 103 p. 66](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=66) |
| `NI` | 28 | `4!a20!n` | `1–4` | — | `5–24` | [SWIFT 103 p. 67](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=67) |
| `NL` | 18 | `4!a10!n` | `1–4` | — | `5–14` | [SWIFT 103 p. 68](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=68) |
| `NO` | 15 | `4!n6!n1!n` | `1–4` | — | `5–11` | [SWIFT 103 p. 69](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=69) |
| `OM` | 23 | `3!n16!c` | `1–3` | — | `4–19` | [SWIFT 103 p. 70](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=70) |
| `PK` | 24 | `4!a16!c` | `1–4` | — | `5–20` | [SWIFT 103 p. 71](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=71) |
| `PL` | 28 | `8!n16!n` | `1–8` | — | `9–24` | [SWIFT 103 p. 72](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=72) |
| `PS` | 29 | `4!a21!c` | `1–4` | — | `5–25` | [SWIFT 103 p. 73](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=73) |
| `PT` | 25 | `4!n4!n11!n2!n` | `1–4` | — | `5–21` | [SWIFT 103 p. 74](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=74) |
| `QA` | 29 | `4!a21!c` | `1–4` | — | `5–25` | [SWIFT 103 p. 75](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=75) |
| `RO` | 24 | `4!a16!c` | `1–4` | — | `5–20` | [SWIFT 103 p. 76](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=76) |
| `RS` | 22 | `3!n13!n2!n` | `1–3` | — | `4–18` | [SWIFT 103 p. 77](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=77) |
| `RU` | 33 | `9!n5!n15!c` | `1–9` | `10–14` | `15–29` | [SWIFT 103 p. 78](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=78) |
| `SA` | 24 | `2!n18!c` | `1–2` | — | `3–20` | [SWIFT 103 p. 79](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=79) |
| `SC` | 31 | `4!a2!n2!n16!n3!a` | `1–6` | `7–8` | `9–27` | [SWIFT 103 p. 80](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=80) |
| `SD` | 18 | `2!n12!n` | `1–2` | — | `3–14` | [SWIFT 103 p. 81](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=81) |
| `SE` | 24 | `3!n16!n1!n` | `1–3` | — | `4–20` | [SWIFT 103 p. 82](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=82) |
| `SI` | 19 | `5!n8!n2!n` | `1–5` | — | `6–15` | [SWIFT 103 p. 83](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=83) |
| `SK` | 24 | `4!n6!n10!n` | `1–4` | — | `5–20` | [SWIFT 103 p. 84](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=84) |
| `SM` | 27 | `1!a5!n5!n12!c` | `2–6` | `7–11` | `12–23` | [SWIFT 103 p. 85](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=85) |
| `SO` | 23 | `4!n3!n12!n` | `1–4` | `5–7` | `8–19` | [SWIFT 103 p. 86](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=86) |
| `ST` | 25 | `4!n4!n11!n2!n` | `1–4` | `5–8` | `9–21` | [SWIFT 103 p. 87](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=87) |
| `SV` | 28 | `4!a20!n` | `1–4` | — | `5–24` | [SWIFT 103 p. 88](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=88) |
| `TL` | 23 | `3!n14!n2!n` | `1–3` | — | `4–19` | [SWIFT 103 p. 89](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=89) |
| `TN` | 24 | `2!n3!n13!n2!n` | `1–2` | `3–5` | `6–20` | [SWIFT 103 p. 90](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=90) |
| `TR` | 26 | `5!n1!n16!c` | `1–5` | — | `6–22` | [SWIFT 103 p. 91](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=91) |
| `UA` | 29 | `6!n19!c` | `1–6` | — | `7–25` | [SWIFT 103 p. 92](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=92) |
| `VA` | 22 | `3!n15!n` | `1–3` | — | `4–18` | [SWIFT 103 p. 93](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=93) |
| `VG` | 24 | `4!a16!n` | `1–4` | — | `5–20` | [SWIFT 103 p. 94](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=94) |
| `XK` | 20 | `4!n10!n2!n` | `1–2` | `3–4` | `5–16` | [SWIFT 103 p. 95](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=95) |
| `YE` | 30 | `4!a4!n18!c` | `1–4` | `5–8` | `9–26` | [SWIFT 103 p. 96](https://www.swift.com/sites/default/files/files/iban-registry_4.pdf#page=96) |
