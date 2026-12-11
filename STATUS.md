# STATUS: nomes-personalizados (Fonte de Letra softrank, page D)

Target page: https://fontedeletra.com/letras-diferentes/nomes-personalizados/ · Client sheet: "Softrank For Itezaz" (Sheet1).
State: PUBLISHED 8 Dec 2026 (PKT): GitHub, crates.io and docs.rs live. Packagist to be submitted in the browser.

| Sheet row | Platform | Item | Link type | Site link placement | Anchor | Item URL | Status |
|---|---|---|---|---|---|---|---|
| 11 | Crates io | crate `nomes-personalizados` (lib + CLI) | Dofollow | Cargo homepage + README | Nomes personalizados (+ Nome personalizado in PHP section) | https://crates.io/crates/nomes-personalizados | Live (1.0.0) |
| 10 | Docs rs | same crate, crate-level rustdoc | Dofollow | lib.rs doc link + homepage | Nomes personalizados | https://docs.rs/nomes-personalizados/latest/nomes_personalizados/ | Live |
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
| 19 | jsDelivr (GitHub) | https://www.jsdelivr.com/package/gh/nbkdevs/nomes-personalizados | yes | nofollow |
| 26 | Socket Dev (crates.io) | https://socket.dev/cargo/package/nomes-personalizados | yes | nofollow ugc |
| 27 | Socket Dev (Packagist) | https://socket.dev/composer/package/fontedeletra/nomes-personalizados | yes | nofollow |
| 31 | deps.dev (crates.io) | https://deps.dev/cargo/nomes-personalizados | yes | nofollow |
| 35 | Ecosyste.ms Packages (Packagist) | https://packages.ecosyste.ms/registries/packagist.org/packages/fontedeletra%2Fnomes-personalizados | yes | README anchors none (dofollow); Homepage nofollow |

Checked, nothing for this page: lib.rs (server error "autoindex-wait timed out", still processing), Snyk cargo/composer (404), ecosyste crates (404), phppackages.org (301 to a gambling site, dead).
Removed (9 Dec 2026, PKT, approved by Nazzal): the auto-indexed rows that did not link to fontedeletra.com (piwheels, Snyk, pepy.tech, BestGems, Bundlephobia, npmgraph, Aikido Intel, Ecosyste.ms Repos) were deleted from the client sheet.
Client sheet totals: 38 platform rows = 36 Live, 2 Pending Review (Firefox row 4, Libraries.io row 14). Auto-indexed entries kept: 25 (rows 15-39, including lib.rs).

## Re-check (10 Dec 2026, 9:34 AM PKT)
- Row 41 lib.rs: Live. https://lib.rs/crates/nomes-personalizados now shows the crate. Site links -> /letras-diferentes/nomes-personalizados/: "Home (fontedeletra.com)" rel="nofollow ugc"; README "Nomes personalizados" / "Nome personalizado" rel="noopener ugc nofollow". Link Type set to Nofollow. Appended to client sheet.
Client sheet totals: 38 platform rows = 36 Live, 2 Pending Review (Firefox row 4, Libraries.io row 14).

## Re-check (10 Dec 2026, 4:23 PM PKT)
- docs.rs, crates.io (headless), Packagist, jsDelivr gh, Socket (crates/composer), deps.dev cargo, Ecosyste.ms Packagist, lib.rs: all load and still link to /letras-diferentes/nomes-personalizados/.
- No new auto-indexed mirror that links to the site was found (checked Gemdocs, gem.wtf, packagist.jp, Skypack, cdnjs, esm.sh, moiva.io which now redirects to a gambling site).
Client sheet totals: 38 platform rows = 36 Live, 2 Pending Review (Firefox row 4, Libraries.io row 14).

## Change (10 Dec 2026, 4:51 PM PKT, approved by Nazzal)
- npm.io row deleted from the client sheet (404 as of 10 Dec); rows below moved up one, so lib.rs is now row 40.

## Libraries.io row removed + link diversity audit (11 Dec 2026, 11:23 AM PKT)
- Libraries.io (was row 14, Pending Review) deleted from the client sheet at Nazzal's request. Rows below moved up one: PyPI Stats is now row 14, auto-indexed rows are 15-39.
- Client sheet now: 37 platform rows, all Live, 0 Pending Review.

Audit of the live site links (target page and anchor), read from each live page (npm from the registry README, since npmjs.com shows a bot check). Pages: A /letras-diferentes/, B /espaco-invisivel/, C /fontes-de-letras/fontes-para-instagram/, D /letras-diferentes/nomes-personalizados/.

