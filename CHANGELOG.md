# Changelog

## [2.80.2](https://github.com/datavzrd/datavzrd/compare/v2.80.1...v2.80.2) (2026-12-08)


### Bug Fixes

* Download complete and properly quoted CSV files ([#1386](https://github.com/datavzrd/datavzrd/issues/1386)) ([1e4ed60](https://github.com/datavzrd/datavzrd/commit/1e4ed6068da49bfdde069ea45845fdd27abc5c35))
* Escape apostrophes in ellipsis and pill tooltips ([#1383](https://github.com/datavzrd/datavzrd/issues/1383)) ([ac4e6a6](https://github.com/datavzrd/datavzrd/commit/ac4e6a679172f5666045bd0d3d603d653a58292c))
* Escape column names in table headers ([#1385](https://github.com/datavzrd/datavzrd/issues/1385)) ([f90960b](https://github.com/datavzrd/datavzrd/commit/f90960bbf998db46e8b7ee2bc2891f0d5ba52d96))
* Fail the build when the web bundle cannot be built ([#1399](https://github.com/datavzrd/datavzrd/issues/1399)) ([40c66fd](https://github.com/datavzrd/datavzrd/commit/40c66fd2dc3c60e6cc67bb9f5e888827dd5b6542))
* Improve error messages for unreadable files and YAML errors ([#1391](https://github.com/datavzrd/datavzrd/issues/1391)) ([2bd0f3a](https://github.com/datavzrd/datavzrd/commit/2bd0f3aaa9ed22326eb3669e397a8af515f44743))
* Improve the rule-based column suggestions ([#1398](https://github.com/datavzrd/datavzrd/issues/1398)) ([b9f18cc](https://github.com/datavzrd/datavzrd/commit/b9f18ccd688e39ab5a671f3c3d8222995d0e51a6))
* Keep the active sort when filtering ([#1387](https://github.com/datavzrd/datavzrd/issues/1387)) ([0ae0e2d](https://github.com/datavzrd/datavzrd/commit/0ae0e2d83f9801a651c2947924b95560b3300c99))
* Omit empty custom-content from link-to-url in suggested configs ([#1397](https://github.com/datavzrd/datavzrd/issues/1397)) ([67a0a80](https://github.com/datavzrd/datavzrd/commit/67a0a80bfe8c9d663c5a5f21089a5d400433cb12))
* Restore hidden cells after SVG export ([#1389](https://github.com/datavzrd/datavzrd/issues/1389)) ([0ed9802](https://github.com/datavzrd/datavzrd/commit/0ed98021ecac144f88d91adebec05b5718119bf4))
* Scroll the highlighted row into view ([#1396](https://github.com/datavzrd/datavzrd/issues/1396)) ([7e9a579](https://github.com/datavzrd/datavzrd/commit/7e9a579f84aa1b78dbc52d3add2e035374fd3a77))
* Skip full-width rows when toggling line numbers ([#1388](https://github.com/datavzrd/datavzrd/issues/1388)) ([eecdf19](https://github.com/datavzrd/datavzrd/commit/eecdf19a3b68e5b5c1c9a1a5f2b19fa416aab764))
* Validate that linked views exist ([#1390](https://github.com/datavzrd/datavzrd/issues/1390)) ([0d2f2d4](https://github.com/datavzrd/datavzrd/commit/0d2f2d47746498f756cb4477060334694188ad19))

## [2.80.1](https://github.com/datavzrd/datavzrd/compare/v2.80.0...v2.80.1) (2026-11-25)


### Bug Fixes

* Only overwrite output directories that contain a report ([#1381](https://github.com/datavzrd/datavzrd/issues/1381)) ([153822b](https://github.com/datavzrd/datavzrd/commit/153822b87b29cd81732ec73372d4be1cc2886ca5))
* Report more config errors instead of panicking ([#1380](https://github.com/datavzrd/datavzrd/issues/1380)) ([c164c58](https://github.com/datavzrd/datavzrd/commit/c164c5826ebcbbe6854e9cc629549f5a709b41ec))

## [2.80.0](https://github.com/datavzrd/datavzrd/compare/v2.79.0...v2.80.0) (2026-11-17)


### Features

* Filter to all rows matching a highlighted value ([#1371](https://github.com/datavzrd/datavzrd/issues/1371)) ([0eb90d7](https://github.com/datavzrd/datavzrd/commit/0eb90d788ad3c533fbe35d746a8e336ea3c01538))


### Bug Fixes

* Keep rotated column headers below the navbar ([#1374](https://github.com/datavzrd/datavzrd/issues/1374)) ([f251d07](https://github.com/datavzrd/datavzrd/commit/f251d071831136ac3180905496f2f24e58b5ddb9))
* Replace wrong movies in the example dataset ([#1373](https://github.com/datavzrd/datavzrd/issues/1373)) ([e48e8a9](https://github.com/datavzrd/datavzrd/commit/e48e8a9fc5442a07b2094ca7259205197b9263ce))
* Scope table selectors to the report table ([#1375](https://github.com/datavzrd/datavzrd/issues/1375)) ([0abf7e2](https://github.com/datavzrd/datavzrd/commit/0abf7e2e2ca6d9eb97eb33b78f6f32b14e0cb5bd))

## [2.79.0](https://github.com/datavzrd/datavzrd/compare/v2.78.1...v2.79.0) (2026-11-17)


### Features

* Add url-encode option to link-to-url ([#1369](https://github.com/datavzrd/datavzrd/issues/1369)) ([d43b923](https://github.com/datavzrd/datavzrd/commit/d43b9238990f831baa579f7228cd079f2142c93d))
* Move views into a subdirectory of the report ([#1364](https://github.com/datavzrd/datavzrd/issues/1364)) ([9a7c65a](https://github.com/datavzrd/datavzrd/commit/9a7c65af12544373d49eb8c722d2a3342b72cef9))


### Bug Fixes

* Build the webview bundle without cargo ([#1358](https://github.com/datavzrd/datavzrd/issues/1358)) ([dc21cfd](https://github.com/datavzrd/datavzrd/commit/dc21cfd38e78ad0aebb49bd2323e08192d60f3ff))
* Reject unknown color schemes for ordinal heatmaps and pills ([#1366](https://github.com/datavzrd/datavzrd/issues/1366)) ([2d1a95a](https://github.com/datavzrd/datavzrd/commit/2d1a95afc98f6f76b1dcf39d869c0d3ce4b6c555))
* Remove duplicate movies from the example dataset ([#1368](https://github.com/datavzrd/datavzrd/issues/1368)) ([9b2c778](https://github.com/datavzrd/datavzrd/commit/9b2c778d31051c2eceb7c9b8d0134b11d557630f))

## [2.78.1](https://github.com/datavzrd/datavzrd/compare/v2.78.0...v2.78.1) (2026-11-12)


### Bug Fixes

* Draw share QR codes with whole pixels per module ([#1356](https://github.com/datavzrd/datavzrd/issues/1356)) ([e7e7d88](https://github.com/datavzrd/datavzrd/commit/e7e7d8837692a726d412a9442f30359d87145988))
* Make shared rows work in the web view again ([#1354](https://github.com/datavzrd/datavzrd/issues/1354)) ([061835d](https://github.com/datavzrd/datavzrd/commit/061835de5d56fc4de10eade770ee417a2c7bfb15))

## [2.78.0](https://github.com/datavzrd/datavzrd/compare/v2.77.0...v2.78.0) (2026-11-10)


### Features

* Plot more than two columns from the table header ([#1352](https://github.com/datavzrd/datavzrd/issues/1352)) ([f41eb3a](https://github.com/datavzrd/datavzrd/commit/f41eb3af656e0d8d580c5408660c0f63b9a14e3e))

## [2.77.0](https://github.com/datavzrd/datavzrd/compare/v2.76.0...v2.77.0) (2026-11-10)


### Features

* Make separators optional for the suggest subcommand ([#1349](https://github.com/datavzrd/datavzrd/issues/1349)) ([ce6e585](https://github.com/datavzrd/datavzrd/commit/ce6e585ae792b0ed9ea36f181292049c451ad5f9))

## [2.76.0](https://github.com/datavzrd/datavzrd/compare/v2.75.5...v2.76.0) (2026-10-21)


### Features

* Replace plot resize buttons with width and height sliders ([#1340](https://github.com/datavzrd/datavzrd/issues/1340)) ([ebe4897](https://github.com/datavzrd/datavzrd/commit/ebe4897b9abb4f8cbd621de734643b1d6d04020d))


### Bug Fixes

* Avoid page scrolling when the report content fits the window ([#1342](https://github.com/datavzrd/datavzrd/issues/1342)) ([0c0a1f0](https://github.com/datavzrd/datavzrd/commit/0c0a1f0952353032b400b6fa90bcc05813ffdc75))

## [2.75.5](https://github.com/datavzrd/datavzrd/compare/v2.75.4...v2.75.5) (2026-10-20)


### Bug Fixes

* Show non-numeric values in float columns as they are ([#1338](https://github.com/datavzrd/datavzrd/issues/1338)) ([69d62ed](https://github.com/datavzrd/datavzrd/commit/69d62ed5926b940fa30a91fe4d31966aa88b4f48))

## [2.75.4](https://github.com/datavzrd/datavzrd/compare/v2.75.3...v2.75.4) (2026-10-20)


### Bug Fixes

* Apply precision to float columns in the detail view ([#1337](https://github.com/datavzrd/datavzrd/issues/1337)) ([cb5dffd](https://github.com/datavzrd/datavzrd/commit/cb5dffd2369b21d42dd789952f96f1d643b6c13a))
* Keep view settings when applying a view spell ([#1335](https://github.com/datavzrd/datavzrd/issues/1335)) ([847e2ae](https://github.com/datavzrd/datavzrd/commit/847e2aed2f12d19f1babe65a7d36075d1b857240))

## [2.75.3](https://github.com/datavzrd/datavzrd/compare/v2.75.2...v2.75.3) (2026-10-19)


### Bug Fixes

* Allow ordinal heatmaps on numeric columns ([#1331](https://github.com/datavzrd/datavzrd/issues/1331)) ([035155a](https://github.com/datavzrd/datavzrd/commit/035155a9ae6f360a456ce4f94cac9e4dd72df8a7))
* Clamp heatmap colors by default again ([#1330](https://github.com/datavzrd/datavzrd/issues/1330)) ([24a5d56](https://github.com/datavzrd/datavzrd/commit/24a5d568e9bcd1fc294464263f82bb970b89ebd0))
* Make jQuery available in HTML views as documented ([#1329](https://github.com/datavzrd/datavzrd/issues/1329)) ([62f6c3c](https://github.com/datavzrd/datavzrd/commit/62f6c3c7ad98e28c731910dfe00719a42af21a23))
* Reject datasets with duplicate column names ([#1327](https://github.com/datavzrd/datavzrd/issues/1327)) ([5222824](https://github.com/datavzrd/datavzrd/commit/52228248eee9c6dda2b658c79411b9c9b37858f4))
* Report config errors instead of panicking ([#1325](https://github.com/datavzrd/datavzrd/issues/1325)) ([9ebba49](https://github.com/datavzrd/datavzrd/commit/9ebba4959f82f16243fd4f1e0e1ffff13208867e))
* Show descriptions of HTML and image views by default ([#1332](https://github.com/datavzrd/datavzrd/issues/1332)) ([5cf9786](https://github.com/datavzrd/datavzrd/commit/5cf978640b9dc8265ec73a97c0039aebe0bbf85f))
* Support dots and quotes in plotted columns and filter popovers ([#1328](https://github.com/datavzrd/datavzrd/issues/1328)) ([e347b97](https://github.com/datavzrd/datavzrd/commit/e347b97a647e9e103b8b6f7f874ac0f58a28a90e))

## [2.75.2](https://github.com/datavzrd/datavzrd/compare/v2.75.1...v2.75.2) (2026-10-18)


### Bug Fixes

* Allow numbers and booleans as spell parameters in the config schema ([#1307](https://github.com/datavzrd/datavzrd/issues/1307)) ([f6faa3d](https://github.com/datavzrd/datavzrd/commit/f6faa3d3720af2de7e78da0a184dba73350ff4ba))
* Cap automatic column plot size at the slider maximum ([#1309](https://github.com/datavzrd/datavzrd/issues/1309)) ([5492b9a](https://github.com/datavzrd/datavzrd/commit/5492b9ad5974f014af88654f603952f1a47fb398))
* Create missing parent directories of the output directory ([#1304](https://github.com/datavzrd/datavzrd/issues/1304)) ([56faeab](https://github.com/datavzrd/datavzrd/commit/56faeab5bf12fe1bf83a283f79cff194d7cdc7f1))
* Keep pills columns readable in narrow view ([#1311](https://github.com/datavzrd/datavzrd/issues/1311)) ([7a95984](https://github.com/datavzrd/datavzrd/commit/7a959841c255f8261f223389cb0ddab432eb1295))
* Keep the order of files and columns in suggested configs ([#1315](https://github.com/datavzrd/datavzrd/issues/1315)) ([676a0b0](https://github.com/datavzrd/datavzrd/commit/676a0b0b87613f0ab37130b3af2e42057bcca31b))
* Name the output directory in errors when it cannot be created or read ([#1317](https://github.com/datavzrd/datavzrd/issues/1317)) ([c1e651e](https://github.com/datavzrd/datavzrd/commit/c1e651e0747e4093e5259f46831ab936e5db0d78))
* Reject render-plot specs that are not valid JSON ([#1310](https://github.com/datavzrd/datavzrd/issues/1310)) ([f8cd9e3](https://github.com/datavzrd/datavzrd/commit/f8cd9e3b2f48fbf50f353bc58ad58d2c9a70fce9))
* Reject view names that cannot be used as directory names ([#1318](https://github.com/datavzrd/datavzrd/issues/1318)) ([e9513c9](https://github.com/datavzrd/datavzrd/commit/e9513c97e32de26a9a1797292be4cf1115553287))
* Remove duplicated rows label from view size badges ([#1308](https://github.com/datavzrd/datavzrd/issues/1308)) ([3911b3a](https://github.com/datavzrd/datavzrd/commit/3911b3a7503e745c2bc3d86e6c2ed0a1aacc02bc))
* Render table when add-columns functions could not be loaded ([#1313](https://github.com/datavzrd/datavzrd/issues/1313)) ([526c4f3](https://github.com/datavzrd/datavzrd/commit/526c4f3e0f526942bc10f0e5ae7018f7430bf03b))
* Report custom plots without a data function instead of panicking ([#1312](https://github.com/datavzrd/datavzrd/issues/1312)) ([df9ffc2](https://github.com/datavzrd/datavzrd/commit/df9ffc2164df708a39368ce19fad6139f318d9e1))
* Report dataset records that cannot be read instead of dropping them ([#1301](https://github.com/datavzrd/datavzrd/issues/1301)) ([6149489](https://github.com/datavzrd/datavzrd/commit/61494899ebddd0b0c5e4aea315d760ae0186c19b))
* Report syntax errors in custom functions ([#1306](https://github.com/datavzrd/datavzrd/issues/1306)) ([7b4ee0b](https://github.com/datavzrd/datavzrd/commit/7b4ee0b463051323a1b92600aa1be15d33ea1a21))
* Show errors of custom plots and plot views in the error dialog ([#1305](https://github.com/datavzrd/datavzrd/issues/1305)) ([35c4e1a](https://github.com/datavzrd/datavzrd/commit/35c4e1a055fa4b7e6cab34ba4298c18ec9758526))
* Update readervzrd to 0.5.1 ([#1319](https://github.com/datavzrd/datavzrd/issues/1319)) ([509eb17](https://github.com/datavzrd/datavzrd/commit/509eb17dd2336e583c36230cc2f9320dad1298c3))
* Use singular label for views with a single row ([#1316](https://github.com/datavzrd/datavzrd/issues/1316)) ([019b06b](https://github.com/datavzrd/datavzrd/commit/019b06b717f3ede82cc8b1ca8ef56ea1dcd4f0c4))
* Validate input files in suggest ([#1314](https://github.com/datavzrd/datavzrd/issues/1314)) ([0d7e2aa](https://github.com/datavzrd/datavzrd/commit/0d7e2aa083bbe178d5a628e21136aea4f86dd243))

## [2.75.1](https://github.com/datavzrd/datavzrd/compare/v2.75.0...v2.75.1) (2026-10-12)


### Bug Fixes

* Prevent linked pills in detail view from overlapping ([#1299](https://github.com/datavzrd/datavzrd/issues/1299)) ([dc42222](https://github.com/datavzrd/datavzrd/commit/dc42222294d9bab459e7b50ddcae72e4c85b34b2))

## [2.75.0](https://github.com/datavzrd/datavzrd/compare/v2.74.0...v2.75.0) (2026-10-09)


### Features

* Plot two columns against each other in in-memory tables ([#1294](https://github.com/datavzrd/datavzrd/issues/1294)) ([e67f70b](https://github.com/datavzrd/datavzrd/commit/e67f70b4b6b93d81e5ad17bad8a55f4f78b4d163))


### Bug Fixes

* Escape column and report names in generated JavaScript ([#1295](https://github.com/datavzrd/datavzrd/issues/1295)) ([4fb630b](https://github.com/datavzrd/datavzrd/commit/4fb630bce3b68221afda02c888d58bea4d67448a))

## [2.74.0](https://github.com/datavzrd/datavzrd/compare/v2.73.3...v2.74.0) (2026-09-28)


### Features

* Log rendering progress in verbose mode ([#1289](https://github.com/datavzrd/datavzrd/issues/1289)) ([b79d895](https://github.com/datavzrd/datavzrd/commit/b79d89568387d4cccac67499e46a1449cfce25cd))


### Bug Fixes

* Avoid horizontal scrollbar from full-width description card ([#1293](https://github.com/datavzrd/datavzrd/issues/1293)) ([71da494](https://github.com/datavzrd/datavzrd/commit/71da494f8cf408a3fcc275735fa112be29cd6f2f))

## [2.73.3](https://github.com/datavzrd/datavzrd/compare/v2.73.2...v2.73.3) (2026-09-22)


### Bug Fixes

* Update readervzrd to 0.4.3 ([#1287](https://github.com/datavzrd/datavzrd/issues/1287)) ([79ce421](https://github.com/datavzrd/datavzrd/commit/79ce421db373e391abf879feb51bdfb2165d92cc))

## [2.73.2](https://github.com/datavzrd/datavzrd/compare/v2.73.1...v2.73.2) (2026-09-18)


### Bug Fixes

* Keep the compact table styling out of detail mode cards ([#1280](https://github.com/datavzrd/datavzrd/issues/1280)) ([a5fd94b](https://github.com/datavzrd/datavzrd/commit/a5fd94b0444431df4b26c48f6919782046915475))
* Skip the landing page for reports with a single view ([#1281](https://github.com/datavzrd/datavzrd/issues/1281)) ([d6be442](https://github.com/datavzrd/datavzrd/commit/d6be442dbf68da06879fc9b28aa3f07e0c096824))

## [2.73.1](https://github.com/datavzrd/datavzrd/compare/v2.73.0...v2.73.1) (2026-09-15)


### Bug Fixes

* Persist narrow column view across paginated pages ([#1278](https://github.com/datavzrd/datavzrd/issues/1278)) ([ab1d976](https://github.com/datavzrd/datavzrd/commit/ab1d976ef691b588509aa6570666a073b89d8c69))

## [2.73.0](https://github.com/datavzrd/datavzrd/compare/v2.72.2...v2.73.0) (2026-09-09)


### Features

* Add schema subcommand ([#1269](https://github.com/datavzrd/datavzrd/issues/1269)) ([e5663a1](https://github.com/datavzrd/datavzrd/commit/e5663a12d5422f44a8e5473140faee51e671523f))
* Allow link-to-url on pills and heatmap columns ([#1271](https://github.com/datavzrd/datavzrd/issues/1271)) ([a471a98](https://github.com/datavzrd/datavzrd/commit/a471a982004d8aabd14564f18a73fc9efe4c125d))


### Bug Fixes

* Reject conflicting render-table configurations for all plot types ([#1273](https://github.com/datavzrd/datavzrd/issues/1273)) ([8a40b21](https://github.com/datavzrd/datavzrd/commit/8a40b215b69b34d6d80dc7d27405c18965b6c8f6))

## [2.72.2](https://github.com/datavzrd/datavzrd/compare/v2.72.1...v2.72.2) (2026-09-02)


### Bug Fixes

* Render heatmap legends when color-scheme is unset ([#1264](https://github.com/datavzrd/datavzrd/issues/1264)) ([95d04b4](https://github.com/datavzrd/datavzrd/commit/95d04b416c599f067606de0aa16f853e74cd978e))


### Performance Improvements

* Cache linked-table column indices across the report ([#1263](https://github.com/datavzrd/datavzrd/issues/1263)) ([b068793](https://github.com/datavzrd/datavzrd/commit/b068793cd4be78b18d2f9587f990e850235f13ae))
* Compute per-column overview data in a single pass ([#1266](https://github.com/datavzrd/datavzrd/issues/1266)) ([c4b58e8](https://github.com/datavzrd/datavzrd/commit/c4b58e89382253aa349e8abb387b27c51f16a652))

## [2.72.1](https://github.com/datavzrd/datavzrd/compare/v2.72.0...v2.72.1) (2026-08-31)


### Performance Improvements

* Compute numeric overview plots in a single pass ([#1252](https://github.com/datavzrd/datavzrd/issues/1252)) ([78d2ce6](https://github.com/datavzrd/datavzrd/commit/78d2ce634d289812c7a069756a1b18c296ca9c0c))
* Store only values in the search index ([#1262](https://github.com/datavzrd/datavzrd/issues/1262)) ([540d2b8](https://github.com/datavzrd/datavzrd/commit/540d2b8af014abf88e690716dd26690176dfbb9a))
* Use mimalloc as the global allocator ([#1259](https://github.com/datavzrd/datavzrd/issues/1259)) ([e3fd2fa](https://github.com/datavzrd/datavzrd/commit/e3fd2fadc1c37b145b7caabbd6f3330f21f8324d))

## [2.72.0](https://github.com/datavzrd/datavzrd/compare/v2.71.3...v2.72.0) (2026-08-26)


### Features

* Add LLM based config generation via suggest subcommand ([#1251](https://github.com/datavzrd/datavzrd/issues/1251)) ([c20dfaf](https://github.com/datavzrd/datavzrd/commit/c20dfafa0bd8b09fdf07b9ad2f5dc54c9108fea9))


### Bug Fixes

* Skip serializing unset tick, bar and bubble plot fields ([#1249](https://github.com/datavzrd/datavzrd/issues/1249)) ([89662be](https://github.com/datavzrd/datavzrd/commit/89662be8a833f3434665273e79fae6fa94449d19))

## [2.71.3](https://github.com/datavzrd/datavzrd/compare/v2.71.2...v2.71.3) (2026-08-19)


### Bug Fixes

* Reject link-to-url configurations without a url ([#1245](https://github.com/datavzrd/datavzrd/issues/1245)) ([5c156d2](https://github.com/datavzrd/datavzrd/commit/5c156d2671e31cb9457cbd49b45782de8fca8f01))
* Require a color scheme or range for pills ([#1246](https://github.com/datavzrd/datavzrd/issues/1246)) ([4e9e007](https://github.com/datavzrd/datavzrd/commit/4e9e007278668c24f69b5e2e7ca3671b339bcf17))

## [2.71.2](https://github.com/datavzrd/datavzrd/compare/v2.71.1...v2.71.2) (2026-08-18)


### Bug Fixes

* Fix custom-content for link-to-url ([#1239](https://github.com/datavzrd/datavzrd/issues/1239)) ([2905f83](https://github.com/datavzrd/datavzrd/commit/2905f8389e01695ba4c433a8ccf321221a4b6704))
* Skip serializing config values that are equal to their default ([#1244](https://github.com/datavzrd/datavzrd/issues/1244)) ([97adbf7](https://github.com/datavzrd/datavzrd/commit/97adbf75730b00f6065cfec014d25c30c18c7d85))
* Validate string fields with js functions ([#1238](https://github.com/datavzrd/datavzrd/issues/1238)) ([92897ca](https://github.com/datavzrd/datavzrd/commit/92897ca9af2b07008d23661eba013802bab16919))

## [2.71.1](https://github.com/datavzrd/datavzrd/compare/v2.71.0...v2.71.1) (2026-08-12)


### Bug Fixes

* Capture full table in SVG export to prevent clipping ([#1236](https://github.com/datavzrd/datavzrd/issues/1236)) ([ba1690b](https://github.com/datavzrd/datavzrd/commit/ba1690b983e922fab454202baf81f74d725d6301))

## [2.71.0](https://github.com/datavzrd/datavzrd/compare/v2.70.3...v2.71.0) (2026-08-03)


### Features

* Add --dryrun option ([#1232](https://github.com/datavzrd/datavzrd/issues/1232)) ([ef88ebb](https://github.com/datavzrd/datavzrd/commit/ef88ebbef1ac7c1676086fbfe648f5f3c25eba36))

## [2.70.3](https://github.com/datavzrd/datavzrd/compare/v2.70.2...v2.70.3) (2026-07-23)


### Bug Fixes

* Disable memoize_objects in rust-jsonm to prevent data corruption ([#1225](https://github.com/datavzrd/datavzrd/issues/1225)) ([c650ddf](https://github.com/datavzrd/datavzrd/commit/c650ddffe7b0e097f24e1e66e7a70b6c3c556837))

## [2.70.2](https://github.com/datavzrd/datavzrd/compare/v2.70.1...v2.70.2) (2026-07-20)


### Bug Fixes

* Add missing params for render_plot_page_with_multiple_datasets ([#1218](https://github.com/datavzrd/datavzrd/issues/1218)) ([616be5f](https://github.com/datavzrd/datavzrd/commit/616be5ffe463bcc114a7f13938c11c568bff292f))

## [2.70.1](https://github.com/datavzrd/datavzrd/compare/v2.70.0...v2.70.1) (2026-07-15)


### Bug Fixes

* Add error for quantitative scales for columns without numeric values ([#1215](https://github.com/datavzrd/datavzrd/issues/1215)) ([440a27d](https://github.com/datavzrd/datavzrd/commit/440a27d7dc9d2ff779d59a8638d230159d30523d))
* Give clear error when a spell cannot be fetched ([#1213](https://github.com/datavzrd/datavzrd/issues/1213)) ([f10da69](https://github.com/datavzrd/datavzrd/commit/f10da69aee93fa08221510ec3f11faf1929f0001))

## [2.70.0](https://github.com/datavzrd/datavzrd/compare/v2.69.2...v2.70.0) (2026-07-08)


### Features

* Allow gzipped csv and json inputs ([#1209](https://github.com/datavzrd/datavzrd/issues/1209)) ([28f6d75](https://github.com/datavzrd/datavzrd/commit/28f6d75324e7d0550eebe93c156ff07d778be25a))
* Skip table data compression in debug mode ([#1208](https://github.com/datavzrd/datavzrd/issues/1208)) ([e3c7b7b](https://github.com/datavzrd/datavzrd/commit/e3c7b7bdafa8dd759a6d760778ca91336d4191ef))

## [2.69.2](https://github.com/datavzrd/datavzrd/compare/v2.69.1...v2.69.2) (2026-07-07)


### Bug Fixes

* NaN values corrupting heatmap rendering ([#1206](https://github.com/datavzrd/datavzrd/issues/1206)) ([c29a17b](https://github.com/datavzrd/datavzrd/commit/c29a17b9753f3b684ca7fa6c11e2fdb7f6c89700))

## [2.69.1](https://github.com/datavzrd/datavzrd/compare/v2.69.0...v2.69.1) (2026-07-06)


### Bug Fixes

* Validate datasets contain their configured header rows ([#1204](https://github.com/datavzrd/datavzrd/issues/1204)) ([a07d079](https://github.com/datavzrd/datavzrd/commit/a07d0793567a573e5736282aa8fd4f357c88b39a))

## [2.69.0](https://github.com/datavzrd/datavzrd/compare/v2.68.1...v2.69.0) (2026-06-25)


### Features

* Add narrow column view option ([#1201](https://github.com/datavzrd/datavzrd/issues/1201)) ([8a923d0](https://github.com/datavzrd/datavzrd/commit/8a923d0122bd1a7def846bf4c6c084e2ec7a1ccf))
* Support legends for pills ([#1198](https://github.com/datavzrd/datavzrd/issues/1198)) ([88baf3b](https://github.com/datavzrd/datavzrd/commit/88baf3b44d4ccc37a56428c127b6fd56414d8b95))


### Bug Fixes

* Hide header sort and column drag controls in SVG screenshot ([#1199](https://github.com/datavzrd/datavzrd/issues/1199)) ([6569eae](https://github.com/datavzrd/datavzrd/commit/6569eae28f804bdfecaac1dd9f06f8524c294947))

## [2.68.1](https://github.com/datavzrd/datavzrd/compare/v2.68.0...v2.68.1) (2026-06-23)


### Bug Fixes

* Clarify linkout column errors and include dataset paths ([#1195](https://github.com/datavzrd/datavzrd/issues/1195)) ([bef37df](https://github.com/datavzrd/datavzrd/commit/bef37dfec571751a4cae6f981aa8d0db9c9b24bf))

## [2.68.0](https://github.com/datavzrd/datavzrd/compare/v2.67.0...v2.68.0) (2026-06-18)


### Features

* Extend pinned column behaviour ([#1190](https://github.com/datavzrd/datavzrd/issues/1190)) ([d853f4b](https://github.com/datavzrd/datavzrd/commit/d853f4b15359a823e9bfda2817116145a2554dab))


### Bug Fixes

* Skip additional header rows when counting dataset rows ([#1191](https://github.com/datavzrd/datavzrd/issues/1191)) ([2037788](https://github.com/datavzrd/datavzrd/commit/2037788e9ed7d6a92ea6d211a22bb787dcb46218))

## [2.67.0](https://github.com/datavzrd/datavzrd/compare/v2.66.0...v2.67.0) (2026-06-17)


### Features

* Allow sorting columns by additional header rows ([#1180](https://github.com/datavzrd/datavzrd/issues/1180)) ([8143b6e](https://github.com/datavzrd/datavzrd/commit/8143b6e3a5853da89daa10f0cd475afc9eb8d1f6))
* Auto focus search input field ([#1185](https://github.com/datavzrd/datavzrd/issues/1185)) ([baec82c](https://github.com/datavzrd/datavzrd/commit/baec82c454749ccae0257f8733b7b5f851796281))
* Verify header color schemes and add missing scheme options ([#1187](https://github.com/datavzrd/datavzrd/issues/1187)) ([7e15ee1](https://github.com/datavzrd/datavzrd/commit/7e15ee186e863e09edd14c7c9a0dfb30594a80c6))


### Bug Fixes

* Fix arbitrary additional header order ([#1183](https://github.com/datavzrd/datavzrd/issues/1183)) ([432f91b](https://github.com/datavzrd/datavzrd/commit/432f91b74eeb9c54ba5e0a1fd2bf65d5c7d2ef34))
* Pre-calculate ordinal header row domains ([#1184](https://github.com/datavzrd/datavzrd/issues/1184)) ([03f7f45](https://github.com/datavzrd/datavzrd/commit/03f7f459414b56961a2416c578d033d7304e3844))
* Properly render schemes like viridis in legend gradients ([#1186](https://github.com/datavzrd/datavzrd/issues/1186)) ([ef029d2](https://github.com/datavzrd/datavzrd/commit/ef029d2e52ff80e05a6b9ffd061080cb065e96c5))
* Sanitize heatmap legend gradient ids properly ([#1188](https://github.com/datavzrd/datavzrd/issues/1188)) ([c1f48e4](https://github.com/datavzrd/datavzrd/commit/c1f48e4bba751352483b03517e7112e811eeb250))
* Show header row sort controls when additional headers have no label ([#1189](https://github.com/datavzrd/datavzrd/issues/1189)) ([f3207a5](https://github.com/datavzrd/datavzrd/commit/f3207a5953c8da03baf643a84dde8009d5542e68))

## [2.66.0](https://github.com/datavzrd/datavzrd/compare/v2.65.0...v2.66.0) (2026-06-15)


### Features

* Allow reordering columns in paginated mode ([#1174](https://github.com/datavzrd/datavzrd/issues/1174)) ([d3da116](https://github.com/datavzrd/datavzrd/commit/d3da116ac5e1f263f383290867011c9e3d3ef3d7))


### Bug Fixes

* Fix quantitative heatmaps in additional header rows ([#1175](https://github.com/datavzrd/datavzrd/issues/1175)) ([858be25](https://github.com/datavzrd/datavzrd/commit/858be2512a7e576468e3311c4120f6968f695863))

## [2.65.0](https://github.com/datavzrd/datavzrd/compare/v2.64.0...v2.65.0) (2026-06-12)


### Features

* Allow column reordering via drag and drop ([#1171](https://github.com/datavzrd/datavzrd/issues/1171)) ([03e034b](https://github.com/datavzrd/datavzrd/commit/03e034bdc42f2eb23b093af7cdb3c1a39d561d0d))

## [2.64.0](https://github.com/datavzrd/datavzrd/compare/v2.63.6...v2.64.0) (2026-06-10)


### Features

* Dynamically adjust bin sizes for numerical histograms ([#1170](https://github.com/datavzrd/datavzrd/issues/1170)) ([8476aa6](https://github.com/datavzrd/datavzrd/commit/8476aa6f92cb3003c0ab2b02dd02df068c8976b6))


### Bug Fixes

* Remove overflow from histogram modal ([#1168](https://github.com/datavzrd/datavzrd/issues/1168)) ([0151288](https://github.com/datavzrd/datavzrd/commit/01512888bb07934756a5f3ee7607d9f90e6985f3))

## [2.63.6](https://github.com/datavzrd/datavzrd/compare/v2.63.5...v2.63.6) (2026-03-12)


### Bug Fixes

* Only preprocess columns when they exist ([#1147](https://github.com/datavzrd/datavzrd/issues/1147)) ([5a8155e](https://github.com/datavzrd/datavzrd/commit/5a8155e3b1755070ae866dc832f6e130e379c92d))

## [2.63.5](https://github.com/datavzrd/datavzrd/compare/v2.63.4...v2.63.5) (2026-02-26)


### Bug Fixes

* Require heatmap color scheme or range to be present to avoid unexpected behaviour ([#1141](https://github.com/datavzrd/datavzrd/issues/1141)) ([9b42369](https://github.com/datavzrd/datavzrd/commit/9b423694a6d41623558e484f997944a948dc6a3e))

## [2.63.4](https://github.com/datavzrd/datavzrd/compare/v2.63.3...v2.63.4) (2026-02-23)


### Bug Fixes

* Make description a proper collapse and refine header height and layout spacing ([#1139](https://github.com/datavzrd/datavzrd/issues/1139)) ([fa373c9](https://github.com/datavzrd/datavzrd/commit/fa373c94d1fb4d89706c4c6e0f544cbee9fc98e3))

## [2.63.3](https://github.com/datavzrd/datavzrd/compare/v2.63.2...v2.63.3) (2026-02-03)


### Bug Fixes

* Exclude self-links when rendering pages ([#1126](https://github.com/datavzrd/datavzrd/issues/1126)) ([52f1561](https://github.com/datavzrd/datavzrd/commit/52f15614fa11d87a2e75d95aa20ee3a3e4f31af1))

## [2.63.2](https://github.com/datavzrd/datavzrd/compare/v2.63.1...v2.63.2) (2026-02-02)


### Bug Fixes

* Allow GITHUB_TOKEN verification in publish subcommand ([#1125](https://github.com/datavzrd/datavzrd/issues/1125)) ([d2fa51e](https://github.com/datavzrd/datavzrd/commit/d2fa51e85581144c47bce4e49d10380a9e3c95d5))
* Reject custom plot JS functions with third table parameter for non single page views ([#1119](https://github.com/datavzrd/datavzrd/issues/1119)) ([b28c337](https://github.com/datavzrd/datavzrd/commit/b28c33772dd7f072ef20784dd1e7bc70a63b5cba))

## [2.63.1](https://github.com/datavzrd/datavzrd/compare/v2.63.0...v2.63.1) (2026-01-23)


### Bug Fixes

* Wrap detail pills in responsive wrapper ([1a0cd36](https://github.com/datavzrd/datavzrd/commit/1a0cd364ab83a0f367e16b74052134460c072e5e))

## [2.63.0](https://github.com/datavzrd/datavzrd/compare/v2.62.1...v2.63.0) (2026-01-19)


### Features

* Pass full table data to custom-plot functions ([#1115](https://github.com/datavzrd/datavzrd/issues/1115)) ([3abfbd4](https://github.com/datavzrd/datavzrd/commit/3abfbd404b1a182d835bd4cf11e8118d051124c3))

## [2.62.1](https://github.com/datavzrd/datavzrd/compare/v2.62.0...v2.62.1) (2026-01-12)


### Bug Fixes

* Disable legend for in cell custom plots when global legend is turned on ([#1112](https://github.com/datavzrd/datavzrd/issues/1112)) ([16e5546](https://github.com/datavzrd/datavzrd/commit/16e5546df8ea57a27d7f117cb031938335b0f0d6))

## [2.62.0](https://github.com/datavzrd/datavzrd/compare/v2.61.10...v2.62.0) (2026-01-12)


### Features

* Add -x short flag for overwrite_output ([#1110](https://github.com/datavzrd/datavzrd/issues/1110)) ([3bdebd8](https://github.com/datavzrd/datavzrd/commit/3bdebd877567aab77c9c42f5d7401d1174ea5bbc))
* Add legend support for custom plots ([#1109](https://github.com/datavzrd/datavzrd/issues/1109)) ([b8e7a47](https://github.com/datavzrd/datavzrd/commit/b8e7a4733b30a5d47b8c1336a9942ff17b194db2))

## [2.61.10](https://github.com/datavzrd/datavzrd/compare/v2.61.9...v2.61.10) (2025-11-20)


### Bug Fixes

* Provide proper error for missing heatmap scale when omitted ([#1092](https://github.com/datavzrd/datavzrd/issues/1092)) ([636bba3](https://github.com/datavzrd/datavzrd/commit/636bba3ff003f85c3f5d6761a25a2a75bbc6fdd4))

## [2.61.9](https://github.com/datavzrd/datavzrd/compare/v2.61.8...v2.61.9) (2025-11-18)


### Bug Fixes

* Fix detail-view links and refactor link generation ([#1090](https://github.com/datavzrd/datavzrd/issues/1090)) ([3b12ba5](https://github.com/datavzrd/datavzrd/commit/3b12ba581cf37877923275997115152f51cbf1d0))

## [2.61.8](https://github.com/datavzrd/datavzrd/compare/v2.61.7...v2.61.8) (2025-11-10)


### Bug Fixes

* Improve error message for missing columns ([#1087](https://github.com/datavzrd/datavzrd/issues/1087)) ([72d77b6](https://github.com/datavzrd/datavzrd/commit/72d77b6074631ea98161f9ab07291b6abf8cb600))
* Improve spec parsing error for custom plots ([#1086](https://github.com/datavzrd/datavzrd/issues/1086)) ([64e1ae4](https://github.com/datavzrd/datavzrd/commit/64e1ae4dfa1762dc4732b50d4c832d408c404540))

## [2.61.7](https://github.com/datavzrd/datavzrd/compare/v2.61.6...v2.61.7) (2025-10-31)


### Miscellaneous Chores

* release 2.61.7 ([f13c2a6](https://github.com/datavzrd/datavzrd/commit/f13c2a6427495df37d33da3e4daab12840734134))

## [2.61.6](https://github.com/datavzrd/datavzrd/compare/v2.61.5...v2.61.6) (2025-10-31)


### Miscellaneous Chores

* release 2.61.6 ([d143986](https://github.com/datavzrd/datavzrd/commit/d143986f629b24ffeafe3c7ca2e6d2b8a25888e3))

## [2.61.5](https://github.com/datavzrd/datavzrd/compare/v2.61.4...v2.61.5) (2025-10-28)


### Bug Fixes

* Validate plot datasets exist in ItemsSpec ([#1078](https://github.com/datavzrd/datavzrd/issues/1078)) ([bc40afe](https://github.com/datavzrd/datavzrd/commit/bc40afe5d63cdc842515bf860f0fac93f8ee59a7))

## [2.61.4](https://github.com/datavzrd/datavzrd/compare/v2.61.3...v2.61.4) (2025-10-27)


### Bug Fixes

* Add padding-top to plot container for spacing ([d6614a5](https://github.com/datavzrd/datavzrd/commit/d6614a5d9167379df8c0f93d84283962a234ee2c))

## [2.61.3](https://github.com/datavzrd/datavzrd/compare/v2.61.2...v2.61.3) (2025-10-24)


### Bug Fixes

* Add proper error handling and validation for incomplete LinkSpec ([#1069](https://github.com/datavzrd/datavzrd/issues/1069)) ([01edc1a](https://github.com/datavzrd/datavzrd/commit/01edc1a4e2e4465f7c47b6f8fdfc6e8572a5a871)), closes [#1068](https://github.com/datavzrd/datavzrd/issues/1068)

## [2.61.2](https://github.com/datavzrd/datavzrd/compare/v2.61.1...v2.61.2) (2025-10-23)


### Bug Fixes

* Improve error messages in DatasetSpecs::reader ([#1066](https://github.com/datavzrd/datavzrd/issues/1066)) ([9b9afb8](https://github.com/datavzrd/datavzrd/commit/9b9afb89cd98d2825239d99392e49424658e0804)), closes [#1063](https://github.com/datavzrd/datavzrd/issues/1063)

## [2.61.1](https://github.com/datavzrd/datavzrd/compare/v2.61.0...v2.61.1) (2025-10-23)


### Bug Fixes

* Add error handling for QR code based sharing and show proper data too big error ([#1064](https://github.com/datavzrd/datavzrd/issues/1064)) ([421d015](https://github.com/datavzrd/datavzrd/commit/421d0155a1e1cdf572d9adf353fc8caf02525bdd))

## [2.61.0](https://github.com/datavzrd/datavzrd/compare/v2.60.1...v2.61.0) (2025-10-06)


### Features

* Add multiple sort support ([#1054](https://github.com/datavzrd/datavzrd/issues/1054)) ([f2008be](https://github.com/datavzrd/datavzrd/commit/f2008beab19301825bcce43125c106ba979b830a))

## [2.60.1](https://github.com/datavzrd/datavzrd/compare/v2.60.0...v2.60.1) (2025-09-25)


### Bug Fixes

* Hide hidden views from view list in report ([#1048](https://github.com/datavzrd/datavzrd/issues/1048)) ([2ac3ad5](https://github.com/datavzrd/datavzrd/commit/2ac3ad5d4830fa1180e05d12682a8b06b7b0e4ba))

## [2.60.0](https://github.com/datavzrd/datavzrd/compare/v2.59.1...v2.60.0) (2025-09-23)


### Features

* Auto-detect CSV/TSV separator based on file extension ([#1045](https://github.com/datavzrd/datavzrd/issues/1045)) ([92d102a](https://github.com/datavzrd/datavzrd/commit/92d102adb79cf626bd963606cebca4f6adae43d6))

## [2.59.1](https://github.com/datavzrd/datavzrd/compare/v2.59.0...v2.59.1) (2025-09-02)


### Bug Fixes

* Fix bubble plot in detail view ([4cb774c](https://github.com/datavzrd/datavzrd/commit/4cb774c7fba3b3a9482a09e4e2bf48870e83433d))

## [2.59.0](https://github.com/datavzrd/datavzrd/compare/v2.58.12...v2.59.0) (2025-09-02)


### Features

* Add new bubble plot type ([#1022](https://github.com/datavzrd/datavzrd/issues/1022)) ([1bfee11](https://github.com/datavzrd/datavzrd/commit/1bfee1106151080549bd9da1295290367924f8ed))

## [2.58.12](https://github.com/datavzrd/datavzrd/compare/v2.58.11...v2.58.12) (2025-08-29)


### Bug Fixes

* Add white text to dark pill backgrounds for readability ([b320b69](https://github.com/datavzrd/datavzrd/commit/b320b69d53902ee9b3346a0a8eb11d3e0d203c02))

## [2.58.11](https://github.com/datavzrd/datavzrd/compare/v2.58.10...v2.58.11) (2025-08-26)


### Bug Fixes

* Auto replace underscores with spaces in card titles in detail mode ([f6f191d](https://github.com/datavzrd/datavzrd/commit/f6f191dcf7d8d9f7cc120d45134a6784adb8926d))

## [2.58.10](https://github.com/datavzrd/datavzrd/compare/v2.58.9...v2.58.10) (2025-08-26)


### Bug Fixes

* Add context to schema read errors in custom plot config ([6a9fbbe](https://github.com/datavzrd/datavzrd/commit/6a9fbbeb307b966585cce63fc327d969fc085f12))

## [2.58.9](https://github.com/datavzrd/datavzrd/compare/v2.58.8...v2.58.9) (2025-08-25)


### Bug Fixes

* Set text color to white on dark heatmap backgrounds ([#1008](https://github.com/datavzrd/datavzrd/issues/1008)) ([a319b71](https://github.com/datavzrd/datavzrd/commit/a319b71ca48856ded1e6fbf4e01a5345a975c628))

## [2.58.8](https://github.com/datavzrd/datavzrd/compare/v2.58.7...v2.58.8) (2025-08-21)


### Bug Fixes

* Add SequentialScheme enum for supported heatmap color schemes ([8e21078](https://github.com/datavzrd/datavzrd/commit/8e2107830058ad869f57c562285960982b727de5))

## [2.58.7](https://github.com/datavzrd/datavzrd/compare/v2.58.6...v2.58.7) (2025-08-01)


### Bug Fixes

* Add version to CLI using CARGO_PKG_VERSION ([1346747](https://github.com/datavzrd/datavzrd/commit/1346747fcdae1164e819dbb71da6c0768745dd3c))

## [2.58.6](https://github.com/datavzrd/datavzrd/compare/v2.58.5...v2.58.6) (2025-07-31)


### Bug Fixes

* Update readervzrd ([#998](https://github.com/datavzrd/datavzrd/issues/998)) ([5595146](https://github.com/datavzrd/datavzrd/commit/5595146b1c1fe4d8e4ab410b7e98ed54533ac394))

## [2.58.5](https://github.com/datavzrd/datavzrd/compare/v2.58.4...v2.58.5) (2025-07-26)


### Bug Fixes

* Menu items ordered differently ([#996](https://github.com/datavzrd/datavzrd/issues/996)) ([ecb0db9](https://github.com/datavzrd/datavzrd/commit/ecb0db9ae4eb5982301daddb1ced07f1a3e22176))

## [2.58.4](https://github.com/datavzrd/datavzrd/compare/v2.58.3...v2.58.4) (2025-07-23)


### Bug Fixes

* Add column name to float warning message ([#994](https://github.com/datavzrd/datavzrd/issues/994)) ([496062a](https://github.com/datavzrd/datavzrd/commit/496062ab79690e9f0d9df49843c1e539a6793da9))
* Fix float formatting issue in example dataset ([d4d9cb2](https://github.com/datavzrd/datavzrd/commit/d4d9cb260cd8adf8638deb18643c82f2a94578dd))

## [2.58.3](https://github.com/datavzrd/datavzrd/compare/v2.58.2...v2.58.3) (2025-07-14)


### Bug Fixes

* Limit number of warnings for possible floats per column ([#989](https://github.com/datavzrd/datavzrd/issues/989)) ([73c2a81](https://github.com/datavzrd/datavzrd/commit/73c2a81cde232b7a00ab9428f5698e4d8852f911)), closes [#985](https://github.com/datavzrd/datavzrd/issues/985)

## [2.58.2](https://github.com/datavzrd/datavzrd/compare/v2.58.1...v2.58.2) (2025-07-10)


### Bug Fixes

* Improve error for empty config files ([#988](https://github.com/datavzrd/datavzrd/issues/988)) ([dd0b81f](https://github.com/datavzrd/datavzrd/commit/dd0b81f57005acad202554d833ecbccc885a483e))
* Improve error message for views with missing dataset ([#986](https://github.com/datavzrd/datavzrd/issues/986)) ([5bada22](https://github.com/datavzrd/datavzrd/commit/5bada229d953ae16e057ed6d1f54367f1fba21f4))

## [2.58.1](https://github.com/datavzrd/datavzrd/compare/v2.58.0...v2.58.1) (2025-07-09)


### Bug Fixes

* Fix new-window keyword behaviour ([8d2f612](https://github.com/datavzrd/datavzrd/commit/8d2f612fdef0370fb59d7976e96d2518a5a3a17d))

## [2.58.0](https://github.com/datavzrd/datavzrd/compare/v2.57.2...v2.58.0) (2025-06-04)


### Features

* Support parquet datasets via readervzrd 0.2 ([f61733b](https://github.com/datavzrd/datavzrd/commit/f61733b771b5f43d45956fece52da3ad7405d2d3))


### Bug Fixes

* Use formatted axis labels for brush plots ([df88962](https://github.com/datavzrd/datavzrd/commit/df88962a24eca62bed945ee3201a4d2953b6c6ed))

## [2.57.2](https://github.com/datavzrd/datavzrd/compare/v2.57.1...v2.57.2) (2025-05-28)


### Bug Fixes

* Fix hide icon not working ([5ce8fd0](https://github.com/datavzrd/datavzrd/commit/5ce8fd01b8e8de908e4a72a31bc13327dfb68e79))
* Fix plot rendering ([24c99f0](https://github.com/datavzrd/datavzrd/commit/24c99f064f0a49a628403301171d28e836645edb))

## [2.57.1](https://github.com/datavzrd/datavzrd/compare/v2.57.0...v2.57.1) (2025-05-22)


### Bug Fixes

* Allow legend definition for header definitions ([#962](https://github.com/datavzrd/datavzrd/issues/962)) ([a1798a8](https://github.com/datavzrd/datavzrd/commit/a1798a8070368b71b909891b436ddd0e7619dbb5))

## [2.57.0](https://github.com/datavzrd/datavzrd/compare/v2.56.1...v2.57.0) (2025-05-12)


### Features

* Add support for heatmap legends in configuration and rendering ([#956](https://github.com/datavzrd/datavzrd/issues/956)) ([e340ef2](https://github.com/datavzrd/datavzrd/commit/e340ef2ece3a91d75c4f41c24a0b38c444c660c5))

## [2.56.1](https://github.com/datavzrd/datavzrd/compare/v2.56.0...v2.56.1) (2025-05-07)


### Bug Fixes

* Add retry logic to fetch_from_url with exponential backoff ([2f0e454](https://github.com/datavzrd/datavzrd/commit/2f0e454cd99069aedb1aef70aa0ecb1613476e1e))

## [2.56.0](https://github.com/datavzrd/datavzrd/compare/v2.55.0...v2.56.0) (2025-04-28)


### Features

* Add support for merged pill rendering ([#949](https://github.com/datavzrd/datavzrd/issues/949)) ([18f75b1](https://github.com/datavzrd/datavzrd/commit/18f75b16df21e32169acd41f99427a4c394a82f9))

## [2.55.0](https://github.com/datavzrd/datavzrd/compare/v2.54.0...v2.55.0) (2025-04-25)


### Features

* Add new display-mode for pinned columns ([#947](https://github.com/datavzrd/datavzrd/issues/947)) ([0fc8b75](https://github.com/datavzrd/datavzrd/commit/0fc8b75d9748228487e491282bdd8ec08a144cc8))

## [2.54.0](https://github.com/datavzrd/datavzrd/compare/v2.53.1...v2.54.0) (2025-04-23)


### Features

* Refactor library structure and expose public API for rendering reports ([#938](https://github.com/datavzrd/datavzrd/issues/938)) ([c9163b7](https://github.com/datavzrd/datavzrd/commit/c9163b71cf4cdcd6fc1ed07d08042d3d86d500bf))


### Bug Fixes

* Simplify render table preprocessing logic by removing unnecessary mutable borrow and preprocessing individual columns after applying regex, index, etc. ([#946](https://github.com/datavzrd/datavzrd/issues/946)) ([1f9e8c6](https://github.com/datavzrd/datavzrd/commit/1f9e8c688a2051a857b6f6a05bd426d69f3e0387))


### Performance Improvements

* Remove unnecessary selectpicker refresh after multiselect change ([88d216a](https://github.com/datavzrd/datavzrd/commit/88d216ad2f878587c304751dcef6f2d8ebf5a7f7))

## [2.53.1](https://github.com/datavzrd/datavzrd/compare/v2.53.0...v2.53.1) (2025-04-15)


### Bug Fixes

* Build column index map after config init ([e4ee4d8](https://github.com/datavzrd/datavzrd/commit/e4ee4d82db679cb8981afd1cc35e45a25ae8b69a))
* Fix unhidden columns after page change or sorting ([#941](https://github.com/datavzrd/datavzrd/issues/941)) ([69bc502](https://github.com/datavzrd/datavzrd/commit/69bc5024e67fd0289381aaf359d6cfaa602f319c))


### Performance Improvements

* Replace get_index function calls with columnIndexMap for improved performance and use Set for lookups ([01ea6c2](https://github.com/datavzrd/datavzrd/commit/01ea6c2ce347d23ef95d7b0b9b78ea8b005c8a40))

## [2.53.0](https://github.com/datavzrd/datavzrd/compare/v2.52.3...v2.53.0) (2025-04-14)


### Features

* Add column filter functionality with popover input ([#935](https://github.com/datavzrd/datavzrd/issues/935)) ([c198777](https://github.com/datavzrd/datavzrd/commit/c1987779f56f5af6f56679f5d946a96dda529a1d))

## [2.52.3](https://github.com/datavzrd/datavzrd/compare/v2.52.2...v2.52.3) (2025-04-08)


### Bug Fixes

* Update popover event handling and increase z-index for better visibility ([#933](https://github.com/datavzrd/datavzrd/issues/933)) ([3495e6b](https://github.com/datavzrd/datavzrd/commit/3495e6bdd3ee76afddd44d40b67164bc1ddb0ed7))

## [2.52.2](https://github.com/datavzrd/datavzrd/compare/v2.52.1...v2.52.2) (2025-04-02)


### Bug Fixes

* Replace dom-to-svg with html-to-image for SVG downloads ([#927](https://github.com/datavzrd/datavzrd/issues/927)) ([6f0850b](https://github.com/datavzrd/datavzrd/commit/6f0850bb0528dfaccf0ebd033942a22e75fd9d66))

## [2.52.1](https://github.com/datavzrd/datavzrd/compare/v2.52.0...v2.52.1) (2025-02-28)


### Bug Fixes

* Unify icon popovers and styles ([5c56fd5](https://github.com/datavzrd/datavzrd/commit/5c56fd5e53f84389a142c215562a1b12da94ade3))

## [2.52.0](https://github.com/datavzrd/datavzrd/compare/v2.51.0...v2.52.0) (2025-02-18)


### Features

* Automatically display underscores as whitespaces in headers and view names ([4d4b86a](https://github.com/datavzrd/datavzrd/commit/4d4b86ae15971f33f4674c28ebcd35213b9375bb))


### Bug Fixes

* Fix aux-domain-columns for pills plot ([b7900b7](https://github.com/datavzrd/datavzrd/commit/b7900b718ca053c3cbfab7d135cb4acdb0821573))

## [2.51.0](https://github.com/datavzrd/datavzrd/compare/v2.50.5...v2.51.0) (2025-02-17)


### Features

* Allow aux-domain-columns for pills plot ([f64a37c](https://github.com/datavzrd/datavzrd/commit/f64a37cbbc9d28d0bba71f8679b35e3e3acb2a7a))


### Bug Fixes

* Avoid vertical overlapping pills by adding margin ([4237a9b](https://github.com/datavzrd/datavzrd/commit/4237a9bbff0a7561c6d7f7df9d5a0056bc491ce4))

## [2.50.5](https://github.com/datavzrd/datavzrd/compare/v2.50.4...v2.50.5) (2025-02-10)


### Bug Fixes

* Add back to overview button to plot, image and html views ([1d0eb0a](https://github.com/datavzrd/datavzrd/commit/1d0eb0a72c1eab6716f3473d3160ea43f0a87849))
* Move back to overview button to view menu ([d425db1](https://github.com/datavzrd/datavzrd/commit/d425db19cbfff4ff628cd6f289bdec48f01e861b))

## [2.50.4](https://github.com/datavzrd/datavzrd/compare/v2.50.3...v2.50.4) (2025-02-07)


### Bug Fixes

* Improve suggestion for integer and float columns ([71808d5](https://github.com/datavzrd/datavzrd/commit/71808d587c336dd1c22f71f6f41d3fe2ca3c83cd))

## [2.50.3](https://github.com/datavzrd/datavzrd/compare/v2.50.2...v2.50.3) (2025-02-06)


### Bug Fixes

* Sort views on landing page lexicographical ([13b9318](https://github.com/datavzrd/datavzrd/commit/13b931841532ae677c13626392285eda0455f785))

## [2.50.2](https://github.com/datavzrd/datavzrd/compare/v2.50.1...v2.50.2) (2025-02-05)


### Bug Fixes

* Add back to overview button to menu ([576aa3c](https://github.com/datavzrd/datavzrd/commit/576aa3c239d2b4bad401a79d29cfcd6f2b3dc35b))

## [2.50.1](https://github.com/datavzrd/datavzrd/compare/v2.50.0...v2.50.1) (2025-02-04)


### Bug Fixes

* Fix landing page container overflow ([7e3d77b](https://github.com/datavzrd/datavzrd/commit/7e3d77b80b524597cc423e65b3a3f7620bb5ac4c))

## [2.50.0](https://github.com/datavzrd/datavzrd/compare/v2.49.0...v2.50.0) (2025-02-04)


### Features

* Add landing page with view overview when no default-view is set via config ([#886](https://github.com/datavzrd/datavzrd/issues/886)) ([10a0927](https://github.com/datavzrd/datavzrd/commit/10a0927080d5844735f07dc5a80ea55fbf5cc7cc))

## [2.49.0](https://github.com/datavzrd/datavzrd/compare/v2.48.0...v2.49.0) (2025-01-31)


### Features

* Add --entry option for datavzrd publish command ([#879](https://github.com/datavzrd/datavzrd/issues/879)) ([2de5359](https://github.com/datavzrd/datavzrd/commit/2de5359fd93276482132f09baa32f5a6a8ca0681))
* Support the `ellipsis` setting on pill plots. ([#881](https://github.com/datavzrd/datavzrd/issues/881)) ([57335c2](https://github.com/datavzrd/datavzrd/commit/57335c2e9330b8a7fbb2f97c9e5afea2b31ed4bb))

## [2.48.0](https://github.com/datavzrd/datavzrd/compare/v2.47.1...v2.48.0) (2025-01-29)


### Features

* Add new pills keyword ([#877](https://github.com/datavzrd/datavzrd/issues/877)) ([7c52a7f](https://github.com/datavzrd/datavzrd/commit/7c52a7fbfb57599d81778c89d5e71cbc8ca941fd))

## [2.47.1](https://github.com/datavzrd/datavzrd/compare/v2.47.0...v2.47.1) (2025-01-27)


### Bug Fixes

* Only warn if possible flaot value contains comma ([fdb79ac](https://github.com/datavzrd/datavzrd/commit/fdb79ac9bbbcbc10bb4efab6030008eb425b03ca))

## [2.47.0](https://github.com/datavzrd/datavzrd/compare/v2.46.2...v2.47.0) (2025-01-20)


### Features

* Add warning for potential floats using comma ([#872](https://github.com/datavzrd/datavzrd/issues/872)) ([e82075c](https://github.com/datavzrd/datavzrd/commit/e82075c87966ac0b2f429783d7f7ad154d31cc49))

## [2.46.2](https://github.com/datavzrd/datavzrd/compare/v2.46.1...v2.46.2) (2025-01-17)


### Bug Fixes

* Fix heatmap not working due to serialization with kebab-case ([148a742](https://github.com/datavzrd/datavzrd/commit/148a7424f986df2ffff86bf53d748b81760c6939))
* Fix menu not working due to toast placement ([f100bbe](https://github.com/datavzrd/datavzrd/commit/f100bbea988780018964bf277218bbe472c658b2))

## [2.46.1](https://github.com/datavzrd/datavzrd/compare/v2.46.0...v2.46.1) (2025-01-15)


### Bug Fixes

* Fix wrong case for configs generated with datavzrd suggest ([#865](https://github.com/datavzrd/datavzrd/issues/865)) ([8323cee](https://github.com/datavzrd/datavzrd/commit/8323ceea480d788f83d31480ed648bebe59e1f6c)), closes [#864](https://github.com/datavzrd/datavzrd/issues/864)
* Remove suffix from dataset name for datavzrd suggest ([88fa251](https://github.com/datavzrd/datavzrd/commit/88fa25154122b5d9099a3f27ce6a5f38cf3758c8))

## [2.46.0](https://github.com/datavzrd/datavzrd/compare/v2.45.1...v2.46.0) (2025-01-10)


### Features

* Add new subcommand for suggesting configurations based on files ([#858](https://github.com/datavzrd/datavzrd/issues/858)) ([e460e04](https://github.com/datavzrd/datavzrd/commit/e460e046a74e241d842391d56c52f95cf9fc368f))
* Add publish subcommand ([#856](https://github.com/datavzrd/datavzrd/issues/856)) ([1c8facc](https://github.com/datavzrd/datavzrd/commit/1c8faccf41764aa69c3a82414f48ff0e7523a5a3))

## [2.45.1](https://github.com/datavzrd/datavzrd/compare/v2.45.0...v2.45.1) (2025-01-06)


### Bug Fixes

* Make in-memory search case-insensitive ([#852](https://github.com/datavzrd/datavzrd/issues/852)) ([f49f374](https://github.com/datavzrd/datavzrd/commit/f49f374cf9acf877d0c7d9427c26d76466524503)), closes [#846](https://github.com/datavzrd/datavzrd/issues/846)

## [2.45.0](https://github.com/datavzrd/datavzrd/compare/v2.44.4...v2.45.0) (2024-12-10)


### Features

* Allow highlighting values by name and column using URL parameters ([e7914bf](https://github.com/datavzrd/datavzrd/commit/e7914bf5cfdd10d6923705fdffd600987ab1f969))
* Allow redirecting to specific views via URL parameter from reports index file ([#843](https://github.com/datavzrd/datavzrd/issues/843)) ([33107cb](https://github.com/datavzrd/datavzrd/commit/33107cbdbd4199a5cb47f10bc0c438e41fde0bb6))

## [2.44.4](https://github.com/datavzrd/datavzrd/compare/v2.44.3...v2.44.4) (2024-11-19)


### Bug Fixes

* Multi linkout dropdown not showing properly in SVG export ([#834](https://github.com/datavzrd/datavzrd/issues/834)) ([d37da07](https://github.com/datavzrd/datavzrd/commit/d37da07b01ec27b846e4212320b84d1fc6f66fcf))

## [2.44.3](https://github.com/datavzrd/datavzrd/compare/v2.44.2...v2.44.3) (2024-11-06)


### Bug Fixes

* Fix bug when columns containing single quotes ([#823](https://github.com/datavzrd/datavzrd/issues/823)) ([8ab08e5](https://github.com/datavzrd/datavzrd/commit/8ab08e55746a8dceaef09d7a60dcf66bff5232ba))
* Prevent underflow and overflow bins from not showing in histogram ([#824](https://github.com/datavzrd/datavzrd/issues/824)) ([d927bae](https://github.com/datavzrd/datavzrd/commit/d927bae63fc60feb1aae07b81849e4b24ad2a872))

## [2.44.2](https://github.com/datavzrd/datavzrd/compare/v2.44.1...v2.44.2) (2024-11-05)


### Bug Fixes

* Allow use of nominal for scale type ([#820](https://github.com/datavzrd/datavzrd/issues/820)) ([05d2407](https://github.com/datavzrd/datavzrd/commit/05d2407aadd2a65f6bf580d874714288a684a54d))
* Fix formatting for error messages ([#814](https://github.com/datavzrd/datavzrd/issues/814)) ([302b4ce](https://github.com/datavzrd/datavzrd/commit/302b4ce38cd147f635a22ed026343d220e0308d1))
* Improve behaviour for further configuring spells ([#822](https://github.com/datavzrd/datavzrd/issues/822)) ([074de5d](https://github.com/datavzrd/datavzrd/commit/074de5d4da85f3117135ae905cb204fb92dd7338))

## [2.44.1](https://github.com/datavzrd/datavzrd/compare/v2.44.0...v2.44.1) (2024-10-22)


### Bug Fixes

* Fix missing data function for custom plot usage within add-columns ([#808](https://github.com/datavzrd/datavzrd/issues/808)) ([9f9431d](https://github.com/datavzrd/datavzrd/commit/9f9431d0a416a165a35938c8af7cfdddce8f5268))
* Fix missing headers in exported excel file ([#805](https://github.com/datavzrd/datavzrd/issues/805)) ([5071b25](https://github.com/datavzrd/datavzrd/commit/5071b2519c07aa9249631a0211315c489d4a34cb))
* Fix missing unfold option when only add-column uses display-mode detail ([#807](https://github.com/datavzrd/datavzrd/issues/807)) ([df0d47a](https://github.com/datavzrd/datavzrd/commit/df0d47ab5cc39d8d69fdc9244bc7b2f480e77c88))

## [2.44.0](https://github.com/datavzrd/datavzrd/compare/v2.43.6...v2.44.0) (2024-10-22)


### Features

* Add render-img option ([#792](https://github.com/datavzrd/datavzrd/issues/792)) ([633a027](https://github.com/datavzrd/datavzrd/commit/633a027bb633eaa3dda8304550eb74cdfefb7715))

## [2.43.6](https://github.com/datavzrd/datavzrd/compare/v2.43.5...v2.43.6) (2024-10-21)


### Bug Fixes

* Fix row being unavailable in data function of custom plots with display-mode detail ([#802](https://github.com/datavzrd/datavzrd/issues/802)) ([0fc7166](https://github.com/datavzrd/datavzrd/commit/0fc71662785bf16c902e55b5cc5682e6567b1fab))

## [2.43.5](https://github.com/datavzrd/datavzrd/compare/v2.43.4...v2.43.5) (2024-10-15)


### Bug Fixes

* Fix popover z-index for numeric search widget ([#798](https://github.com/datavzrd/datavzrd/issues/798)) ([3cecbd6](https://github.com/datavzrd/datavzrd/commit/3cecbd638fd1a83baaf13605558c93e10bd708e4))
* Improve plot controls and container size ([#796](https://github.com/datavzrd/datavzrd/issues/796)) ([7867ab1](https://github.com/datavzrd/datavzrd/commit/7867ab1268dc8f4ca9c3c5898c300d51184d783b))

## [2.43.4](https://github.com/datavzrd/datavzrd/compare/v2.43.3...v2.43.4) (2024-10-09)


### Bug Fixes

* Remove unused import ([#793](https://github.com/datavzrd/datavzrd/issues/793)) ([1736ef7](https://github.com/datavzrd/datavzrd/commit/1736ef7cc3aa6dea39e83ef089a0a21874e242f1))

## [2.43.3](https://github.com/datavzrd/datavzrd/compare/v2.43.2...v2.43.3) (2024-10-04)


### Bug Fixes

* Fix render-html script placement ([8f9ed75](https://github.com/datavzrd/datavzrd/commit/8f9ed75b8302862c572247bfc39fc87f8643c4d6))

## [2.43.2](https://github.com/datavzrd/datavzrd/compare/v2.43.1...v2.43.2) (2024-10-01)


### Bug Fixes

* Adjust QR code size for smaller screens ([c5570d2](https://github.com/datavzrd/datavzrd/commit/c5570d273b36c7ce5c0c0a1c27952521023b9f1f))

## [2.43.1](https://github.com/datavzrd/datavzrd/compare/v2.43.0...v2.43.1) (2024-10-01)


### Bug Fixes

* Fix row sharing ([d6c6b29](https://github.com/datavzrd/datavzrd/commit/d6c6b295759eed5278d5ccb4d240e333713d6609))

## [2.43.0](https://github.com/datavzrd/datavzrd/compare/v2.42.1...v2.43.0) (2024-09-27)


### Features

* Add datavzrd spells ([#783](https://github.com/datavzrd/datavzrd/issues/783)) ([f27011f](https://github.com/datavzrd/datavzrd/commit/f27011f05b0439b7e356e0a0a6833a92118193c3))

## [2.42.1](https://github.com/datavzrd/datavzrd/compare/v2.42.0...v2.42.1) (2024-09-24)


### Bug Fixes

* Deactivate plot view resize controls for composite plots ([#781](https://github.com/datavzrd/datavzrd/issues/781)) ([bb739be](https://github.com/datavzrd/datavzrd/commit/bb739be1cb44a38e67fb815aba08253739d7e366))

## [2.42.0](https://github.com/datavzrd/datavzrd/compare/v2.41.3...v2.42.0) (2024-09-16)


### Features

* Add size controls for plot views ([#778](https://github.com/datavzrd/datavzrd/issues/778)) ([a33f28d](https://github.com/datavzrd/datavzrd/commit/a33f28dc1c4235aea9c1e7db9a850cc48db6eb02))

## [2.41.3](https://github.com/datavzrd/datavzrd/compare/v2.41.2...v2.41.3) (2024-09-03)


### Bug Fixes

* Reconstruct table after SVG export ([0cd425a](https://github.com/datavzrd/datavzrd/commit/0cd425a0e601b5b35610d1e0ebf37e06659a6829))

## [2.41.2](https://github.com/datavzrd/datavzrd/compare/v2.41.1...v2.41.2) (2024-08-20)


### Bug Fixes

* Fix heatmaps in detail mode when another heatmap uses custom-content ([c1114ef](https://github.com/datavzrd/datavzrd/commit/c1114ef5c3983e3e28c2673be2d4a961d0a10065))
* Fix precision for heatmaps with display-mode: detail ([f46962b](https://github.com/datavzrd/datavzrd/commit/f46962bced945b7480082c71b6eb86ab27e3775c))

## [2.41.1](https://github.com/datavzrd/datavzrd/compare/v2.41.0...v2.41.1) (2024-07-22)


### Bug Fixes

* Fix additional header row offset ([#756](https://github.com/datavzrd/datavzrd/issues/756)) ([d095ca2](https://github.com/datavzrd/datavzrd/commit/d095ca26ccaabc5e3eab873053315800a4c1845c))

## [2.41.0](https://github.com/datavzrd/datavzrd/compare/v2.40.0...v2.41.0) (2024-07-12)


### Features

* Allow unsorting tables ([#751](https://github.com/datavzrd/datavzrd/issues/751)) ([de3fd98](https://github.com/datavzrd/datavzrd/commit/de3fd98120e271fa3770afe6305c888d1048a612))

## [2.40.0](https://github.com/datavzrd/datavzrd/compare/v2.39.1...v2.40.0) (2024-07-10)


### Features

* Improve context of error messages with format_serde_error ([#749](https://github.com/datavzrd/datavzrd/issues/749)) ([af7cfbe](https://github.com/datavzrd/datavzrd/commit/af7cfbe4f66d34f65d7a699ae91a0cdd063f3a8d))

## [2.39.1](https://github.com/datavzrd/datavzrd/compare/v2.39.0...v2.39.1) (2024-07-09)


### Bug Fixes

* Fix SVG export for basic views without webview controls and linkouts ([f75bbc4](https://github.com/datavzrd/datavzrd/commit/f75bbc407d6659baee5c119f74cbc0cc2e725311))

## [2.39.0](https://github.com/datavzrd/datavzrd/compare/v2.38.3...v2.39.0) (2024-07-09)


### Features

* Show active sort order visually ([4d9956a](https://github.com/datavzrd/datavzrd/commit/4d9956aaadcf7215a531ab378094ddc65745cf21))

## [2.38.3](https://github.com/datavzrd/datavzrd/compare/v2.38.2...v2.38.3) (2024-07-05)


### Bug Fixes

* Escape description string ([#737](https://github.com/datavzrd/datavzrd/issues/737)) ([5f82cf9](https://github.com/datavzrd/datavzrd/commit/5f82cf943f546ffdb360a47d60cf333c47d1061c))

## [2.38.2](https://github.com/datavzrd/datavzrd/compare/v2.38.1...v2.38.2) (2024-06-26)


### Bug Fixes

* Fix last column hidden on exported svg and adjust header height to eventual label ([#733](https://github.com/datavzrd/datavzrd/issues/733)) ([0fcd3d7](https://github.com/datavzrd/datavzrd/commit/0fcd3d750c345d19c84aa78f7ee07e2464b57645))
* Remove heatmap table export which is superseeded by svg export ([#731](https://github.com/datavzrd/datavzrd/issues/731)) ([be98965](https://github.com/datavzrd/datavzrd/commit/be98965a2027fd64474602f701e22b21870f269b))

## [2.38.1](https://github.com/datavzrd/datavzrd/compare/v2.38.0...v2.38.1) (2024-06-25)


### Performance Improvements

* Use better link time optimization on release profile ([#728](https://github.com/datavzrd/datavzrd/issues/728)) ([2aad0a6](https://github.com/datavzrd/datavzrd/commit/2aad0a61d456010b955587e8ae9eeca213eadbe6))

## [2.38.0](https://github.com/datavzrd/datavzrd/compare/v2.37.0...v2.38.0) (2024-06-21)


### Features

* Add user notification for horizontal scrolling when viewport width is exceeded ([4bcb22b](https://github.com/datavzrd/datavzrd/commit/4bcb22bfec3316f0a827a792d7190535e4be257f))
* Allow hiding columns for in-memory-reports ([#726](https://github.com/datavzrd/datavzrd/issues/726)) ([4656016](https://github.com/datavzrd/datavzrd/commit/4656016519484d653125f732be7570888b1d7f13))
* Allow sorting for in-memory-reports ([#724](https://github.com/datavzrd/datavzrd/issues/724)) ([9eb38b1](https://github.com/datavzrd/datavzrd/commit/9eb38b1ff8d71f17fb16e764a47806ca0d76ff97))


### Bug Fixes

* Fix static search and plot views ([0be4d7a](https://github.com/datavzrd/datavzrd/commit/0be4d7ab1dbe3eb9e6a1034a30991d1109e2f585))

## [2.37.0](https://github.com/datavzrd/datavzrd/compare/v2.36.15...v2.37.0) (2024-06-18)


### Features

* Allow exporting table as SVG file ([#693](https://github.com/datavzrd/datavzrd/issues/693)) ([0f32d66](https://github.com/datavzrd/datavzrd/commit/0f32d66c8856833881b006a96b016612732fb5f2))

## [2.36.15](https://github.com/datavzrd/datavzrd/compare/v2.36.14...v2.36.15) (2024-06-12)


### Bug Fixes

* Remove null being displayed when table doesnt have a description ([#720](https://github.com/datavzrd/datavzrd/issues/720)) ([fac0d6d](https://github.com/datavzrd/datavzrd/commit/fac0d6d8d7633aa3c1dcfad0731c540340184302))

## [2.36.14](https://github.com/datavzrd/datavzrd/compare/v2.36.13...v2.36.14) (2024-06-11)


### Performance Improvements

* Render html contents via javascript ([#717](https://github.com/datavzrd/datavzrd/issues/717)) ([8c00967](https://github.com/datavzrd/datavzrd/commit/8c00967c1fd4b5619421f0a0ce6571696d699c19))

## [2.36.13](https://github.com/datavzrd/datavzrd/compare/v2.36.12...v2.36.13) (2024-06-07)


### Performance Improvements

* Add modals via javascript for improved storage ([#716](https://github.com/datavzrd/datavzrd/issues/716)) ([e500d83](https://github.com/datavzrd/datavzrd/commit/e500d838cdb72050c31ce9d38edda329812a0514))
* Bundle css into javascript ([#714](https://github.com/datavzrd/datavzrd/issues/714)) ([95a7ed4](https://github.com/datavzrd/datavzrd/commit/95a7ed4aad38079682a727eb79e7e8eaa941d5cd))

## [2.36.12](https://github.com/datavzrd/datavzrd/compare/v2.36.11...v2.36.12) (2024-05-07)


### Bug Fixes

* Fix heatmap domain retrieval ([#698](https://github.com/datavzrd/datavzrd/issues/698)) ([18cc469](https://github.com/datavzrd/datavzrd/commit/18cc469f140b6fd09744bd3dbcc4835f28269a44))

## [2.36.11](https://github.com/datavzrd/datavzrd/compare/v2.36.10...v2.36.11) (2024-05-03)


### Bug Fixes

* Display labels with display-mode: detail ([#695](https://github.com/datavzrd/datavzrd/issues/695)) ([708e601](https://github.com/datavzrd/datavzrd/commit/708e60163aa83b75f5486e796c75a4046cd076a7))

## [2.36.10](https://github.com/datavzrd/datavzrd/compare/v2.36.9...v2.36.10) (2024-04-30)


### Bug Fixes

* Fix rendering of custom plot for display-mode: normal ([5841f34](https://github.com/datavzrd/datavzrd/commit/5841f34fd27c68d5d1c318bfe9f836c4ba39eaf7))

## [2.36.9](https://github.com/datavzrd/datavzrd/compare/v2.36.8...v2.36.9) (2024-03-15)


### Bug Fixes

* Dont minify custom javascript functions ([#676](https://github.com/datavzrd/datavzrd/issues/676)) ([780018a](https://github.com/datavzrd/datavzrd/commit/780018a8d2ce4d5bd1e1a9b6c110418872eafff1))

## [2.36.8](https://github.com/datavzrd/datavzrd/compare/v2.36.7...v2.36.8) (2024-03-12)


### Bug Fixes

* Revert usage of numeric json types ([930a877](https://github.com/datavzrd/datavzrd/commit/930a877c7496bf562ffcca8c57f6bde37ac6a0ef))

## [2.36.7](https://github.com/datavzrd/datavzrd/compare/v2.36.6...v2.36.7) (2024-03-12)


### Bug Fixes

* Skip validations for non-present optional columns ([#673](https://github.com/datavzrd/datavzrd/issues/673)) ([6379d21](https://github.com/datavzrd/datavzrd/commit/6379d2121f9497eb7cbddaf969a728caa2a68874))

## [2.36.6](https://github.com/datavzrd/datavzrd/compare/v2.36.5...v2.36.6) (2024-03-11)


### Bug Fixes

* Change integer type to fix possible overflow error ([#671](https://github.com/datavzrd/datavzrd/issues/671)) ([fa629b8](https://github.com/datavzrd/datavzrd/commit/fa629b8f187ae01a90388376b027b29d43c3b0e1))

## [2.36.5](https://github.com/datavzrd/datavzrd/compare/v2.36.4...v2.36.5) (2024-03-08)


### Performance Improvements

* Use numeric json types ([#668](https://github.com/datavzrd/datavzrd/issues/668)) ([b623473](https://github.com/datavzrd/datavzrd/commit/b62347332a1b15c94742c28f096ce044c938ea0b))

## [2.36.4](https://github.com/datavzrd/datavzrd/compare/v2.36.3...v2.36.4) (2024-03-04)


### Performance Improvements

* Use JSONM for compression ([#666](https://github.com/datavzrd/datavzrd/issues/666)) ([512e410](https://github.com/datavzrd/datavzrd/commit/512e4101560033fe075e09dc364093ab8fe51641))

## [2.36.3](https://github.com/datavzrd/datavzrd/compare/v2.36.2...v2.36.3) (2024-02-28)


### Performance Improvements

* Minify table html files ([#661](https://github.com/datavzrd/datavzrd/issues/661)) ([e1219cd](https://github.com/datavzrd/datavzrd/commit/e1219cd608ed0ed1f4fab112e20faf7fad6f1aa5))

## [2.36.2](https://github.com/datavzrd/datavzrd/compare/v2.36.1...v2.36.2) (2024-02-27)


### Performance Improvements

* Use single modal for histograms of all columns ([#659](https://github.com/datavzrd/datavzrd/issues/659)) ([ba0e705](https://github.com/datavzrd/datavzrd/commit/ba0e705e3799510342a2652075df57bb9fe319b2))

## [2.36.1](https://github.com/datavzrd/datavzrd/compare/v2.36.0...v2.36.1) (2024-02-26)


### Miscellaneous Chores

* release 2.36.1 ([d9d021b](https://github.com/datavzrd/datavzrd/commit/d9d021b9df029feb7fa057cae7380b62916e8903))

## [2.36.0](https://github.com/datavzrd/datavzrd/compare/v2.35.4...v2.36.0) (2024-02-26)


### Features

* Add line-numbers keyword ([#648](https://github.com/datavzrd/datavzrd/issues/648)) ([77196cc](https://github.com/datavzrd/datavzrd/commit/77196cc8b58d9704fdc8afa7322235dc476d5680))
* Allow downloading filtered data ([#646](https://github.com/datavzrd/datavzrd/issues/646)) ([bf112a4](https://github.com/datavzrd/datavzrd/commit/bf112a4c59f144a065277d9e84d279e6d5c92ff4))
* Support json input via readervzrd ([#651](https://github.com/datavzrd/datavzrd/issues/651)) ([994f897](https://github.com/datavzrd/datavzrd/commit/994f8978f4e292aae3b3caabe40799b6b8612639))


### Bug Fixes

* Adjust plot and html views to match styling of table views with padding for small descriptions ([#645](https://github.com/datavzrd/datavzrd/issues/645)) ([1700cf1](https://github.com/datavzrd/datavzrd/commit/1700cf118f77b1b2047fc78cf7b6a2b6be576662))
* Fix brush plot on firefox ([#643](https://github.com/datavzrd/datavzrd/issues/643)) ([e6fcbec](https://github.com/datavzrd/datavzrd/commit/e6fcbecc7463e43700801fe75379a0bedba45e8c))
* Fix plot view getting overlapped by filters ([#638](https://github.com/datavzrd/datavzrd/issues/638)) ([14763f6](https://github.com/datavzrd/datavzrd/commit/14763f637ef5cf08f93d21e367da9406333ffa68))

## [2.35.4](https://github.com/datavzrd/datavzrd/compare/v2.35.3...v2.35.4) (2024-01-24)


### Bug Fixes

* Fix bar plot without color definition ([#634](https://github.com/datavzrd/datavzrd/issues/634)) ([516e65e](https://github.com/datavzrd/datavzrd/commit/516e65ed373b049dd9dd094600dc3172bb7ee852))

## [2.35.3](https://github.com/datavzrd/datavzrd/compare/v2.35.2...v2.35.3) (2024-01-22)


### Performance Improvements

* Use lz-string compression for search dialogs ([#631](https://github.com/datavzrd/datavzrd/issues/631)) ([5cf0f1a](https://github.com/datavzrd/datavzrd/commit/5cf0f1af366db7c496ac188c1f6cc75aa24d2446))

## [2.35.2](https://github.com/datavzrd/datavzrd/compare/v2.35.1...v2.35.2) (2024-01-19)


### Features

* Move documentation to website ([#626](https://github.com/datavzrd/datavzrd/issues/626)) ([eede301](https://github.com/datavzrd/datavzrd/commit/eede301e2cd17b6387c4f94d622086882b864829))


### Miscellaneous Chores

* Release 2.35.2 ([c2dfb42](https://github.com/datavzrd/datavzrd/commit/c2dfb4255d2cd2279aeb436c324ce48c77bdef41))
* Release 2.35.2 ([aef0530](https://github.com/datavzrd/datavzrd/commit/aef0530e79c0590b01c78d3ec0a26eb165c48de4))
* Release 2.35.2 ([30140c9](https://github.com/datavzrd/datavzrd/commit/30140c90c6fd739ee46af87dd7ad618b174d3f44))

## [2.35.1](https://www.github.com/datavzrd/datavzrd/compare/v2.35.0...v2.35.1) (2024-01-18)


### Bug Fixes

* Allow sequential scales with schemes ([#620](https://www.github.com/datavzrd/datavzrd/issues/620)) ([e1b0c51](https://www.github.com/datavzrd/datavzrd/commit/e1b0c51f6545220eefd564490fb8443339255207))

## [2.35.0](https://www.github.com/datavzrd/datavzrd/compare/v2.34.0...v2.35.0) (2023-12-20)


### Features

* Add new multi-select filter widgets for text columns with few values ([#604](https://www.github.com/datavzrd/datavzrd/issues/604)) ([08af75f](https://www.github.com/datavzrd/datavzrd/commit/08af75f146b3f676272065f4791ce95c64f86bf9))

## [2.34.0](https://www.github.com/datavzrd/datavzrd/compare/v2.33.2...v2.34.0) (2023-12-14)


### Features

* Preprocess color words for more aesthetic colors ([#600](https://www.github.com/datavzrd/datavzrd/issues/600)) ([35fac66](https://www.github.com/datavzrd/datavzrd/commit/35fac6647fccea2df9ecb071f08b4b5ae45dd365))

### [2.33.2](https://www.github.com/datavzrd/datavzrd/compare/v2.33.1...v2.33.2) (2023-12-08)


### Bug Fixes

* Fix missing header offset for views with static paging ([#598](https://www.github.com/datavzrd/datavzrd/issues/598)) ([14d38bb](https://www.github.com/datavzrd/datavzrd/commit/14d38bb774e276cfbd15ba45bcd787561d7aa5b9))

### [2.33.1](https://www.github.com/datavzrd/datavzrd/compare/v2.33.0...v2.33.1) (2023-12-08)


### Bug Fixes

* Fix non-working precision keyword for case 0 ([#596](https://www.github.com/datavzrd/datavzrd/issues/596)) ([aea4db2](https://www.github.com/datavzrd/datavzrd/commit/aea4db2f432367ef27d4fd4e26ccf77f7ce74953))

## [2.33.0](https://www.github.com/datavzrd/datavzrd/compare/v2.32.0...v2.33.0) (2023-11-22)


### Features

* Add padding to description if it is small ([#593](https://www.github.com/datavzrd/datavzrd/issues/593)) ([c94aa9e](https://www.github.com/datavzrd/datavzrd/commit/c94aa9e49f1cbe533d98f2dda3a131046cdaa9de))


### Bug Fixes

* Fix hidden view selection by description ([#591](https://www.github.com/datavzrd/datavzrd/issues/591)) ([6e71ed1](https://www.github.com/datavzrd/datavzrd/commit/6e71ed107f289ab880dd0fa378fdf8e76be8d11e))

## [2.32.0](https://www.github.com/datavzrd/datavzrd/compare/v2.31.1...v2.32.0) (2023-11-21)


### Features

* Add color option to tick and bar plots ([#589](https://www.github.com/datavzrd/datavzrd/issues/589)) ([6fbfad0](https://www.github.com/datavzrd/datavzrd/commit/6fbfad0ccb560f234d893457bd337ddc81cd97dd))

### [2.31.1](https://www.github.com/datavzrd/datavzrd/compare/v2.31.0...v2.31.1) (2023-11-20)


### Bug Fixes

* Remove domain-mid column type error on empty datasets ([#583](https://www.github.com/datavzrd/datavzrd/issues/583)) ([003d96b](https://www.github.com/datavzrd/datavzrd/commit/003d96bd122d0a6a98eb271f89a4dc5cc88d18f6))

## [2.31.0](https://www.github.com/datavzrd/datavzrd/compare/v2.30.0...v2.31.0) (2023-11-09)


### Features

* Add domain-mid keyword for heatmaps ([#574](https://www.github.com/datavzrd/datavzrd/issues/574)) ([3f4dd2a](https://www.github.com/datavzrd/datavzrd/commit/3f4dd2a29d6d1da6b9e9367bda229e82a39b00ea))

## [2.30.0](https://www.github.com/datavzrd/datavzrd/compare/v2.29.1...v2.30.0) (2023-11-07)


### Features

* Allow custom-content in link-to-url spec ([#572](https://www.github.com/datavzrd/datavzrd/issues/572)) ([41b1a06](https://www.github.com/datavzrd/datavzrd/commit/41b1a0682d38bba7b6edece500c7dcbd9163c475))

### [2.29.1](https://www.github.com/datavzrd/datavzrd/compare/v2.29.0...v2.29.1) (2023-11-06)


### Bug Fixes

* Fix potential wrong ordering of add-columns ([#568](https://www.github.com/datavzrd/datavzrd/issues/568)) ([369059d](https://www.github.com/datavzrd/datavzrd/commit/369059d3ed66434bfb32a1cd5cb4f791efd74176))

## [2.29.0](https://www.github.com/datavzrd/datavzrd/compare/v2.28.0...v2.29.0) (2023-11-03)


### Features

* Allow specifying additional columns generated from dataset ([#566](https://www.github.com/datavzrd/datavzrd/issues/566)) ([3ed766a](https://www.github.com/datavzrd/datavzrd/commit/3ed766ad8a4748d5d6acb34423d489ad138a589f))

## [2.28.0](https://www.github.com/datavzrd/datavzrd/compare/v2.27.0...v2.28.0) (2023-10-25)


### Features

* Move filter mechanism into popover ([#561](https://www.github.com/datavzrd/datavzrd/issues/561)) ([dcd310e](https://www.github.com/datavzrd/datavzrd/commit/dcd310e78f213a6d0ad18ce387128c7c7c5a8676))

## [2.27.0](https://www.github.com/datavzrd/datavzrd/compare/v2.26.0...v2.27.0) (2023-10-17)


### Features

* Add special handling for ellipsis: 0 ([#553](https://www.github.com/datavzrd/datavzrd/issues/553)) ([c8828c2](https://www.github.com/datavzrd/datavzrd/commit/c8828c2464ef333ec114a050df74a06c43ae4a9b))

## [2.26.0](https://www.github.com/datavzrd/datavzrd/compare/v2.25.0...v2.26.0) (2023-10-05)


### Features

* Allow quick heatmap defintions via vega-lite type ([#548](https://www.github.com/datavzrd/datavzrd/issues/548)) ([15e721a](https://www.github.com/datavzrd/datavzrd/commit/15e721a8bac8e6eda4a0e52a923954c36dd8a8be))

## [2.25.0](https://www.github.com/datavzrd/datavzrd/compare/v2.24.1...v2.25.0) (2023-09-18)


### Features

* Show description by default with higher z-index and lower background opacity ([#539](https://www.github.com/datavzrd/datavzrd/issues/539)) ([21fc2b7](https://www.github.com/datavzrd/datavzrd/commit/21fc2b791b886df0127ed77485348ade6f22a2ae))


### Bug Fixes

* Remove duplicated word rows ([#540](https://www.github.com/datavzrd/datavzrd/issues/540)) ([f3772d1](https://www.github.com/datavzrd/datavzrd/commit/f3772d18f7a1344359c5a97b3b91240dd4ea1393))

### [2.24.1](https://www.github.com/datavzrd/datavzrd/compare/v2.24.0...v2.24.1) (2023-09-07)


### Bug Fixes

* Show row count badge only for table views ([#535](https://www.github.com/datavzrd/datavzrd/issues/535)) ([054edbe](https://www.github.com/datavzrd/datavzrd/commit/054edbeff9800eaf5790f8a13dfe9831d32838f6))

## [2.24.0](https://www.github.com/datavzrd/datavzrd/compare/v2.23.9...v2.24.0) (2023-09-05)


### Features

* Allow custom or custom-path usage with display-mode: detail ([#532](https://www.github.com/datavzrd/datavzrd/issues/532)) ([83b7289](https://www.github.com/datavzrd/datavzrd/commit/83b728921372b7fe9b10f02ab6c671f0429cfc64))

### [2.23.9](https://www.github.com/datavzrd/datavzrd/compare/v2.23.8...v2.23.9) (2023-08-28)


### Miscellaneous Chores

* release 2.23.9 ([28a97ba](https://www.github.com/datavzrd/datavzrd/commit/28a97ba3a865d4adb275db1c8eb3ed8b37bff42f))

### [2.23.8](https://www.github.com/datavzrd/datavzrd/compare/v2.23.7...v2.23.8) (2023-08-24)


### Bug Fixes

* Fix rendering for reports with aux-domains ([#519](https://www.github.com/datavzrd/datavzrd/issues/519)) ([d5ef444](https://www.github.com/datavzrd/datavzrd/commit/d5ef444b64147c37b16e103f04fc7602b62c714a))

### [2.23.7](https://www.github.com/datavzrd/datavzrd/compare/v2.23.6...v2.23.7) (2023-08-21)


### Bug Fixes

* Fix possibly misplaced view dropdown for very long titles ([#511](https://www.github.com/datavzrd/datavzrd/issues/511)) ([b4ec137](https://www.github.com/datavzrd/datavzrd/commit/b4ec137ed274ce30f41ddb91709a2381de80b906))

### [2.23.6](https://www.github.com/datavzrd/datavzrd/compare/v2.23.5...v2.23.6) (2023-08-21)


### Bug Fixes

* Fix static search dialog ([#508](https://www.github.com/datavzrd/datavzrd/issues/508)) ([07e90ef](https://www.github.com/datavzrd/datavzrd/commit/07e90ef20730fd7282ec57cd3d67c6f11842ed26))

### [2.23.5](https://www.github.com/datavzrd/datavzrd/compare/v2.23.4...v2.23.5) (2023-08-18)


### Bug Fixes

* Fix histogram embedding ([#504](https://www.github.com/datavzrd/datavzrd/issues/504)) ([93445ea](https://www.github.com/datavzrd/datavzrd/commit/93445eafeec1d0260609fbd5996dd4cb750e8d80))

### [2.23.4](https://www.github.com/datavzrd/datavzrd/compare/v2.23.3...v2.23.4) (2023-08-18)


### Bug Fixes

* Fix embed search function call ([#501](https://www.github.com/datavzrd/datavzrd/issues/501)) ([239dd12](https://www.github.com/datavzrd/datavzrd/commit/239dd12e890bee2318937c3fce6f27e62cfc6b11))

### [2.23.3](https://www.github.com/datavzrd/datavzrd/compare/v2.23.2...v2.23.3) (2023-08-16)


### Bug Fixes

* Export embed_search function ([#497](https://www.github.com/datavzrd/datavzrd/issues/497)) ([5631599](https://www.github.com/datavzrd/datavzrd/commit/563159946f429728977deefdd7ae554ffd3ebbb1))
* Optimize new menu design and usage ([#493](https://www.github.com/datavzrd/datavzrd/issues/493)) ([4019920](https://www.github.com/datavzrd/datavzrd/commit/40199209dc4393c29a0e7f90faeb4332ce713c7a))

### [2.23.2](https://www.github.com/datavzrd/datavzrd/compare/v2.23.1...v2.23.2) (2023-08-10)


### Bug Fixes

* Fix custom-content for heatmap definitions ([#494](https://www.github.com/datavzrd/datavzrd/issues/494)) ([d5c6856](https://www.github.com/datavzrd/datavzrd/commit/d5c6856a2f176cfb5ebb53b06498409858bc2cff))

### [2.23.1](https://www.github.com/datavzrd/datavzrd/compare/v2.23.0...v2.23.1) (2023-08-04)


### Bug Fixes

* Improve error message for JSON parsing error ([#488](https://www.github.com/datavzrd/datavzrd/issues/488)) ([628192a](https://www.github.com/datavzrd/datavzrd/commit/628192a16e76a1a35ff55ee028e341aede49fc0b))
* Show missing table headers ([#489](https://www.github.com/datavzrd/datavzrd/issues/489)) ([9b7cc4a](https://www.github.com/datavzrd/datavzrd/commit/9b7cc4a3da6846f5ed16b99110214a42a7bbd2d8))

## [2.23.0](https://www.github.com/datavzrd/datavzrd/compare/v2.22.0...v2.23.0) (2023-08-03)


### Features

* Add hamburger menu ([#486](https://www.github.com/datavzrd/datavzrd/issues/486)) ([006dd97](https://www.github.com/datavzrd/datavzrd/commit/006dd97fed14efce6c75aaf01e06a54a60d3087c))


### Bug Fixes

* Fix clear filters ([#478](https://www.github.com/datavzrd/datavzrd/issues/478)) ([22923db](https://www.github.com/datavzrd/datavzrd/commit/22923db0f7990f5ef073c74bda5320a7f264bf96))

## [2.22.0](https://www.github.com/datavzrd/datavzrd/compare/v2.21.2...v2.22.0) (2023-07-06)


### Features

* Show error message and stack when custom function fails ([#462](https://www.github.com/datavzrd/datavzrd/issues/462)) ([91bfa9a](https://www.github.com/datavzrd/datavzrd/commit/91bfa9a825ef61ec3dc8f017c280288735b8ede7))


### Bug Fixes

* Add npm build to build.rs ([#466](https://www.github.com/datavzrd/datavzrd/issues/466)) ([8d843b2](https://www.github.com/datavzrd/datavzrd/commit/8d843b20f1077d51746983e6f7c23a445509cdd6))
* Fix page calculation ([#467](https://www.github.com/datavzrd/datavzrd/issues/467)) ([23e454c](https://www.github.com/datavzrd/datavzrd/commit/23e454c06079b8aaa0176bf396bc823b8bc729b2))

### [2.21.2](https://www.github.com/datavzrd/datavzrd/compare/v2.21.1...v2.21.2) (2023-07-03)


### Bug Fixes

* Fix hidden table headers when table has additional headers ([#457](https://www.github.com/datavzrd/datavzrd/issues/457)) ([415c646](https://www.github.com/datavzrd/datavzrd/commit/415c6469a88fe0259e4a2af8fe3813b8b666162a))

### [2.21.1](https://www.github.com/datavzrd/datavzrd/compare/v2.21.0...v2.21.1) (2023-06-29)


### Bug Fixes

* proper json encoding for domain boundaries; fixed subtraction overflow error in page count calculation. ([26a4970](https://www.github.com/datavzrd/datavzrd/commit/26a4970107ad37f4c121e90827e7c9d295466ca6))

## [2.21.0](https://www.github.com/datavzrd/datavzrd/compare/v2.20.0...v2.21.0) (2023-06-02)


### Features

* Allow column configuration via range ([#444](https://www.github.com/datavzrd/datavzrd/issues/444)) ([e973a2e](https://www.github.com/datavzrd/datavzrd/commit/e973a2e5b975af5caf5208e1214bc621b63b5cb3))
* Allow LaTeX within table or plot description ([#441](https://www.github.com/datavzrd/datavzrd/issues/441)) ([b41c1fb](https://www.github.com/datavzrd/datavzrd/commit/b41c1fbc1e5cd9902951479ab6429b16abc5b71d))

## [2.20.0](https://www.github.com/datavzrd/datavzrd/compare/v2.19.2...v2.20.0) (2023-05-24)


### Features

* migrate to fancy-regex for regex evaluation (e.g. enabling negative look-ahead/around) ([#432](https://www.github.com/datavzrd/datavzrd/issues/432)) ([5478cb7](https://www.github.com/datavzrd/datavzrd/commit/5478cb705b1b749750fa8a5af1b7495654b4fa46))


### Bug Fixes

* Add missing error message for missing column ([#431](https://www.github.com/datavzrd/datavzrd/issues/431)) ([9528ab0](https://www.github.com/datavzrd/datavzrd/commit/9528ab0a5b85952183c842b9db8cf4b5f0934fb5))
* Only skip plot preprocessing when given dataset is empty ([#434](https://www.github.com/datavzrd/datavzrd/issues/434)) ([8c2a71f](https://www.github.com/datavzrd/datavzrd/commit/8c2a71f69ae981a4ce190803e774875767c718e6))
* Remove re-rendering when mouse leaves brush filter unpressed ([#437](https://www.github.com/datavzrd/datavzrd/issues/437)) ([fa6480c](https://www.github.com/datavzrd/datavzrd/commit/fa6480cc3837f9616a3727f02639dd5361fa3e93))
* remove superfluous dbg statement ([#428](https://www.github.com/datavzrd/datavzrd/issues/428)) ([020cc1d](https://www.github.com/datavzrd/datavzrd/commit/020cc1dc94d958c8d06d3b1f75c8dd46fca569fa))

### [2.19.2](https://www.github.com/datavzrd/datavzrd/compare/v2.19.1...v2.19.2) (2023-05-08)


### Bug Fixes

* Fix dropdown of empty table view ([#424](https://www.github.com/datavzrd/datavzrd/issues/424)) ([fffdf3e](https://www.github.com/datavzrd/datavzrd/commit/fffdf3e797866d40aa9365febcbb14257af4a9d3))

### [2.19.1](https://www.github.com/datavzrd/datavzrd/compare/v2.19.0...v2.19.1) (2023-05-04)


### Bug Fixes

* Skip preprocessing when dataset is empty ([#421](https://www.github.com/datavzrd/datavzrd/issues/421)) ([3bfeaf3](https://www.github.com/datavzrd/datavzrd/commit/3bfeaf3a636133d676a464f919b770ad6ad747a1))

## [2.19.0](https://www.github.com/datavzrd/datavzrd/compare/v2.18.5...v2.19.0) (2023-04-29)


### Features

* Show number of rows in badge ([#418](https://www.github.com/datavzrd/datavzrd/issues/418)) ([6551ebd](https://www.github.com/datavzrd/datavzrd/commit/6551ebd7239da7bfdba2231a761e5736a19444ac))

### [2.18.5](https://www.github.com/datavzrd/datavzrd/compare/v2.18.4...v2.18.5) (2023-04-27)


### Bug Fixes

* `<a target="_blank">` security vulnerability ([#413](https://www.github.com/datavzrd/datavzrd/issues/413)) ([9df908a](https://www.github.com/datavzrd/datavzrd/commit/9df908a6cfb0d5dc1ec3e216d805a554c12fcd27))
* Render missing empty report when dataset with multiple header rows is empty ([#416](https://www.github.com/datavzrd/datavzrd/issues/416)) ([25c7341](https://www.github.com/datavzrd/datavzrd/commit/25c7341cf1460caef0e794421c1fbb8581993e09))

### [2.18.4](https://www.github.com/datavzrd/datavzrd/compare/v2.18.3...v2.18.4) (2023-04-17)


### Bug Fixes

* Fix custom formatter ([#409](https://www.github.com/datavzrd/datavzrd/issues/409)) ([ea53bf2](https://www.github.com/datavzrd/datavzrd/commit/ea53bf26873d6cea6b36121979056cd0db579628))

### [2.18.3](https://www.github.com/datavzrd/datavzrd/compare/v2.18.2...v2.18.3) (2023-03-30)


### Bug Fixes

* Fix table plot for wide tables ([#404](https://www.github.com/datavzrd/datavzrd/issues/404)) ([c8a92ce](https://www.github.com/datavzrd/datavzrd/commit/c8a92ce8bad029bc4abb6834c45a3a97d6145055))
* Pre-calculate numeric heatmap domain ([#402](https://www.github.com/datavzrd/datavzrd/issues/402)) ([b91129a](https://www.github.com/datavzrd/datavzrd/commit/b91129a169b204ad9eb64c4bf998f93583c45ee7))

### [2.18.2](https://www.github.com/datavzrd/datavzrd/compare/v2.18.1...v2.18.2) (2023-03-30)


### Bug Fixes

* Fix domain detection with NA values ([#400](https://www.github.com/datavzrd/datavzrd/issues/400)) ([915c8c8](https://www.github.com/datavzrd/datavzrd/commit/915c8c837e4b3987e5a15ad252917808c74bec18))

### [2.18.1](https://www.github.com/datavzrd/datavzrd/compare/v2.18.0...v2.18.1) (2023-03-22)


### Miscellaneous Chores

* release 2.18.1 ([37ec953](https://www.github.com/datavzrd/datavzrd/commit/37ec9535a006706fe24cc67872f6dd786a75c649))

## [2.18.0](https://www.github.com/datavzrd/datavzrd/compare/v2.17.1...v2.18.0) (2023-03-01)


### Features

* Remove print option in favour of vega plot view ([#366](https://www.github.com/datavzrd/datavzrd/issues/366)) ([f2bd9a0](https://www.github.com/datavzrd/datavzrd/commit/f2bd9a008c08801153773e05467015d3ba01b78e))


### Bug Fixes

* Fix new-window keyword ([#369](https://www.github.com/datavzrd/datavzrd/issues/369)) ([efd2290](https://www.github.com/datavzrd/datavzrd/commit/efd22905ddc536987705ffa248c11b52c6acf1c7))
* Generate default column spec automatically for columns that are not specified via the config ([#364](https://www.github.com/datavzrd/datavzrd/issues/364)) ([b849743](https://www.github.com/datavzrd/datavzrd/commit/b849743d7c1a0e3219518ed6a0d8efe9a07f94f6))

### [2.17.1](https://www.github.com/datavzrd/datavzrd/compare/v2.17.0...v2.17.1) (2023-02-14)


### Bug Fixes

* Fix non-working filter if brush is dragged outside of plot ([#359](https://www.github.com/datavzrd/datavzrd/issues/359)) ([54138ed](https://www.github.com/datavzrd/datavzrd/commit/54138ed311758146efb9e7f376122840eab6218c))

## [2.17.0](https://www.github.com/datavzrd/datavzrd/compare/v2.16.2...v2.17.0) (2023-02-13)


### Features

* Add debug mode ([#354](https://www.github.com/datavzrd/datavzrd/issues/354)) ([d386da2](https://www.github.com/datavzrd/datavzrd/commit/d386da2abca5507165f15bd4eb9c950ce6618c86))


### Bug Fixes

* Fix rendering of header rows after page change ([#358](https://www.github.com/datavzrd/datavzrd/issues/358)) ([ecbe148](https://www.github.com/datavzrd/datavzrd/commit/ecbe14891164e0a1ec10d22488e7de03e34b9d30))

### [2.16.2](https://www.github.com/datavzrd/datavzrd/compare/v2.16.1...v2.16.2) (2023-02-08)


### Bug Fixes

* Fix custom plots on multi page views ([#351](https://www.github.com/datavzrd/datavzrd/issues/351)) ([1618cf5](https://www.github.com/datavzrd/datavzrd/commit/1618cf5840fd66e5657f50cd37370c7072231183))

### [2.16.1](https://www.github.com/datavzrd/datavzrd/compare/v2.16.0...v2.16.1) (2023-02-08)


### Bug Fixes

* Accept double quotes on regexes ([#346](https://www.github.com/datavzrd/datavzrd/issues/346)) ([1c32c10](https://www.github.com/datavzrd/datavzrd/commit/1c32c101fff44649b7526787be8528cea6dfb24c))
* Fix js for multiple header ellipsis usage ([#342](https://www.github.com/datavzrd/datavzrd/issues/342)) ([70aa282](https://www.github.com/datavzrd/datavzrd/commit/70aa282a7b08a884dc9865b84a7fd662886442c6))
* Improve context when calculating links between datasets ([#349](https://www.github.com/datavzrd/datavzrd/issues/349)) ([e29cff1](https://www.github.com/datavzrd/datavzrd/commit/e29cff11f1bee171629891bd1c849fc640a6316e))
* Show ellipsis as tooltip ([#350](https://www.github.com/datavzrd/datavzrd/issues/350)) ([a77509a](https://www.github.com/datavzrd/datavzrd/commit/a77509ac22c9d01ba40d42275013f206ef9b5b3e))

## [2.16.0](https://www.github.com/datavzrd/datavzrd/compare/v2.15.0...v2.16.0) (2023-02-06)


### Features

* Add --overwrite-output option ([#336](https://www.github.com/datavzrd/datavzrd/issues/336)) ([a24f648](https://www.github.com/datavzrd/datavzrd/commit/a24f64866f7252278c9ba36121c7bc20cb1f2d9d))


### Bug Fixes

* Turn off webview controls by default ([#335](https://www.github.com/datavzrd/datavzrd/issues/335)) ([55245ff](https://www.github.com/datavzrd/datavzrd/commit/55245ff2c07da743d6ba41134eae3aba67e32384))

## [2.15.0](https://www.github.com/datavzrd/datavzrd/compare/v2.14.1...v2.15.0) (2023-02-02)


### Features

* Add row sharing option ([#323](https://www.github.com/datavzrd/datavzrd/issues/323)) ([3dad613](https://www.github.com/datavzrd/datavzrd/commit/3dad6137e5ad1d6a6541e6b0ce0a0307aa46a13d))


### Performance Improvements

* Remove html search pages for views that don't use them ([#324](https://www.github.com/datavzrd/datavzrd/issues/324)) ([965eec0](https://www.github.com/datavzrd/datavzrd/commit/965eec091610f660ec26503c89414f7e38fc194f))

### [2.14.1](https://www.github.com/datavzrd/datavzrd/compare/v2.14.0...v2.14.1) (2023-01-23)


### Bug Fixes

* Round domains according to precision ([#319](https://www.github.com/datavzrd/datavzrd/issues/319)) ([a67c687](https://www.github.com/datavzrd/datavzrd/commit/a67c687b60744b43ec8e9c5c304d985ed3402c43))


### Performance Improvements

* Compress data for plot views with lz-string ([#312](https://www.github.com/datavzrd/datavzrd/issues/312)) ([f45f1fc](https://www.github.com/datavzrd/datavzrd/commit/f45f1fcba7add4f812b7ab1c513624046187ecb7))

## [2.14.0](https://www.github.com/datavzrd/datavzrd/compare/v2.13.0...v2.14.0) (2023-01-16)


### Features

* Add ellipsis option for header definitions ([#310](https://www.github.com/datavzrd/datavzrd/issues/310)) ([e9c82ed](https://www.github.com/datavzrd/datavzrd/commit/e9c82edddb188e3de218d6d01d7db273204309de))

## [2.13.0](https://www.github.com/datavzrd/datavzrd/compare/v2.12.0...v2.13.0) (2023-01-11)


### Features

* Add label keyword to column spec ([#305](https://www.github.com/datavzrd/datavzrd/issues/305)) ([b940656](https://www.github.com/datavzrd/datavzrd/commit/b94065600bb8ae3db3cefd5505720935c095d5de))


### Bug Fixes

* allow to access row in data function of custom plot ([#308](https://www.github.com/datavzrd/datavzrd/issues/308)) ([ad78d32](https://www.github.com/datavzrd/datavzrd/commit/ad78d3273694507229d66ce6f58f6a745952d943))
* Fix headers for views without detail mode and no header labels ([#309](https://www.github.com/datavzrd/datavzrd/issues/309)) ([e731876](https://www.github.com/datavzrd/datavzrd/commit/e731876e4ac5ae5df64c4850dc3406c85593d9af))
* Remove validation error when values exceed given domain and clamp is set to true ([#304](https://www.github.com/datavzrd/datavzrd/issues/304)) ([3c5e9fd](https://www.github.com/datavzrd/datavzrd/commit/3c5e9fd8527cfe842cc8be6410f20f44fd18aa4e))

## [2.12.0](https://www.github.com/datavzrd/datavzrd/compare/v2.11.1...v2.12.0) (2023-01-09)


### Features

* Add log scale value validation for plots ([#299](https://www.github.com/datavzrd/datavzrd/issues/299)) ([258c506](https://www.github.com/datavzrd/datavzrd/commit/258c506f7e0253424be9332bb71cc74479fc3dde))


### Bug Fixes

* Fix column classification for tables with additional header rows ([#298](https://www.github.com/datavzrd/datavzrd/issues/298)) ([756fdd0](https://www.github.com/datavzrd/datavzrd/commit/756fdd044b5180a885683280c13d77d7755d1286))
* Fix precision keyword for bar and tick plots ([#301](https://www.github.com/datavzrd/datavzrd/issues/301)) ([bb1e763](https://www.github.com/datavzrd/datavzrd/commit/bb1e7634542f8f70159453b6a773ec07902af97e))

### [2.11.1](https://www.github.com/datavzrd/datavzrd/compare/v2.11.0...v2.11.1) (2022-12-20)


### Bug Fixes

* Add missing clamp parameter to heatmap plot ([#294](https://www.github.com/datavzrd/datavzrd/issues/294)) ([c6b0ee3](https://www.github.com/datavzrd/datavzrd/commit/c6b0ee34fce555ba980a225c45bdc4f00478a5f9))
* Fix wrong data values for tick and bar plots ([#290](https://www.github.com/datavzrd/datavzrd/issues/290)) ([3d5086a](https://www.github.com/datavzrd/datavzrd/commit/3d5086aa9ccef1e6b5eeb4177edaa051660d46c7))

## [2.11.0](https://www.github.com/datavzrd/datavzrd/compare/v2.10.1...v2.11.0) (2022-12-07)


### Features

* Optimize NA value recognition ([#280](https://www.github.com/datavzrd/datavzrd/issues/280)) ([69ce037](https://www.github.com/datavzrd/datavzrd/commit/69ce037190074ae639af5f47ccb212f774d84151))

### [2.10.1](https://www.github.com/datavzrd/datavzrd/compare/v2.10.0...v2.10.1) (2022-12-01)


### Bug Fixes

* Don't show empty values an NaN for numeric columns ([#278](https://www.github.com/datavzrd/datavzrd/issues/278)) ([4806d0c](https://www.github.com/datavzrd/datavzrd/commit/4806d0cc415a2cefb7b3ce334712f0a9d5e73bf1))

## [2.10.0](https://www.github.com/datavzrd/datavzrd/compare/v2.9.0...v2.10.0) (2022-11-30)


### Features

* Make excel export option configurable per dataset ([#276](https://www.github.com/datavzrd/datavzrd/issues/276)) ([c73a6b4](https://www.github.com/datavzrd/datavzrd/commit/c73a6b4beb2d36e5ff94679fe082bd26378847f6))

## [2.9.0](https://www.github.com/datavzrd/datavzrd/compare/v2.8.1...v2.9.0) (2022-11-17)


### Features

* Allow specifying a path to a custom js function ([#267](https://www.github.com/datavzrd/datavzrd/issues/267)) ([1eb1453](https://www.github.com/datavzrd/datavzrd/commit/1eb145338b551285926ff8449ebd90664688f2d3))


### Bug Fixes

* Fix error when rendering empty multi header files ([#268](https://www.github.com/datavzrd/datavzrd/issues/268)) ([9c2b464](https://www.github.com/datavzrd/datavzrd/commit/9c2b4649cc6ab170a048d7a7154625b28f5be309))

### [2.8.1](https://www.github.com/koesterlab/datavzrd/compare/v2.8.0...v2.8.1) (2022-11-11)


### Bug Fixes

* Fix row height ([#264](https://www.github.com/koesterlab/datavzrd/issues/264)) ([0af7952](https://www.github.com/koesterlab/datavzrd/commit/0af7952d92bf5c027378cfa3e46b223c8c31ebae))

## [2.8.0](https://www.github.com/koesterlab/datavzrd/compare/v2.7.2...v2.8.0) (2022-11-11)


### Features

* Add basic excel export option ([#258](https://www.github.com/koesterlab/datavzrd/issues/258)) ([b684381](https://www.github.com/koesterlab/datavzrd/commit/b684381ad64286ce54e93f354a02001b9d0fe7dc))
* Panic if log scale includes zero ([#262](https://www.github.com/koesterlab/datavzrd/issues/262)) ([eb35932](https://www.github.com/koesterlab/datavzrd/commit/eb359325fc2dde93f437f09f9cb1749174595301))
* Validate domains of plots ([#260](https://www.github.com/koesterlab/datavzrd/issues/260)) ([fb3d87a](https://www.github.com/koesterlab/datavzrd/commit/fb3d87af17a71ba263a2f0fe04a3191f28a9065b))

### [2.7.2](https://www.github.com/koesterlab/datavzrd/compare/v2.7.1...v2.7.2) (2022-11-04)


### Bug Fixes

* Fix overlapping fonts by removing line breaks ([#249](https://www.github.com/koesterlab/datavzrd/issues/249)) ([077afdd](https://www.github.com/koesterlab/datavzrd/commit/077afdd654bb88d77c7363ff893d2ab784510ad9))

### [2.7.1](https://www.github.com/koesterlab/datavzrd/compare/v2.7.0...v2.7.1) (2022-11-02)


### Bug Fixes

* more lighweight UI

## [2.7.0](https://www.github.com/koesterlab/datavzrd/compare/v2.6.1...v2.7.0) (2022-10-28)


### Features

* Add config keyword plot-view-legend ([#241](https://www.github.com/koesterlab/datavzrd/issues/241)) ([0f74b72](https://www.github.com/koesterlab/datavzrd/commit/0f74b7261a5ccef447f472a4b4fc2b46d5d002d5))
* Add new keyword bars ([#242](https://www.github.com/koesterlab/datavzrd/issues/242)) ([fc1add6](https://www.github.com/koesterlab/datavzrd/commit/fc1add6aa4bcdd58fd95ff9d38b081f915751248))

### [2.6.1](https://www.github.com/koesterlab/datavzrd/compare/v2.6.0...v2.6.1) (2022-10-25)


### Bug Fixes

* Add context to error when parsing numeric domain ([#238](https://www.github.com/koesterlab/datavzrd/issues/238)) ([3e166cd](https://www.github.com/koesterlab/datavzrd/commit/3e166cd0eb7d71df02f788e2813b65453389049b))
* Fix wrong classification of empty columns ([#239](https://www.github.com/koesterlab/datavzrd/issues/239)) ([c02335d](https://www.github.com/koesterlab/datavzrd/commit/c02335d4fce596b37de867716548a99b4ea33777))

## [2.6.0](https://www.github.com/koesterlab/datavzrd/compare/v2.5.2...v2.6.0) (2022-10-24)


### Features

* Merge legends when domains are equal ([#227](https://www.github.com/koesterlab/datavzrd/issues/227)) ([aa220cb](https://www.github.com/koesterlab/datavzrd/commit/aa220cb786e071b400220d4f67ce3f8cb7e3e241))


### Bug Fixes

* Fix precision behaviour for zero and negative values ([#234](https://www.github.com/koesterlab/datavzrd/issues/234)) ([6b13cda](https://www.github.com/koesterlab/datavzrd/commit/6b13cdac83c005a6b255339b43b3b38a90bd41af))

### [2.5.2](https://www.github.com/koesterlab/datavzrd/compare/v2.5.1...v2.5.2) (2022-10-20)


### Bug Fixes

* Fix precision for non-scientific notation ([#225](https://www.github.com/koesterlab/datavzrd/issues/225)) ([9105d77](https://www.github.com/koesterlab/datavzrd/commit/9105d7748f783ff06848b87b494e3ba504cab184))

### [2.5.1](https://www.github.com/koesterlab/datavzrd/compare/v2.5.0...v2.5.1) (2022-10-13)


### Bug Fixes

* Reformat button help text ([66384bf](https://www.github.com/koesterlab/datavzrd/commit/66384bfbc452990bb62341f36f3a9c49ef32cb67))

## [2.5.0](https://www.github.com/koesterlab/datavzrd/compare/v2.4.0...v2.5.0) (2022-10-13)


### Features

* Add ability to export whole table to vega-lite heatmap ([#218](https://www.github.com/koesterlab/datavzrd/issues/218)) ([44a9644](https://www.github.com/koesterlab/datavzrd/commit/44a9644e264f8f5ba5b4d5f6e15a49605abc481f))


### Bug Fixes

* Align text marks of heatmap table ([#220](https://www.github.com/koesterlab/datavzrd/issues/220)) ([9c7333e](https://www.github.com/koesterlab/datavzrd/commit/9c7333e9a6b2b16250fd7f5bc9eca02f1ed2592c))


### Performance Improvements

* Remove unused data field from heatmap spec ([#221](https://www.github.com/koesterlab/datavzrd/issues/221)) ([74e9b4e](https://www.github.com/koesterlab/datavzrd/commit/74e9b4eb6fe873ab79bae6d48f091bcb514b9e91))

## [2.4.0](https://www.github.com/koesterlab/datavzrd/compare/v2.3.2...v2.4.0) (2022-10-11)


### Features

* Add minify_js to decrease file sizes ([#210](https://www.github.com/koesterlab/datavzrd/issues/210)) ([7515317](https://www.github.com/koesterlab/datavzrd/commit/7515317e6bcf56df2142b45dce72fe91f0c7341d))
* Add new heatmap option clamp ([#216](https://www.github.com/koesterlab/datavzrd/issues/216)) ([7e07df1](https://www.github.com/koesterlab/datavzrd/commit/7e07df111fbe7c17e028212437067e81e46464b9))

### [2.3.2](https://www.github.com/koesterlab/datavzrd/compare/v2.3.1...v2.3.2) (2022-10-10)


### Bug Fixes

* Fix brush filter domain for numeric heatmap plots ([#214](https://www.github.com/koesterlab/datavzrd/issues/214)) ([2de96a8](https://www.github.com/koesterlab/datavzrd/commit/2de96a85970588c03431e3363a4b9dd8a8ccd993))

### [2.3.1](https://www.github.com/koesterlab/datavzrd/compare/v2.3.0...v2.3.1) (2022-10-04)


### Bug Fixes

* Deny unknown fields for configs ([#208](https://www.github.com/koesterlab/datavzrd/issues/208)) ([7ca295f](https://www.github.com/koesterlab/datavzrd/commit/7ca295f3f5da131b04ec53fe916da13e29319fd4))
* Fix entering of unreachable code when data contains empty columns ([#212](https://www.github.com/koesterlab/datavzrd/issues/212)) ([c1df3fa](https://www.github.com/koesterlab/datavzrd/commit/c1df3fa1c0d621720399df2d51e962528eff29df))

## [2.3.0](https://www.github.com/koesterlab/datavzrd/compare/v2.2.0...v2.3.0) (2022-09-28)


### Features

* Align text markers of tick plots ([#203](https://www.github.com/koesterlab/datavzrd/issues/203)) ([ca3113d](https://www.github.com/koesterlab/datavzrd/commit/ca3113dd924409dd012f3eca382f4a06ef7696ac))


### Bug Fixes

* Fix column classification for NA values ([#206](https://www.github.com/koesterlab/datavzrd/issues/206)) ([f1df6db](https://www.github.com/koesterlab/datavzrd/commit/f1df6db89c50e84c86983848a3274cb2f5c21fc3))
* Fix navbar for tables wider than viewport ([#207](https://www.github.com/koesterlab/datavzrd/issues/207)) ([a5cca79](https://www.github.com/koesterlab/datavzrd/commit/a5cca793bed28d2c2e5046454f1765afb8246f9f))

## [2.2.0](https://www.github.com/koesterlab/datavzrd/compare/v2.1.0...v2.2.0) (2022-09-14)


### Features

* Add optional labeling for headers ([#183](https://www.github.com/koesterlab/datavzrd/issues/183)) ([731732a](https://www.github.com/koesterlab/datavzrd/commit/731732a1e578181f2949ab2faf0ec57b2700c692))

## [2.1.0](https://www.github.com/koesterlab/datavzrd/compare/v2.0.0...v2.1.0) (2022-09-09)


### Features

* Add precision keyword for displaying numeric values ([#179](https://www.github.com/koesterlab/datavzrd/issues/179)) ([a899ff2](https://www.github.com/koesterlab/datavzrd/commit/a899ff212d17e5b21d41cd29bdba729ee4eb77ca))

## [2.0.0](https://www.github.com/koesterlab/datavzrd/compare/v1.19.0...v2.0.0) (2022-09-02)


### ⚠ BREAKING CHANGES

* Add heatmap option for additional headers (#174)
* Rename header-rows setting into headers (#176)

### Features

* Add heatmap option for additional headers ([#174](https://www.github.com/koesterlab/datavzrd/issues/174)) ([6f91cd8](https://www.github.com/koesterlab/datavzrd/commit/6f91cd8e8b899228d170dfffb5af3567acc76acc))

## [1.19.0](https://www.github.com/koesterlab/datavzrd/compare/v1.18.1...v1.19.0) (2022-08-24)


### Features

* Add PDF generation for current view ([#171](https://www.github.com/koesterlab/datavzrd/issues/171)) ([4f2a4c4](https://www.github.com/koesterlab/datavzrd/commit/4f2a4c45a48824b39aacdf462d351ab6107009b4))
* Allow rendering custom content into any heatmap cell ([#172](https://www.github.com/koesterlab/datavzrd/issues/172)) ([8c5ba92](https://www.github.com/koesterlab/datavzrd/commit/8c5ba92453f8fc29a71921fc0b1386e9d017e0d7))

### [1.18.1](https://www.github.com/koesterlab/datavzrd/compare/v1.18.0...v1.18.1) (2022-08-16)


### Bug Fixes

* Show empty values in separate category in histograms ([#166](https://www.github.com/koesterlab/datavzrd/issues/166)) ([6780625](https://www.github.com/koesterlab/datavzrd/commit/67806254f0c47bba556feac79e5f1a25e70f58ea))

## [1.18.0](https://www.github.com/koesterlab/datavzrd/compare/v1.17.1...v1.18.0) (2022-08-15)


### Features

* Add new render-html keyword and allow integration of aux-libraries ([#163](https://www.github.com/koesterlab/datavzrd/issues/163)) ([9e8dc4e](https://www.github.com/koesterlab/datavzrd/commit/9e8dc4ec808e639750bd1d043c680c47163eabeb))


### Bug Fixes

* Fix test case for html config deserialization ([7512fd4](https://www.github.com/koesterlab/datavzrd/commit/7512fd4f1e9334224c66832b9bd15b8b170fc400))
* Fix usage of page-size for single page views ([#162](https://www.github.com/koesterlab/datavzrd/issues/162)) ([648bcd3](https://www.github.com/koesterlab/datavzrd/commit/648bcd346d19ace7a8210fb6bea7e3512a102266))

### [1.17.1](https://www.github.com/koesterlab/datavzrd/compare/v1.17.0...v1.17.1) (2022-08-04)


### Bug Fixes

* Remove detail view when columns are hidden ([#158](https://www.github.com/koesterlab/datavzrd/issues/158)) ([ea06cae](https://www.github.com/koesterlab/datavzrd/commit/ea06caee1296b0b4b46b3c02d5fc0284afc5429b))

## [1.17.0](https://www.github.com/koesterlab/datavzrd/compare/v1.16.2...v1.17.0) (2022-06-27)


### Features

* Show tick plots and heatmaps in display-mode: detail ([#150](https://www.github.com/koesterlab/datavzrd/issues/150)) ([b7c1dd1](https://www.github.com/koesterlab/datavzrd/commit/b7c1dd140cbfeaa72d70853f3b80c8685b7a747b))
* Support multiple datasets for render-plot views ([#156](https://www.github.com/koesterlab/datavzrd/issues/156)) ([1e66ff5](https://www.github.com/koesterlab/datavzrd/commit/1e66ff5b6cb47a5fdfb5a39e22e17cc4cbd11454))


### Bug Fixes

* Fix custom plots in detail mode ([#154](https://www.github.com/koesterlab/datavzrd/issues/154)) ([776fc25](https://www.github.com/koesterlab/datavzrd/commit/776fc25e21c65d9ef9b3f356c9b6f6f365a2e48c))

### [1.16.2](https://www.github.com/koesterlab/datavzrd/compare/v1.16.1...v1.16.2) (2022-05-24)


### Bug Fixes

* Fix clear-filter button ([ab3e206](https://www.github.com/koesterlab/datavzrd/commit/ab3e206f749554ddaed586dc200859807080d712))
* Fix cut off dropdown linkouts ([5d785cd](https://www.github.com/koesterlab/datavzrd/commit/5d785cdeeb307aa94f0f632226661d9795399590))

### [1.16.1](https://www.github.com/koesterlab/datavzrd/compare/v1.16.0...v1.16.1) (2022-05-23)


### Bug Fixes

* Fix column highlighting for firefox ([#145](https://www.github.com/koesterlab/datavzrd/issues/145)) ([dfdfb58](https://www.github.com/koesterlab/datavzrd/commit/dfdfb589901c3935c3176e6880f3b368abeab6c2))

## [1.16.0](https://www.github.com/koesterlab/datavzrd/compare/v1.15.0...v1.16.0) (2022-05-23)


### Features

* Allow aux-domain-columns for non-numeric column heatmaps ([#141](https://www.github.com/koesterlab/datavzrd/issues/141)) ([a4f0c74](https://www.github.com/koesterlab/datavzrd/commit/a4f0c745aa5382cb63a8e8bfd72d64ea7cb32128))
* Always display empty heatmap values in white ([5863fe0](https://www.github.com/koesterlab/datavzrd/commit/5863fe0861e749ec648f3433b6fd687ef8cb1a34))
* Improve view navigation ([#135](https://www.github.com/koesterlab/datavzrd/issues/135)) ([2d54e8f](https://www.github.com/koesterlab/datavzrd/commit/2d54e8f618ec8f30ce711e2a44983c36a49ad829))

## [1.15.0](https://www.github.com/koesterlab/datavzrd/compare/v1.14.4...v1.15.0) (2022-05-19)


### Features

* Add new display-mode: hidden ([#140](https://www.github.com/koesterlab/datavzrd/issues/140)) ([67e895d](https://www.github.com/koesterlab/datavzrd/commit/67e895d36ee2fb3613dae0a31b34417c7f696a53))
* Improve brush-filters ([#134](https://www.github.com/koesterlab/datavzrd/issues/134)) ([b577fe1](https://www.github.com/koesterlab/datavzrd/commit/b577fe1c66a47c1c738ce4f2c295db05846ac4b2))
* Improve detail formatter ([#137](https://www.github.com/koesterlab/datavzrd/issues/137)) ([4a30886](https://www.github.com/koesterlab/datavzrd/commit/4a308866390c76decf1986fc62a404e94435dfb3))

### [1.14.4](https://www.github.com/koesterlab/datavzrd/compare/v1.14.3...v1.14.4) (2022-05-18)


### Bug Fixes

* Prevent panic in case of render-table definitions for non-existent columns ([#128](https://www.github.com/koesterlab/datavzrd/issues/128)) ([4f40d41](https://www.github.com/koesterlab/datavzrd/commit/4f40d413fb031d413efd5b9845baeed3db5aa6e1))

### [1.14.3](https://www.github.com/koesterlab/datavzrd/compare/v1.14.2...v1.14.3) (2022-05-18)


### Bug Fixes

* Modify table header height to new brush filters ([25a98f4](https://www.github.com/koesterlab/datavzrd/commit/25a98f47be036451e337ac79dd9c8981dce3b52b))

### [1.14.2](https://www.github.com/koesterlab/datavzrd/compare/v1.14.1...v1.14.2) (2022-05-16)


### Bug Fixes

* Include aux domains in filter brush domain ([#126](https://www.github.com/koesterlab/datavzrd/issues/126)) ([4157457](https://www.github.com/koesterlab/datavzrd/commit/4157457143a593a224761320c01058a76797d280))
* Include heatmap domains for filter brushes ([#124](https://www.github.com/koesterlab/datavzrd/issues/124)) ([2503b30](https://www.github.com/koesterlab/datavzrd/commit/2503b30855dbef6cf9244d3687bcd3f8b5c2e5e4))

### [1.14.1](https://www.github.com/koesterlab/datavzrd/compare/v1.14.0...v1.14.1) (2022-05-11)


### Bug Fixes

* Fix clear filter button ([91d3ab2](https://www.github.com/koesterlab/datavzrd/commit/91d3ab2607dbd4dab9fb1f02080b3fc355b6fcda))

## [1.14.0](https://www.github.com/koesterlab/datavzrd/compare/v1.13.3...v1.14.0) (2022-05-11)


### Features

* Add clear filter button ([4c1d977](https://www.github.com/koesterlab/datavzrd/commit/4c1d9772e38ee706d6f1f4dc3caac81cbf5fd2ca))


### Bug Fixes

* Align headers and filter brushes ([45ecb72](https://www.github.com/koesterlab/datavzrd/commit/45ecb722b7eb53303340286a45057020e61ac575))
* Use derive for default implementation of AuxDomainColumns ([#120](https://www.github.com/koesterlab/datavzrd/issues/120)) ([3c546e0](https://www.github.com/koesterlab/datavzrd/commit/3c546e0a54e932aacf8f323c84b6ae3848fd8730))
* Use integers for filter brushes if possible ([24fe4b5](https://www.github.com/koesterlab/datavzrd/commit/24fe4b529fc38ad4321c9c0b9436a819ec94ea1c))
* Use tick domain for filter brush if present ([#119](https://www.github.com/koesterlab/datavzrd/issues/119)) ([b4c743e](https://www.github.com/koesterlab/datavzrd/commit/b4c743e37115c6ece694b7b1e475b69ebb41a26c))

### [1.13.3](https://www.github.com/koesterlab/datavzrd/compare/v1.13.2...v1.13.3) (2022-05-11)


### Bug Fixes

* Limit maximum characters in axis labels for brush filters ([#117](https://www.github.com/koesterlab/datavzrd/issues/117)) ([504fc75](https://www.github.com/koesterlab/datavzrd/commit/504fc75ea992404f64ee286818dca6993684ca7b))

### [1.13.2](https://www.github.com/koesterlab/datavzrd/compare/v1.13.1...v1.13.2) (2022-05-10)


### Bug Fixes

* Fix brush filter for columns including whitespaces ([#115](https://www.github.com/koesterlab/datavzrd/issues/115)) ([3cb2d23](https://www.github.com/koesterlab/datavzrd/commit/3cb2d23bed58b3cff21b088ffb4b092bfcbd4f97))

### [1.13.1](https://www.github.com/koesterlab/datavzrd/compare/v1.13.0...v1.13.1) (2022-05-10)


### Bug Fixes

* Remove debug statement ([9e3790b](https://www.github.com/koesterlab/datavzrd/commit/9e3790ba9f509c71f6e752097b66919d8f47126f))
* Show error messages from config validation properly ([#113](https://www.github.com/koesterlab/datavzrd/issues/113)) ([11ca681](https://www.github.com/koesterlab/datavzrd/commit/11ca681d33621c76eafc675d933d6729e91a69d5))

## [1.13.0](https://www.github.com/koesterlab/datavzrd/compare/v1.12.0...v1.13.0) (2022-05-09)


### Features

* Allow usage of regexes for aux-domain-columns ([#111](https://www.github.com/koesterlab/datavzrd/issues/111)) ([dc54c85](https://www.github.com/koesterlab/datavzrd/commit/dc54c850fadd09f25295be504b83852b7e74b173))
* Validate given default-view ([#110](https://www.github.com/koesterlab/datavzrd/issues/110)) ([fc52714](https://www.github.com/koesterlab/datavzrd/commit/fc5271402d887b3b66635ccb8c0fe7d33fbb491c))

## [1.12.0](https://www.github.com/koesterlab/datavzrd/compare/v1.11.1...v1.12.0) (2022-05-09)


### Features

* New keyword aux-domain-columns ([#108](https://www.github.com/koesterlab/datavzrd/issues/108)) ([086f91b](https://www.github.com/koesterlab/datavzrd/commit/086f91b54b454c9899c7e113a23ba4fa1b6e5ef4))

### [1.11.1](https://www.github.com/koesterlab/datavzrd/compare/v1.11.0...v1.11.1) (2022-05-05)


### Bug Fixes

* Remove linkouts from table if non-existent ([#106](https://www.github.com/koesterlab/datavzrd/issues/106)) ([9430a78](https://www.github.com/koesterlab/datavzrd/commit/9430a786e7114bda0f997fca8ede42896dee0eaa))

## [1.11.0](https://www.github.com/koesterlab/datavzrd/compare/v1.10.3...v1.11.0) (2022-05-05)


### Features

* Add brush filter for numeric columns ([#103](https://www.github.com/koesterlab/datavzrd/issues/103)) ([6f97429](https://www.github.com/koesterlab/datavzrd/commit/6f9742961cc9123e5ee26ab32d85cee02055f24a))

### [1.10.3](https://www.github.com/koesterlab/datavzrd/compare/v1.10.2...v1.10.3) (2022-04-29)


### Bug Fixes

* Activate popovers after page change ([6319230](https://www.github.com/koesterlab/datavzrd/commit/6319230655b8462e897bb0226724868fbfa3cf6c))

### [1.10.2](https://www.github.com/koesterlab/datavzrd/compare/v1.10.1...v1.10.2) (2022-04-29)


### Bug Fixes

* Fix breaking interaction between formatting urls and filtering data ([02e3e5e](https://www.github.com/koesterlab/datavzrd/commit/02e3e5eb628c3e199a79ea5d2f64b12ef3f1fe1d))

### [1.10.1](https://www.github.com/koesterlab/datavzrd/compare/v1.10.0...v1.10.1) (2022-04-29)


### Bug Fixes

* Fix wrong url linking arguments for single page views ([4f14492](https://www.github.com/koesterlab/datavzrd/commit/4f144926c780ca417e875f55fc6bf0ad89b5446b))

## [1.10.0](https://www.github.com/koesterlab/datavzrd/compare/v1.9.0...v1.10.0) (2022-04-29)


### Features

* Allow missing values in other tables with keyword optional ([#98](https://www.github.com/koesterlab/datavzrd/issues/98)) ([b0c7920](https://www.github.com/koesterlab/datavzrd/commit/b0c79200dff3eeff92bd60c6b2f1b2becc971d39))
* Single page views for small tables ([#95](https://www.github.com/koesterlab/datavzrd/issues/95)) ([ecd7019](https://www.github.com/koesterlab/datavzrd/commit/ecd70198380e0b837632332fb75667b395f76f6c))

## [1.9.0](https://www.github.com/koesterlab/datavzrd/compare/v1.8.0...v1.9.0) (2022-04-13)


### Features

* Allow combining ellipsis with heatmap ([#93](https://www.github.com/koesterlab/datavzrd/issues/93)) ([6a7d8a1](https://www.github.com/koesterlab/datavzrd/commit/6a7d8a1f2ecdcbd27bd4a7f3959a611d445c0142))

## [1.8.0](https://www.github.com/koesterlab/datavzrd/compare/v1.7.0...v1.8.0) (2022-04-06)


### Features

* Remove pin-columns keyword ([#91](https://www.github.com/koesterlab/datavzrd/issues/91)) ([55aa0f5](https://www.github.com/koesterlab/datavzrd/commit/55aa0f5a0e860874c9281b13f8417da255777e4e))


### Bug Fixes

* fixed linkout button rendering bug ([933dd34](https://www.github.com/koesterlab/datavzrd/commit/933dd34fc2572ade9536b327a121de8b2063be0e))
* tune link button visuals ([becea59](https://www.github.com/koesterlab/datavzrd/commit/becea59de5f915de570daff68aaf47f3212610fc))

## [1.7.0](https://www.github.com/koesterlab/datavzrd/compare/v1.6.0...v1.7.0) (2022-04-06)


### Features

* Style table ([#88](https://www.github.com/koesterlab/datavzrd/issues/88)) ([bffa4a3](https://www.github.com/koesterlab/datavzrd/commit/bffa4a36b4387fa023d00f4d4b952dfc6d5f8f8d))
* Validate linkouts ([#87](https://www.github.com/koesterlab/datavzrd/issues/87)) ([63a8494](https://www.github.com/koesterlab/datavzrd/commit/63a84945a84a724e3d8bd6cb46a52873c78cffb2))

## [1.6.0](https://www.github.com/koesterlab/datavzrd/compare/v1.5.0...v1.6.0) (2022-04-06)


### Features

* Add config validation ([#80](https://www.github.com/koesterlab/datavzrd/issues/80)) ([fd094a3](https://www.github.com/koesterlab/datavzrd/commit/fd094a366d31f55327de6a5a7d8e7cc4c020c5d3))
* Add new keyword hidden ([#83](https://www.github.com/koesterlab/datavzrd/issues/83)) ([1e93444](https://www.github.com/koesterlab/datavzrd/commit/1e934442fb8de432e742d6b8bd5185b4daaab3c5))
* Resize linkout buttons ([#85](https://www.github.com/koesterlab/datavzrd/issues/85)) ([db89115](https://www.github.com/koesterlab/datavzrd/commit/db89115597d94299f5048f6d68a8c05bd06dc637))
* Resize tick plots ([#84](https://www.github.com/koesterlab/datavzrd/issues/84)) ([700c0b7](https://www.github.com/koesterlab/datavzrd/commit/700c0b7b5fb0c3985fa0ba781850fe271044d89c))
* Validate plot scale types ([#86](https://www.github.com/koesterlab/datavzrd/issues/86)) ([4d79364](https://www.github.com/koesterlab/datavzrd/commit/4d79364b186080af6d8c4de30532a1055ff2ce03))

## [1.5.0](https://www.github.com/koesterlab/datavzrd/compare/v1.4.1...v1.5.0) (2022-04-04)


### Features

* Add ellipsis keyword ([#78](https://www.github.com/koesterlab/datavzrd/issues/78)) ([1b5757e](https://www.github.com/koesterlab/datavzrd/commit/1b5757ec9726608b08c4496084136a3d482da258))

### [1.4.1](https://www.github.com/koesterlab/datavzrd/compare/v1.4.0...v1.4.1) (2022-03-29)


### Bug Fixes

* Do not show empty tick plots ([#76](https://www.github.com/koesterlab/datavzrd/issues/76)) ([85d2721](https://www.github.com/koesterlab/datavzrd/commit/85d27219986741575f02b01ad8f998977a4455a2))

## [1.4.0](https://www.github.com/koesterlab/datavzrd/compare/v1.3.1...v1.4.0) (2022-03-29)


### Features

* Add default-view keyword ([#73](https://www.github.com/koesterlab/datavzrd/issues/73)) ([8ae2bc6](https://www.github.com/koesterlab/datavzrd/commit/8ae2bc6dc1fbc9aab372a69256ae6e80a4dce8b9))
* Remove hovering from table ([#75](https://www.github.com/koesterlab/datavzrd/issues/75)) ([224cfd0](https://www.github.com/koesterlab/datavzrd/commit/224cfd067ee3f1844069798ed2e3fc099c883a0d))

### [1.3.1](https://www.github.com/koesterlab/datavzrd/compare/v1.3.0...v1.3.1) (2022-03-26)


### Bug Fixes

* Missing columns when in detail mode for link-url ([#71](https://www.github.com/koesterlab/datavzrd/issues/71)) ([24223c5](https://www.github.com/koesterlab/datavzrd/commit/24223c553a5346b2caa7ab84c04662478e1e9df8))
* Show custom plots in detail view ([#70](https://www.github.com/koesterlab/datavzrd/issues/70)) ([e8c5075](https://www.github.com/koesterlab/datavzrd/commit/e8c50750c0aae6160a31fdc59a0a5e65d286588a))

## [1.3.0](https://www.github.com/koesterlab/datavzrd/compare/v1.2.2...v1.3.0) (2022-03-25)


### Features

* support for regular expressions to match column names ([#65](https://www.github.com/koesterlab/datavzrd/issues/65)) ([542fe4a](https://www.github.com/koesterlab/datavzrd/commit/542fe4a7dcf48a33496abf970eda72d11641febe))


### Bug Fixes

* Adjust header height to content ([8f7f5ba](https://www.github.com/koesterlab/datavzrd/commit/8f7f5ba20678e9183959defe891f6249af80e5c6))
* Highlight rows with border so it doesn't interfere with heatmaps ([#67](https://www.github.com/koesterlab/datavzrd/issues/67)) ([29e310c](https://www.github.com/koesterlab/datavzrd/commit/29e310ca3ae250ab628aea30313637beb9bd8fa4))
* Improve error message for missing columns without optional: true ([#63](https://www.github.com/koesterlab/datavzrd/issues/63)) ([3517b3e](https://www.github.com/koesterlab/datavzrd/commit/3517b3e3fde18f4418c8d3ab3ad5c3ef8bd92a1a))
* No linebreaks in numeric cells ([#62](https://www.github.com/koesterlab/datavzrd/issues/62)) ([3d59973](https://www.github.com/koesterlab/datavzrd/commit/3d59973f049f23c28353da05fa98ee0c67b072c9))
* Remove ellipsis from datavzrd ([#64](https://www.github.com/koesterlab/datavzrd/issues/64)) ([89916d1](https://www.github.com/koesterlab/datavzrd/commit/89916d128301b47bcc3fecbab47ce48c384c1329))

### [1.2.2](https://www.github.com/koesterlab/datavzrd/compare/v1.2.1...v1.2.2) (2022-03-23)


### Bug Fixes

* Adjust header height to content ([#59](https://www.github.com/koesterlab/datavzrd/issues/59)) ([d5307c1](https://www.github.com/koesterlab/datavzrd/commit/d5307c17d988cbc4839c0aefff0bf538f75612f4))

### [1.2.1](https://www.github.com/koesterlab/datavzrd/compare/v1.2.0...v1.2.1) (2022-03-22)


### Bug Fixes

* Do not require empty data for plots ([#56](https://www.github.com/koesterlab/datavzrd/issues/56)) ([e420a8a](https://www.github.com/koesterlab/datavzrd/commit/e420a8a96dd35a463064ce9067e575f665deb727))
* Fix empty files with linkouts ([#54](https://www.github.com/koesterlab/datavzrd/issues/54)) ([63b527a](https://www.github.com/koesterlab/datavzrd/commit/63b527ad4b6fed84293c028d9c77cf85f8e87580))
* Fix example config ([#55](https://www.github.com/koesterlab/datavzrd/issues/55)) ([2da1706](https://www.github.com/koesterlab/datavzrd/commit/2da1706738864b386fe07ffe93f0d024d8679d45))

## [1.2.0](https://www.github.com/koesterlab/datavzrd/compare/v1.1.0...v1.2.0) (2022-03-22)


### Features

* New keyword display-mode ([#51](https://www.github.com/koesterlab/datavzrd/issues/51)) ([cabba0e](https://www.github.com/koesterlab/datavzrd/commit/cabba0e1ff68e9b9cdef92b6ad85d73824fa90a6))


### Performance Improvements

* Render plots via javascript ([#53](https://www.github.com/koesterlab/datavzrd/issues/53)) ([e87fe98](https://www.github.com/koesterlab/datavzrd/commit/e87fe9829b7bd8342f9006e9e9bdc19d0d03df8d))

## [1.1.0](https://www.github.com/koesterlab/datavzrd/compare/v1.0.2...v1.1.0) (2022-03-16)


### ⚠ BREAKING CHANGES

* Refactor item to view (#46)

### Features

* Add domain keyword for ticks and heatmap ([#41](https://www.github.com/koesterlab/datavzrd/issues/41)) ([843b7b5](https://www.github.com/koesterlab/datavzrd/commit/843b7b5b7b43c625341d826688c51856372438fa))
* Add optional keyword for render-table ([#43](https://www.github.com/koesterlab/datavzrd/issues/43)) ([6d245d1](https://www.github.com/koesterlab/datavzrd/commit/6d245d1436423f7e877e62d3140084cbe3906835))
* Make entire row available to link-to-url ([#44](https://www.github.com/koesterlab/datavzrd/issues/44)) ([2f1e87f](https://www.github.com/koesterlab/datavzrd/commit/2f1e87fcac736c5ee9af0af38947473497adc632))
* New keyword spec-path ([#48](https://www.github.com/koesterlab/datavzrd/issues/48)) ([726868d](https://www.github.com/koesterlab/datavzrd/commit/726868df47fc279f07bc4b0bd2b6cdec532b95ce))


### Bug Fixes

* Fix broken plots for headers with whitespaces ([#40](https://www.github.com/koesterlab/datavzrd/issues/40)) ([7bb9b59](https://www.github.com/koesterlab/datavzrd/commit/7bb9b596e49a671071bb2460d80bd3815c049585))


### Code Refactoring

* Refactor item to view ([#46](https://www.github.com/koesterlab/datavzrd/issues/46)) ([1d86341](https://www.github.com/koesterlab/datavzrd/commit/1d86341f0564e5350b05cfd9f30c6eff70524aed))


### Miscellaneous Chores

* release 1.1.0 ([9c111f3](https://www.github.com/koesterlab/datavzrd/commit/9c111f369da24073c47466020e38e18f5bda8b83))

### [1.0.2](https://www.github.com/koesterlab/datavzrd/compare/v1.0.1...v1.0.2) (2022-03-10)


### Bug Fixes

* Fix custom plots ([075688a](https://www.github.com/koesterlab/datavzrd/commit/075688a4db07a929fc88928e422be2d34e8b33bc))

### [1.0.1](https://www.github.com/koesterlab/datavzrd/compare/v1.0.0...v1.0.1) (2022-03-09)


### Bug Fixes

* Fix example config ([d280358](https://www.github.com/koesterlab/datavzrd/commit/d280358dc94d0048a2f5ea216007da9695d99bad))
* No error for empty csv files ([#37](https://www.github.com/koesterlab/datavzrd/issues/37)) ([ce6ea18](https://www.github.com/koesterlab/datavzrd/commit/ce6ea187a6be70634c20ffb3a9d27761153b2054))
* use smaller font sizes and less padding ([#34](https://www.github.com/koesterlab/datavzrd/issues/34)) ([7f17009](https://www.github.com/koesterlab/datavzrd/commit/7f170099f3a50b230e21d44d991ecc341559acf7))

## [1.0.0](https://www.github.com/koesterlab/datavzrd/compare/v0.3.0...v1.0.0) (2022-02-21)


### ⚠ BREAKING CHANGES

* Rename schema to spec and scheme to color-scheme (#31)

### Code Refactoring

* Rename schema to spec and scheme to color-scheme ([#31](https://www.github.com/koesterlab/datavzrd/issues/31)) ([b9fca5f](https://www.github.com/koesterlab/datavzrd/commit/b9fca5f2cb6b145b55527bef2eed95c1359ef467))

## [0.3.0](https://www.github.com/koesterlab/datavzrd/compare/v0.2.0...v0.3.0) (2022-02-18)


### Features

* Allow user to use width: container in vega-lite specs ([#30](https://www.github.com/koesterlab/datavzrd/issues/30)) ([c65693b](https://www.github.com/koesterlab/datavzrd/commit/c65693b12c51dcb9d63466172776d2348c4ecabd))
* Create output directory if it does not exist ([#27](https://www.github.com/koesterlab/datavzrd/issues/27)) ([08eafbe](https://www.github.com/koesterlab/datavzrd/commit/08eafbe671c78ee7b88413194b2f8e2982b696d9))


### Bug Fixes

* Minor cosmetic changes ([#29](https://www.github.com/koesterlab/datavzrd/issues/29)) ([e813018](https://www.github.com/koesterlab/datavzrd/commit/e813018a09cc45375109ce78f1fbe6b54879c435))

## [0.2.0](https://www.github.com/koesterlab/datavzrd/compare/v0.1.2...v0.2.0) (2022-02-16)


### Features

* Add example report ([#21](https://www.github.com/koesterlab/datavzrd/issues/21)) ([4e266a0](https://www.github.com/koesterlab/datavzrd/commit/4e266a09f3bfa0250604ca67e8531022a8ac8ced))
* Show proper error message for non existing output directory ([#26](https://www.github.com/koesterlab/datavzrd/issues/26)) ([008524f](https://www.github.com/koesterlab/datavzrd/commit/008524f2748fe37cece68fe65700e2deda13bcb2))
* Show proper error message for wrong file paths ([#25](https://www.github.com/koesterlab/datavzrd/issues/25)) ([c0e7539](https://www.github.com/koesterlab/datavzrd/commit/c0e75396cfa08e9c9745b79acdaf5a618632d318))


### Bug Fixes

* Complete error message for wrong config file path ([#24](https://www.github.com/koesterlab/datavzrd/issues/24)) ([b0dc4aa](https://www.github.com/koesterlab/datavzrd/commit/b0dc4aa8b568a555a70e2b48e9bf57da4c1149c8))

### [0.1.2](https://www.github.com/koesterlab/datavzrd/compare/v0.1.1...v0.1.2) (2022-02-15)


### Bug Fixes

* add missing license ([a0a3473](https://www.github.com/koesterlab/datavzrd/commit/a0a34735ca044033f42b72b7cbe975ea9e1357e9))
* Display correct column on missing value ([#19](https://www.github.com/koesterlab/datavzrd/issues/19)) ([bacbe5b](https://www.github.com/koesterlab/datavzrd/commit/bacbe5b8819b54990a4243fe3b24342ee581f870))

### [0.1.1](https://www.github.com/koesterlab/datavzrd/compare/v0.1.0...v0.1.1) (2022-02-15)


### Bug Fixes

* updated release process ([e8463f7](https://www.github.com/koesterlab/datavzrd/commit/e8463f7db8d946898a36f5d7001984515322ad1c))

## 0.1.0 (2022-02-15)


### Features

* Add heatmap keyword ([#12](https://www.github.com/koesterlab/datavzrd/issues/12)) ([d8e3582](https://www.github.com/koesterlab/datavzrd/commit/d8e35822b4d63a78b81a5e1e8344d0259006fcf6))
* add infrastructure for column index and row address ([#1](https://www.github.com/koesterlab/datavzrd/issues/1)) ([7df380c](https://www.github.com/koesterlab/datavzrd/commit/7df380c11f07bf48b199de5c67448ae053435d54))
* Add optional description for tables ([#8](https://www.github.com/koesterlab/datavzrd/issues/8)) ([3a6dcf6](https://www.github.com/koesterlab/datavzrd/commit/3a6dcf6f00979bdd771cb11b68ef450b7bd169c9))
* Add optional report name ([#15](https://www.github.com/koesterlab/datavzrd/issues/15)) ([aa2713a](https://www.github.com/koesterlab/datavzrd/commit/aa2713a7c9266dadd91ced8f8e8346990ad57cb1))
* Add pin-columns keyword ([#16](https://www.github.com/koesterlab/datavzrd/issues/16)) ([8869e57](https://www.github.com/koesterlab/datavzrd/commit/8869e57625df8bcc4c64504568a545da69dee155))
* Add tick plots ([#10](https://www.github.com/koesterlab/datavzrd/issues/10)) ([4b87407](https://www.github.com/koesterlab/datavzrd/commit/4b874079045919379175b36a489093d4fa2ec6e1))
* Add vega-controls option ([#11](https://www.github.com/koesterlab/datavzrd/issues/11)) ([9adeebb](https://www.github.com/koesterlab/datavzrd/commit/9adeebb108060cc1c876cae3f1b59f174ef605c9))
* Allow multiple header rows ([#6](https://www.github.com/koesterlab/datavzrd/issues/6)) ([79b7e38](https://www.github.com/koesterlab/datavzrd/commit/79b7e38a8b1d8e2871674947d0e45bd20b3791e2))
* Autofocus input in search dialog ([#14](https://www.github.com/koesterlab/datavzrd/issues/14)) ([9cf8a66](https://www.github.com/koesterlab/datavzrd/commit/9cf8a661057a667b4f3e235b4fd264ea2164e818))
* Don't show unreasonable plots ([#7](https://www.github.com/koesterlab/datavzrd/issues/7)) ([983d333](https://www.github.com/koesterlab/datavzrd/commit/983d3332cd751316b9828ef36bbce87b19e62a29))
* Let user access columns in config via index ([c9885b5](https://www.github.com/koesterlab/datavzrd/commit/c9885b5572e1c56a00086837f2b2106134907c93))
* Restructure config and add plot items ([#13](https://www.github.com/koesterlab/datavzrd/issues/13)) ([a3fe4c5](https://www.github.com/koesterlab/datavzrd/commit/a3fe4c557e0c536db282f4516956b5c573eb9e91))
* Support custom plots ([#9](https://www.github.com/koesterlab/datavzrd/issues/9)) ([7a57824](https://www.github.com/koesterlab/datavzrd/commit/7a5782484cd470b78ced9529bfac959db7252c21))
