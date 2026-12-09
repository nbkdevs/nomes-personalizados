# STATUS: nomes-personalizados (Fonte de Letra softrank, page D)

Target page: https://fontedeletra.com/letras-diferentes/nomes-personalizados/ · Client sheet: "Softrank For Itezaz" (Sheet1).
State: PUBLISHED 8 Dec 2026 (PKT): GitHub, crates.io and docs.rs live. Packagist to be submitted in the browser.

| Sheet row | Platform | Item | Link type | Site link placement | Anchor | Item URL | Status |
|---|---|---|---|---|---|---|---|
| 11 | Crates io | crate `nomes-personalizados` (lib + CLI) | Dofollow | Cargo homepage + README | Nomes personalizados (+ Nome personalizado in PHP section) | https://crates.io/crates/nomes-personalizados | Live (1.0.0) |
| 14 | Docs rs | same crate, crate-level rustdoc | Dofollow | lib.rs doc link + homepage | Nomes personalizados | https://docs.rs/nomes-personalizados/latest/nomes_personalizados/ | Live |
| 6 | Packagist | `fontedeletra/nomes-personalizados` (PHP 8.1+, php/src) | Nofollow | composer homepage + repo README | Nome personalizado (README PHP section) | (after submit) https://packagist.org/packages/fontedeletra/nomes-personalizados | Not submitted |
| (GitHub-D, not a sheet row) | GitHub | repo nbkdevs/nomes-personalizados | Nofollow | README (same as crates/Packagist) | Nomes personalizados · Nome personalizado | https://github.com/nbkdevs/nomes-personalizados | Live (tag v1.0.0) |

Local checks: cargo test 6 + 1 doctest pass, no warnings, `cargo package` verified (9 files), `cargo doc` shows the anchor;
`composer validate --strict` valid, PHP test script 10/10. `.gitattributes` keeps the Packagist dist archive PHP-only.

## Store/registry submissions (Dec 8, 2026)
- RubyGems: https://rubygems.org/gems/espaco-invisivel (Live)
- Packagist: https://packagist.org/packages/fontedeletra/nomes-personalizados (Live)
- Firefox Add-ons: https://addons.mozilla.org/en-US/firefox/addon/fontes-para-bio/ (Pending Review)
- Edge Add-ons: store ID 0RDCK9GPR27J (Pending Review)
- Chrome Web Store theme: https://chromewebstore.google.com/detail/haeihemkpabhadkelpcggfoaahanmkec (Pending Review)

## Auto-indexed pages added (9 Dec 2026, PKT)
| Sheet row | Platform | Item URL | Site link -> /letras-diferentes/nomes-personalizados/ | rel |
|---|---|---|---|---|
| 21 | jsDelivr (GitHub) | https://www.jsdelivr.com/package/gh/nbkdevs/nomes-personalizados | yes | nofollow |
| 28 | Socket Dev (crates.io) | https://socket.dev/cargo/package/nomes-personalizados | yes | nofollow ugc |
| 29 | Socket Dev (Packagist) | https://socket.dev/composer/package/fontedeletra/nomes-personalizados | yes | nofollow |
| 33 | deps.dev (crates.io) | https://deps.dev/cargo/nomes-personalizados | yes | nofollow |
| 37 | Ecosyste.ms Packages (Packagist) | https://packages.ecosyste.ms/registries/packagist.org/packages/fontedeletra%2Fnomes-personalizados | yes | README anchors none (dofollow); Homepage nofollow |
| 51 | Aikido Intel (Cargo) | https://intel.aikido.dev/packages/cargo/nomes-personalizados | no | - |
| 52 | Aikido Intel (Packagist) | https://intel.aikido.dev/packages/packagist/fontedeletra/nomes-personalizados | no | - |
| 55 | Ecosyste.ms Repos | https://repos.ecosyste.ms/hosts/GitHub/repositories/nbkdevs%2Fnomes-personalizados | no | - |

Checked, nothing for this page: lib.rs (server error "autoindex-wait timed out", still processing), Snyk cargo/composer (404), ecosyste crates (404), phppackages.org (301 to a gambling site, dead).
Client sheet totals: 53 platform rows = 51 Live, 2 Pending Review (Firefox row 4, Libraries.io row 14).