| Row | Platform | Sheet link type | Page | Anchors on the live page (rel) |
|---|---|---|---|---|
| 6 | Packagist | Nofollow | D | "Homepage", author "Fonte de Letra" (nofollow); README not shown |
| 10 | docs.rs | Dofollow | D | "Nomes personalizados" (dofollow) |
| 11 | crates.io | Dofollow | D | bare URL homepage (dofollow); "Nomes personalizados", "Nome personalizado" (nofollow) |
| 19 | jsDelivr (GitHub) | Nofollow | D | "Nomes personalizados", "Nome personalizado" (nofollow) |
| 26 | Socket (crates.io) | Nofollow | D | "Nomes personalizados", "Nome personalizado" (nofollow) |
| 27 | Socket (Packagist) | Nofollow | D | "Homepage", "Nomes personalizados", "Nome personalizado" (nofollow) |
| 31 | deps.dev (crates.io) | Nofollow | D | bare URL (nofollow) |
| 35 | Ecosyste.ms (Packagist) | Dofollow | D | "Nomes personalizados", "Nome personalizado" (dofollow); "Homepage" (nofollow) |
| 39 | lib.rs | Nofollow | D | "Home (fontedeletra.com)", "Nomes personalizados", "Nome personalizado" (nofollow) |

Distribution by page (rows): A 11, B 13, C 4, D 9 (37 rows). Dofollow rows: A 4, B 5, C 1, D 3.
Site links by anchor type (69 links): exact main anchor 20 (5 dofollow / 15 nofollow); partial/variation 21 (6 df / 15 nf); brand 2 (1 df / 1 nf); bare URL 10 (3 df / 7 nf); generic label such as "Homepage" 16 (4 df / 12 nf). Plus 1 dofollow "privacy policy" link to /sobre-nos/politica-de-privacidade/ on Edge.
Most repeated anchors: "Homepage" 10, "Letras Diferentes" 8, "Fontes de letras" 8, bare URL 8 (+1 repo homepage), "Espaco Invisivel" 7, "Nomes personalizados" 7, "Nome personalizado" 6, "Espaço Invisível" 4.

Findings:
1. Page mapping is correct: every row links to its own asset's page. No link goes to the fontedeletra.com homepage. Only exception: Edge's "privacy policy" link goes to /sobre-nos/politica-de-privacidade/.
2. C (/fontes-de-letras/fontes-para-instagram/) has only 4 rows, and its only dofollow row (Edge, row 3) shows the publisher name "NBK Apps", not "Fontes para Instagram". "Fontes para Instagram" appears only once, on Docker Hub, which is now nofollow.
3. 8 of the 13 dofollow rows carry no dofollow link with the main anchor: Edge (3, "NBK Apps"), crates.io (11, bare URL dofollow; the keyword anchors are nofollow), PyPI Stats (14, "Home page"), UNPKG (20, bare URL), Ecosyste.ms RubyGems (34, "Espaco Invisivel"), Safety DB (36, "Package homepage"), RubyDoc.info (37, "Espaco Invisivel"), Ruby Toolbox (38, "Homepage").
4. Anchors repeat because the mirrors render the same README: "Letras Diferentes" + "Fontes de letras" on 8 rows, "Nomes personalizados" on 7, "Nome personalizado" on 6, "Espaco Invisivel" on 7. Client variations never used: "Letras bonitas", "Letras personalizadas", "Fontes Diferentes", "Letra diferente". The plan gave GitHub-A "Letras bonitas" + "Letras personalizadas", but it uses the npm README anchors.
5. Packagist (row 6) does not show the README, so "Nome personalizado" is not on the page; only "Homepage" and the author "Fonte de Letra" link to D.
6. Sheet Link Type differs from the live rel on crates.io (11: keyword anchors nofollow) and GitHub (13: repo homepage field is a bare URL). Left unchanged.

Proposed fixes (need Nazzal's approval; none done):
- GitHub nbkdevs/letras-diferentes README: change anchors to "Letras bonitas" and "Letras personalizadas" (nofollow, as planned). Affects only GitHub; npm keeps the published README.
- Docker Hub overview: keep anchor "Fontes para Instagram" (fine as the only C keyword) or switch to bare URL; optional.
- Edge: the publisher name "NBK Apps" is the account name and can't be changed per listing. Optionally set the privacy URL to the GitHub PRIVACY.md so the extra link doesn't go to /sobre-nos/.
- Packagist: nothing to change without a new release; README not displayed.
- Rows whose anchors are fixed labels (Homepage, Home page, Package homepage, Website, bare URL) can't be changed.
