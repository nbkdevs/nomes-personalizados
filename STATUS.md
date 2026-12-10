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
| 20 | jsDelivr (GitHub) | https://www.jsdelivr.com/package/gh/nbkdevs/nomes-personalizados | yes | nofollow |
| 27 | Socket Dev (crates.io) | https://socket.dev/cargo/package/nomes-personalizados | yes | nofollow ugc |
| 28 | Socket Dev (Packagist) | https://socket.dev/composer/package/fontedeletra/nomes-personalizados | yes | nofollow |
| 32 | deps.dev (crates.io) | https://deps.dev/cargo/nomes-personalizados | yes | nofollow |
| 36 | Ecosyste.ms Packages (Packagist) | https://packages.ecosyste.ms/registries/packagist.org/packages/fontedeletra%2Fnomes-personalizados | yes | README anchors none (dofollow); Homepage nofollow |

Checked, nothing for this page: lib.rs (server error "autoindex-wait timed out", still processing), Snyk cargo/composer (404), ecosyste crates (404), phppackages.org (301 to a gambling site, dead).
Removed (9 Dec 2026, PKT, approved by Nazzal): the auto-indexed rows that did not link to fontedeletra.com (piwheels, Snyk, pepy.tech, BestGems, Bundlephobia, npmgraph, Aikido Intel, Ecosyste.ms Repos) were deleted from the client sheet.
Client sheet totals: 38 platform rows = 36 Live, 2 Pending Review (Firefox row 4, Libraries.io row 14). Auto-indexed entries kept: 25 (rows 16-40, including lib.rs).

## Re-check (10 Dec 2026, 9:34 AM PKT)
- Row 41 lib.rs: Live. https://lib.rs/crates/nomes-personalizados now shows the crate. Site links -> /letras-diferentes/nomes-personalizados/: "Home (fontedeletra.com)" rel="nofollow ugc"; README "Nomes personalizados" / "Nome personalizado" rel="noopener ugc nofollow". Link Type set to Nofollow. Appended to client sheet.
Client sheet totals: 38 platform rows = 36 Live, 2 Pending Review (Firefox row 4, Libraries.io row 14).

## Re-check (10 Dec 2026, 4:23 PM PKT)
- docs.rs, crates.io (headless), Packagist, jsDelivr gh, Socket (crates/composer), deps.dev cargo, Ecosyste.ms Packagist, lib.rs: all load and still link to /letras-diferentes/nomes-personalizados/.
- No new auto-indexed mirror that links to the site was found (checked Gemdocs, gem.wtf, packagist.jp, Skypack, cdnjs, esm.sh, moiva.io which now redirects to a gambling site).
Client sheet totals: 38 platform rows = 36 Live, 2 Pending Review (Firefox row 4, Libraries.io row 14).

## Change (10 Dec 2026, 4:51 PM PKT, approved by Nazzal)
- npm.io row deleted from the client sheet (404 as of 10 Dec); rows below moved up one, so lib.rs is now row 40.
