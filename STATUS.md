# STATUS: nomes-personalizados (Fonte de Letra softrank, page D)

Target page: https://fontedeletra.com/letras-diferentes/nomes-personalizados/ · Client sheet: "Softrank For Itezaz" (Sheet1).
State: BUILT AND TESTED LOCALLY, NOTHING PUBLISHED (8 Dec 2026, PKT).

| Sheet row | Platform | Item | Link type | Site link placement | Anchor | Item URL | Status |
|---|---|---|---|---|---|---|---|
| 11 | Crates io | crate `nomes-personalizados` (lib + CLI) | Dofollow | Cargo homepage + README | Nomes personalizados (+ Nome personalizado in PHP section) | (after publish) https://crates.io/crates/nomes-personalizados | Not published |
| 14 | Docs rs | same crate, crate-level rustdoc | Dofollow | lib.rs doc link + homepage | Nomes personalizados | https://docs.rs/nomes-personalizados | Not published |
| 6 | Packagist | `fontedeletra/nomes-personalizados` (PHP 8.1+, php/src) | Nofollow | composer homepage + repo README | Nome personalizado (README PHP section) | (after submit) https://packagist.org/packages/fontedeletra/nomes-personalizados | Not submitted |
| (GitHub-D, not a sheet row) | GitHub | repo nbkdevs/nomes-personalizados | Nofollow | README (same as crates/Packagist) | Nomes personalizados · Nome personalizado | https://github.com/nbkdevs/nomes-personalizados | Not created |

Local checks: cargo test 6 + 1 doctest pass, no warnings, `cargo package` verified (9 files), `cargo doc` shows the anchor;
`composer validate --strict` valid, PHP test script 10/10. `.gitattributes` keeps the Packagist dist archive PHP-only.
