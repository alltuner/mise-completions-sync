# Changelog

## [0.5.31](https://github.com/alltuner/mise-completions-sync/compare/v0.5.30...v0.5.31) (2027-01-02)


### Miscellaneous Chores

* **deps:** update rust crate thiserror to v2.0.30 ([#261](https://github.com/alltuner/mise-completions-sync/issues/261)) ([1735029](https://github.com/alltuner/mise-completions-sync/commit/17350296458274869aa532453e8d9db9d6959c58))
* **deps:** update rust crate thiserror to v2.0.31 ([#262](https://github.com/alltuner/mise-completions-sync/issues/262)) ([a89eead](https://github.com/alltuner/mise-completions-sync/commit/a89eead5642a7f0d2e8a672606978ef41096979e))
* **deps:** update rust crate thiserror to v2.0.32 ([#263](https://github.com/alltuner/mise-completions-sync/issues/263)) ([837ff7e](https://github.com/alltuner/mise-completions-sync/commit/837ff7e0998525ec9fee742d751fa4a34536e367))


### Documentation Updates

* mise 2026.12.22 completes bun, just, zoxide and more by shorthand ([#264](https://github.com/alltuner/mise-completions-sync/issues/264)) ([a079ca4](https://github.com/alltuner/mise-completions-sync/commit/a079ca49fc9e14118b150142965a0502f57ff7ca))
* open 0.5.30 on the changelog page with a short text ([#259](https://github.com/alltuner/mise-completions-sync/issues/259)) ([2933d00](https://github.com/alltuner/mise-completions-sync/commit/2933d00d649dabac6e30c86f0e4e5a45c0f31f5a))

## [0.5.30](https://github.com/alltuner/mise-completions-sync/compare/v0.5.29...v0.5.30) (2026-12-31)


### Bug Fixes

* **zsh:** call completers that source-style scripts only register ([#255](https://github.com/alltuner/mise-completions-sync/issues/255)) ([edd3049](https://github.com/alltuner/mise-completions-sync/commit/edd3049e242f931e903f12eb7e1a68647a6ae61a))


### Miscellaneous Chores

* **deps:** update rust dependencies ([#258](https://github.com/alltuner/mise-completions-sync/issues/258)) ([47912a0](https://github.com/alltuner/mise-completions-sync/commit/47912a0d7216b2a350b0bd2b07b8dc3e8d77bf73))

## [0.5.29](https://github.com/alltuner/mise-completions-sync/compare/v0.5.28...v0.5.29) (2026-12-29)


### CI/CD Changes

* find the Mac build run with the shared alltuner/.github workflow ([#254](https://github.com/alltuner/mise-completions-sync/issues/254)) ([a31026c](https://github.com/alltuner/mise-completions-sync/commit/a31026c40d399613ae477791a647fd1f4853804d))
* keep the macOS build artifact for 90 days ([#252](https://github.com/alltuner/mise-completions-sync/issues/252)) ([a259d04](https://github.com/alltuner/mise-completions-sync/commit/a259d04cae33275d88177ab2fcb3cd80619dbdb3))

## [0.5.28](https://github.com/alltuner/mise-completions-sync/compare/v0.5.27...v0.5.28) (2026-12-29)


### CI/CD Changes

* build the Linux release binaries without a Rust cache ([#250](https://github.com/alltuner/mise-completions-sync/issues/250)) ([b59f3f7](https://github.com/alltuner/mise-completions-sync/commit/b59f3f7e27653accfc3b523c4bbe0024eed240db))
* build the macOS release archives on the Mac VMs ([#249](https://github.com/alltuner/mise-completions-sync/issues/249)) ([409994d](https://github.com/alltuner/mise-completions-sync/commit/409994d20164483d583ac9b4d29e1858c42fc3e2))
* build the macOS release binaries on macos-15 ([#246](https://github.com/alltuner/mise-completions-sync/issues/246)) ([6050866](https://github.com/alltuner/mise-completions-sync/commit/6050866dfd91634ffebeb806909b3786f70ef51a))

## [0.5.27](https://github.com/alltuner/mise-completions-sync/compare/v0.5.26...v0.5.27) (2026-12-28)


### Documentation Updates

* link the move guide from the landing page and the FAQ ([#244](https://github.com/alltuner/mise-completions-sync/issues/244)) ([7fc02b8](https://github.com/alltuner/mise-completions-sync/commit/7fc02b8ce07664c88e2e8169fdd557dbbfea6cd5))
* open 0.5.26 on the changelog page ([#242](https://github.com/alltuner/mise-completions-sync/issues/242)) ([f3461ce](https://github.com/alltuner/mise-completions-sync/commit/f3461ce88e4e4025ea0fccef24bf5e0686447fd6))


### CI/CD Changes

* build both macOS targets in one release job ([#245](https://github.com/alltuner/mise-completions-sync/issues/245)) ([38e61a6](https://github.com/alltuner/mise-completions-sync/commit/38e61a647889514b34d366ce93c3f1fed1a5e2e3))

## [0.5.26](https://github.com/alltuner/mise-completions-sync/compare/v0.5.25...v0.5.26) (2026-12-28)


### Features

* export env and bundled-file entries, and a guide to move to mise's completions ([#240](https://github.com/alltuner/mise-completions-sync/issues/240)) ([227442d](https://github.com/alltuner/mise-completions-sync/commit/227442da0c84b7d4cee10024131234262929a0ff))

## [0.5.25](https://github.com/alltuner/mise-completions-sync/compare/v0.5.24...v0.5.25) (2026-12-28)


### Bug Fixes

* call mise ls with --no-global for --local, since mise removes --local ([#239](https://github.com/alltuner/mise-completions-sync/issues/239)) ([0d20e89](https://github.com/alltuner/mise-completions-sync/commit/0d20e8962b351af2883a4438a278527769a2803d))
* print the list command's tools sorted by name ([#238](https://github.com/alltuner/mise-completions-sync/issues/238)) ([607c9e4](https://github.com/alltuner/mise-completions-sync/commit/607c9e42145f5a293f5d56daeec55e77b907cff5))


### Miscellaneous Chores

* **deps:** update actions/create-github-app-token action to v3.5.0 ([#232](https://github.com/alltuner/mise-completions-sync/issues/232)) ([e0b4193](https://github.com/alltuner/mise-completions-sync/commit/e0b4193f5c21d9c2d369769e3f4cd05857972769))
* **deps:** update rust crate thiserror to v2.0.22 ([#234](https://github.com/alltuner/mise-completions-sync/issues/234)) ([bcf5a0c](https://github.com/alltuner/mise-completions-sync/commit/bcf5a0ca1dab5f2706b2e4e01136a9f188d871a1))
* **deps:** update rust crate thiserror to v2.0.23 ([#235](https://github.com/alltuner/mise-completions-sync/issues/235)) ([9e55041](https://github.com/alltuner/mise-completions-sync/commit/9e55041e55fdd56845e89a980011595c645622cf))
* **deps:** update rust crate thiserror to v2.0.24 ([#236](https://github.com/alltuner/mise-completions-sync/issues/236)) ([3ebc2ad](https://github.com/alltuner/mise-completions-sync/commit/3ebc2adde4c459c0511d297ac59250c40e218529))
* **deps:** update rust crate thiserror to v2.0.27 ([#237](https://github.com/alltuner/mise-completions-sync/issues/237)) ([9099ab2](https://github.com/alltuner/mise-completions-sync/commit/9099ab2baf3233e49b660fd3aa597f593127d0b7))


### Documentation Updates

* keep the README logo readable on white pages in dark mode ([#231](https://github.com/alltuner/mise-completions-sync/issues/231)) ([336018d](https://github.com/alltuner/mise-completions-sync/commit/336018df96b4251728237942444ea3dead0569bf))
* use docs kit 0.5.6 ([#228](https://github.com/alltuner/mise-completions-sync/issues/228)) ([4aa8d2b](https://github.com/alltuner/mise-completions-sync/commit/4aa8d2bcaa2b0d246c2cea4fbe411353ba48fbb0))
* use docs kit 0.5.7, with security headers ([#229](https://github.com/alltuner/mise-completions-sync/issues/229)) ([b1b0c28](https://github.com/alltuner/mise-completions-sync/commit/b1b0c2875a3bb2b6f6b55f489e4d41bf3d9c506a))
* use docs kit 0.6.0, with the version line and a readable changelog ([#230](https://github.com/alltuner/mise-completions-sync/issues/230)) ([6a0451d](https://github.com/alltuner/mise-completions-sync/commit/6a0451dbd11e7a749af420d6338ed372d1137711))


### CI/CD Changes

* point the Homebrew formula homepage at the project site ([#226](https://github.com/alltuner/mise-completions-sync/issues/226)) ([de36a20](https://github.com/alltuner/mise-completions-sync/commit/de36a205fb256156ec2d8f6b4a776e6e96654f9c))


### Build System

* deploy the docs site with cf instead of wrangler ([#233](https://github.com/alltuner/mise-completions-sync/issues/233)) ([c8b2681](https://github.com/alltuner/mise-completions-sync/commit/c8b2681cc218ace24ab97b76ed55378ecc0c0a72))

## [0.5.24](https://github.com/alltuner/mise-completions-sync/compare/v0.5.23...v0.5.24) (2026-12-15)


### Features

* add export --mise-config ([#224](https://github.com/alltuner/mise-completions-sync/issues/224)) ([9dc4336](https://github.com/alltuner/mise-completions-sync/commit/9dc43361c7eff1381cee6cb254363865270447cb))


### Documentation Updates

* use docs kit 0.3.0 ([#215](https://github.com/alltuner/mise-completions-sync/issues/215)) ([6cc2b77](https://github.com/alltuner/mise-completions-sync/commit/6cc2b77994fb10b7690f6ba1ec862dfd92770bf9))
* use docs kit 0.4.2 ([#217](https://github.com/alltuner/mise-completions-sync/issues/217)) ([ffbdc95](https://github.com/alltuner/mise-completions-sync/commit/ffbdc95d7170f2fae7e5b3aa7048119825e2105e))
* use docs kit 0.5.0 ([#218](https://github.com/alltuner/mise-completions-sync/issues/218)) ([ece0782](https://github.com/alltuner/mise-completions-sync/commit/ece07826feb172e6dfabdbce5950fc1617ce39d1))
* use docs kit 0.5.1 and build from a full clone ([#219](https://github.com/alltuner/mise-completions-sync/issues/219)) ([364f07c](https://github.com/alltuner/mise-completions-sync/commit/364f07c5f77c21bdbbce8d2ba9fd1aa062c57c36))
* use docs kit 0.5.2 ([#220](https://github.com/alltuner/mise-completions-sync/issues/220)) ([c18aa4f](https://github.com/alltuner/mise-completions-sync/commit/c18aa4f3a29a6a7034afd9ce96056583111e4564))
* use docs kit 0.5.3 ([#221](https://github.com/alltuner/mise-completions-sync/issues/221)) ([621c57d](https://github.com/alltuner/mise-completions-sync/commit/621c57d66bf67ed2dd84732cd2d65a19a075011a))
* use docs kit 0.5.4 ([#222](https://github.com/alltuner/mise-completions-sync/issues/222)) ([3391103](https://github.com/alltuner/mise-completions-sync/commit/3391103237c51907dc6c4148d0190d0a4a40b5da))
* use docs kit 0.5.5 ([#225](https://github.com/alltuner/mise-completions-sync/issues/225)) ([683e217](https://github.com/alltuner/mise-completions-sync/commit/683e217c35b23045ac291864abf336ec4559d960))


### CI/CD Changes

* read the release app key from the release environment ([#214](https://github.com/alltuner/mise-completions-sync/issues/214)) ([0242538](https://github.com/alltuner/mise-completions-sync/commit/024253859f52af0d230f7bf0d4d557ff79429449))

## [0.5.23](https://github.com/alltuner/mise-completions-sync/compare/v0.5.22...v0.5.23) (2026-12-14)


### Documentation Updates

* rebuild the site on the All Tuner docs kit ([#210](https://github.com/alltuner/mise-completions-sync/issues/210)) ([b883258](https://github.com/alltuner/mise-completions-sync/commit/b883258d865fd89f4b2a179d469c9b926d0137f3))

## [0.5.22](https://github.com/alltuner/mise-completions-sync/compare/v0.5.21...v0.5.22) (2026-12-14)


### Features

* **registry:** add stackit-cli ([#202](https://github.com/alltuner/mise-completions-sync/issues/202)) ([2b900d7](https://github.com/alltuner/mise-completions-sync/commit/2b900d77d974ad67d4515a3f800a8d8cab439df6))


### Miscellaneous Chores

* **deps:** update rust dependencies ([#199](https://github.com/alltuner/mise-completions-sync/issues/199)) ([ab090c9](https://github.com/alltuner/mise-completions-sync/commit/ab090c9eca438a1e613dc948ddcd58fc53d18bd5))


### Documentation Updates

* use the carved tool logo from brand.alltuner.com ([#205](https://github.com/alltuner/mise-completions-sync/issues/205)) ([4e7cfc6](https://github.com/alltuner/mise-completions-sync/commit/4e7cfc612dcc9956b307ec2b5ca7d666fce05f5d))
* use the mise-completions logo path ([#208](https://github.com/alltuner/mise-completions-sync/issues/208)) ([eb11f89](https://github.com/alltuner/mise-completions-sync/commit/eb11f89d5f08793def5bf6dec76229afd2573e43))


### CI/CD Changes

* declare GITHUB_TOKEN permissions per job ([#206](https://github.com/alltuner/mise-completions-sync/issues/206)) ([a81650b](https://github.com/alltuner/mise-completions-sync/commit/a81650bc54be66963ed8d44e156fb3bd415aea7c))
* publish checksums.txt with release binaries ([#200](https://github.com/alltuner/mise-completions-sync/issues/200)) ([d2ab855](https://github.com/alltuner/mise-completions-sync/commit/d2ab855a13b0cd8bdb12be274808025d0fb2cc49))
* run CI on release-please PRs ([#207](https://github.com/alltuner/mise-completions-sync/issues/207)) ([1b3917d](https://github.com/alltuner/mise-completions-sync/commit/1b3917df2857b5a143ab7a8656bf698b25ff04cc))
* run release-please with the release app token ([#209](https://github.com/alltuner/mise-completions-sync/issues/209)) ([1551ad1](https://github.com/alltuner/mise-completions-sync/commit/1551ad1eaaadfa3d903538b4b94b153334e36d2e))

## [0.5.21](https://github.com/alltuner/mise-completions-sync/compare/v0.5.20...v0.5.21) (2026-11-24)


### Features

* add --quiet flag to hide progress output ([#198](https://github.com/alltuner/mise-completions-sync/issues/198)) ([63c0e00](https://github.com/alltuner/mise-completions-sync/commit/63c0e000c69dfc7212c99158e70e3d8ba46fd918))


### Miscellaneous Chores

* **deps:** update rust dependencies ([#197](https://github.com/alltuner/mise-completions-sync/issues/197)) ([67b5086](https://github.com/alltuner/mise-completions-sync/commit/67b508636020e9401c88f03af700d7ab1f173154))


### CI/CD Changes

* build the docs with just site and deploy with Wrangler ([#195](https://github.com/alltuner/mise-completions-sync/issues/195)) ([f5d4ee5](https://github.com/alltuner/mise-completions-sync/commit/f5d4ee52212cd58da6667e2f3a112c5b32f5f188))

## [0.5.20](https://github.com/alltuner/mise-completions-sync/compare/v0.5.19...v0.5.20) (2026-10-26)


### Features

* add kubescape completions and pre-commit docs hook ([#190](https://github.com/alltuner/mise-completions-sync/issues/190)) ([646950c](https://github.com/alltuner/mise-completions-sync/commit/646950cee295b92a73143883261a9c940d290b07))
* **registry:** add herdr ([#188](https://github.com/alltuner/mise-completions-sync/issues/188)) ([e3e8e8b](https://github.com/alltuner/mise-completions-sync/commit/e3e8e8bf5ad43f7a563fa4ce5bb053b83af08755))


### Bug Fixes

* use OpenCode v2 completion flag ([#194](https://github.com/alltuner/mise-completions-sync/issues/194)) ([e1af692](https://github.com/alltuner/mise-completions-sync/commit/e1af69269c9826185655f6aa8f1bfa22ceff4d28))


### Miscellaneous Chores

* **deps:** update astral-sh/setup-uv action to v10.3.2 ([#191](https://github.com/alltuner/mise-completions-sync/issues/191)) ([1330381](https://github.com/alltuner/mise-completions-sync/commit/13303813640a700a9b572676e1b66b238f62505d))


### Documentation Updates

* link the sponsor page by its trailing-slash URL ([#192](https://github.com/alltuner/mise-completions-sync/issues/192)) ([f38252a](https://github.com/alltuner/mise-completions-sync/commit/f38252afd3f2fb305a4fc89b30435b9a1fc50e9f))

## [0.5.19](https://github.com/alltuner/mise-completions-sync/compare/v0.5.18...v0.5.19) (2026-10-13)


### Features

* **registry:** add tlrc ([#182](https://github.com/alltuner/mise-completions-sync/issues/182)) ([203709e](https://github.com/alltuner/mise-completions-sync/commit/203709e959ff20a30b3abca55c5b3a7b03345a53))
* **registry:** switch off a built-in entry with `tool = false` in the user registry ([#186](https://github.com/alltuner/mise-completions-sync/issues/186)) ([c02aee5](https://github.com/alltuner/mise-completions-sync/commit/c02aee59e8eeab5f3f9742690fdf963a166b5dc8))


### Bug Fixes

* **docs:** keep hand-curated cf and trash-cli metadata when regenerating tools.md ([#184](https://github.com/alltuner/mise-completions-sync/issues/184)) ([3926c12](https://github.com/alltuner/mise-completions-sync/commit/3926c127810c84781b5581da1cd89d9c3054ec7e))
* **registry:** repair opencode and docker, drop nix ([#185](https://github.com/alltuner/mise-completions-sync/issues/185)) ([fa5ce14](https://github.com/alltuner/mise-completions-sync/commit/fa5ce14cf227de022b2aca0252612e3bda4c8daa)), closes [#181](https://github.com/alltuner/mise-completions-sync/issues/181)


### Miscellaneous Chores

* **deps:** update astral-sh/setup-uv action to v10.3.0 ([#180](https://github.com/alltuner/mise-completions-sync/issues/180)) ([a383c3b](https://github.com/alltuner/mise-completions-sync/commit/a383c3b210398773f4e3a4a360513dbe6262f6ac))
* **deps:** update rust dependencies ([#179](https://github.com/alltuner/mise-completions-sync/issues/179)) ([0a167b7](https://github.com/alltuner/mise-completions-sync/commit/0a167b735475ef9d660361d43f00217e8191796a))


### Documentation Updates

* add docs-tools step ([#183](https://github.com/alltuner/mise-completions-sync/issues/183)) ([fc01c41](https://github.com/alltuner/mise-completions-sync/commit/fc01c41ee3a39c91ba982b50017b44c073a34979))

## [0.5.18](https://github.com/alltuner/mise-completions-sync/compare/v0.5.17...v0.5.18) (2026-10-05)


### Features

* **registry:** add cf (Cloudflare CLI) ([#176](https://github.com/alltuner/mise-completions-sync/issues/176)) ([14ac5ab](https://github.com/alltuner/mise-completions-sync/commit/14ac5abe1d0834f80e8fba596da2d2472d1b4a50)), closes [#175](https://github.com/alltuner/mise-completions-sync/issues/175)


### Bug Fixes

* **registry:** repair the entries the zsh #compdef audit flagged ([#177](https://github.com/alltuner/mise-completions-sync/issues/177)) ([fc56e8a](https://github.com/alltuner/mise-completions-sync/commit/fc56e8a6e05c9d7e8e9701a1e394d5917d03adea)), closes [#172](https://github.com/alltuner/mise-completions-sync/issues/172)


### Miscellaneous Chores

* **deps:** update jdx/mise-action action to v5 ([#173](https://github.com/alltuner/mise-completions-sync/issues/173)) ([deb3381](https://github.com/alltuner/mise-completions-sync/commit/deb338130cd24943147d41429b596c1a4e3deba7))


### CI/CD Changes

* **audit:** verify forgejo-cli and require zsh output to start with #compdef ([#170](https://github.com/alltuner/mise-completions-sync/issues/170)) ([947afa1](https://github.com/alltuner/mise-completions-sync/commit/947afa15b0a7cf121f68db30504a3cb493dc69af))

## [0.5.17](https://github.com/alltuner/mise-completions-sync/compare/v0.5.16...v0.5.17) (2026-09-28)


### Features

* **jj:** use dynamic completions ([#161](https://github.com/alltuner/mise-completions-sync/issues/161)) ([3955d91](https://github.com/alltuner/mise-completions-sync/commit/3955d914c780d117be29586ceb826b8576b1ef23))
* **registry:** add zoxide, zshellcheck ([#160](https://github.com/alltuner/mise-completions-sync/issues/160)) ([c539d70](https://github.com/alltuner/mise-completions-sync/commit/c539d7046ccf56009baeab273a23865a5fa5197f))
* sync companion commands when their provider is named ([#150](https://github.com/alltuner/mise-completions-sync/issues/150)) ([78b5ded](https://github.com/alltuner/mise-completions-sync/commit/78b5dedf98567d2b339c6354a14d6312b2936fd6))


### Bug Fixes

* read the custom registry from the same data directory on macOS ([#168](https://github.com/alltuner/mise-completions-sync/issues/168)) ([c407b75](https://github.com/alltuner/mise-completions-sync/commit/c407b7510771ab5d7937e7a5bcc5e75ad415a2f3)), closes [#165](https://github.com/alltuner/mise-completions-sync/issues/165)
* **registry:** drop tealdeer, whose completions are never installed ([#166](https://github.com/alltuner/mise-completions-sync/issues/166)) ([9eb3b0c](https://github.com/alltuner/mise-completions-sync/commit/9eb3b0ccc6d589b5fabac59c650126fed9035ddd))


### Miscellaneous Chores

* **deps:** update astral-sh/setup-uv action to v10.2.0 ([#163](https://github.com/alltuner/mise-completions-sync/issues/163)) ([5ddf62d](https://github.com/alltuner/mise-completions-sync/commit/5ddf62d0e28b87af3fb3e6e23b18157945c5599b))
* **deps:** update rust dependencies ([#162](https://github.com/alltuner/mise-completions-sync/issues/162)) ([6c42167](https://github.com/alltuner/mise-completions-sync/commit/6c421674306eaacfb9d0c7f60e14074e54f64a02))


### CI/CD Changes

* **audit:** install tools mise only knows under a backend prefix ([#169](https://github.com/alltuner/mise-completions-sync/issues/169)) ([62ce33b](https://github.com/alltuner/mise-completions-sync/commit/62ce33bc373b0e4ffba53fc4c47b7ddcd0818576))

## [0.5.16](https://github.com/alltuner/mise-completions-sync/compare/v0.5.15...v0.5.16) (2026-09-08)


### Features

* add nova completion ([#156](https://github.com/alltuner/mise-completions-sync/issues/156)) ([e92a7de](https://github.com/alltuner/mise-completions-sync/commit/e92a7debb42f8bc1850a62e613d33f366c8d3bf8))
* add tealdeer bundled completion support, and a `completion_name` override for tools whose binary differs from their mise name ([#151](https://github.com/alltuner/mise-completions-sync/issues/151)) ([99dfc54](https://github.com/alltuner/mise-completions-sync/commit/99dfc5496b084fbad8426a48157f965cc6f94c18))
* add trash-cli ([#146](https://github.com/alltuner/mise-completions-sync/issues/146)) ([a44c74e](https://github.com/alltuner/mise-completions-sync/commit/a44c74e023fe2ce7e1fec461d0c9e0efbe762fdd))
* **registry:** add forgejo-cli ([#118](https://github.com/alltuner/mise-completions-sync/issues/118)) ([fe4b967](https://github.com/alltuner/mise-completions-sync/commit/fe4b967264a5cc1581e831bd56a83f82c0b9c302))
* **registry:** add hubble ([#153](https://github.com/alltuner/mise-completions-sync/issues/153)) ([a2773e2](https://github.com/alltuner/mise-completions-sync/commit/a2773e22a32cfc3bedcd1b73a90bb31ac1a29e9c))
* **registry:** add yazi ([#147](https://github.com/alltuner/mise-completions-sync/issues/147)) ([9b2613b](https://github.com/alltuner/mise-completions-sync/commit/9b2613b0af88e36bbdd075d36326173d7dade11d))
* **site:** publish through the fleet's registry instead of GitHub Pages ([#154](https://github.com/alltuner/mise-completions-sync/issues/154)) ([acc4a1f](https://github.com/alltuner/mise-completions-sync/commit/acc4a1fca34ea2bf79b43c2d864d8f1e18b6dab1))


### Bug Fixes

* **deps:** update rust crate dirs to v7 ([#157](https://github.com/alltuner/mise-completions-sync/issues/157)) ([44eb67f](https://github.com/alltuner/mise-completions-sync/commit/44eb67fd79e4ae42fd39ed8ecc476cf578c04239))
* write completions under the command name, not the mise tool name ([#158](https://github.com/alltuner/mise-completions-sync/issues/158)) ([cfe8883](https://github.com/alltuner/mise-completions-sync/commit/cfe8883c959afe3c1d8026b74a2a6d9f2b605b1b))


### Miscellaneous Chores

* **deps:** update astral-sh/setup-uv action to v10 ([#152](https://github.com/alltuner/mise-completions-sync/issues/152)) ([d68ca2c](https://github.com/alltuner/mise-completions-sync/commit/d68ca2c156ef36fc090db98714d1d971589e8989))
* **deps:** update rust dependencies ([#149](https://github.com/alltuner/mise-completions-sync/issues/149)) ([fb05a2d](https://github.com/alltuner/mise-completions-sync/commit/fb05a2de919e8107a82eec1326f4819e46de4171))
* drop the GitHub Pages workflow ([#155](https://github.com/alltuner/mise-completions-sync/issues/155)) ([266b19c](https://github.com/alltuner/mise-completions-sync/commit/266b19c4a68a35a49e46e2a06f7ef4a396eb9ea4))


### Documentation Updates

* point at the canonical docs domain ([#143](https://github.com/alltuner/mise-completions-sync/issues/143)) ([f81c5c7](https://github.com/alltuner/mise-completions-sync/commit/f81c5c7870ff7d0e23a601c9331045f6dee90069))

## [0.5.15](https://github.com/alltuner/mise-completions-sync/compare/v0.5.14...v0.5.15) (2026-07-29)


### Features

* add 14 new tool patterns to registry ([#88](https://github.com/alltuner/mise-completions-sync/issues/88)) ([4ad153b](https://github.com/alltuner/mise-completions-sync/commit/4ad153be3517323ae79105c8ba8786f55a22925a))

## [0.5.14](https://github.com/alltuner/mise-completions-sync/compare/v0.5.13...v0.5.14) (2026-07-29)


### Features

* **registry:** merge a user registry over the built-in one ([#131](https://github.com/alltuner/mise-completions-sync/issues/131)) ([e62224f](https://github.com/alltuner/mise-completions-sync/commit/e62224faa159fcbcddd0f81fac5238babc442cf4))
* **registry:** support tools shipping completion files ([#136](https://github.com/alltuner/mise-completions-sync/issues/136)) ([d51283b](https://github.com/alltuner/mise-completions-sync/commit/d51283b822017141237bf0d0a70e8005f769b775)), closes [#101](https://github.com/alltuner/mise-completions-sync/issues/101)


### Bug Fixes

* **registry:** correct entries the audit found broken ([#141](https://github.com/alltuner/mise-completions-sync/issues/141)) ([07e7a55](https://github.com/alltuner/mise-completions-sync/commit/07e7a555b6f783cbe07218d596aae5e0f55af9e6))


### Documentation Updates

* describe bundled entries in the registry reference ([#139](https://github.com/alltuner/mise-completions-sync/issues/139)) ([3140829](https://github.com/alltuner/mise-completions-sync/commit/3140829f0551ba569ff207565258a9c0e812f39a))


### CI/CD Changes

* audit the whole registry on a schedule ([#138](https://github.com/alltuner/mise-completions-sync/issues/138)) ([087e01d](https://github.com/alltuner/mise-completions-sync/commit/087e01d990581180803761c801fa9226fe4230f3))

## [0.5.13](https://github.com/alltuner/mise-completions-sync/compare/v0.5.12...v0.5.13) (2026-07-29)


### Features

* **registry:** add uvx completions ([#132](https://github.com/alltuner/mise-completions-sync/issues/132)) ([c26e3a5](https://github.com/alltuner/mise-completions-sync/commit/c26e3a58776f927edeb72fd33f4593beacf17e73)), closes [#76](https://github.com/alltuner/mise-completions-sync/issues/76)


### Bug Fixes

* **registry:** correct mdbook and drop tools without completions ([#134](https://github.com/alltuner/mise-completions-sync/issues/134)) ([07ef18d](https://github.com/alltuner/mise-completions-sync/commit/07ef18d423cf1b515a52948b009b04a26cbe3269))


### CI/CD Changes

* publish to crates.io via OIDC trusted publishing ([#135](https://github.com/alltuner/mise-completions-sync/issues/135)) ([cdbb476](https://github.com/alltuner/mise-completions-sync/commit/cdbb47625ff9f44efd841b0c8b928ebc4d5bf9e8))

## [0.5.12](https://github.com/alltuner/mise-completions-sync/compare/v0.5.11...v0.5.12) (2026-07-28)


### Features

* add ipython, patool, ratarmount ([#108](https://github.com/alltuner/mise-completions-sync/issues/108)) ([5ceda4e](https://github.com/alltuner/mise-completions-sync/commit/5ceda4e331181202ae5f4e5d0a3f3f6d97332f45))
* **registry:** support companion binaries ([#119](https://github.com/alltuner/mise-completions-sync/issues/119)) ([663e8a1](https://github.com/alltuner/mise-completions-sync/commit/663e8a1bd83935a9b0a150df46615e58dde5e1e2))
* **sync-with-flags:** Allow flags --global --local --current ([#103](https://github.com/alltuner/mise-completions-sync/issues/103)) ([469e900](https://github.com/alltuner/mise-completions-sync/commit/469e90016ef60733ddb975aaab92ccf5bdc4a0b3))


### Code Refactoring

* **sync:** fail loudly on empty completion output ([#114](https://github.com/alltuner/mise-completions-sync/issues/114)) ([b663a7b](https://github.com/alltuner/mise-completions-sync/commit/b663a7b76b63183e4880ff31b34476eeedac2d4b))


### Miscellaneous Chores

* **deps:** update rust crate toml to v1.1.4 ([#128](https://github.com/alltuner/mise-completions-sync/issues/128)) ([04d81d2](https://github.com/alltuner/mise-completions-sync/commit/04d81d2c8d099fe8fd5ea81c02eadec2d3c2a76e))
* remove unused release-please config ([#129](https://github.com/alltuner/mise-completions-sync/issues/129)) ([7467e04](https://github.com/alltuner/mise-completions-sync/commit/7467e047aac6fc6da3f464c2b105d7e15e6a8120))

## [0.5.11](https://github.com/alltuner/mise-completions-sync/compare/v0.5.10...v0.5.11) (2026-07-28)


### Features

* add new tools to completion registry ([#112](https://github.com/alltuner/mise-completions-sync/issues/112)) ([4310554](https://github.com/alltuner/mise-completions-sync/commit/4310554dda76bdff5f1925835e34ff4e03b37635))
* add support for ast-grep ([#100](https://github.com/alltuner/mise-completions-sync/issues/100)) ([ed10974](https://github.com/alltuner/mise-completions-sync/commit/ed109741f3d855066dbe2172937d76f416601e25))
* **registry:** add requires for tools needing a helper binary ([#126](https://github.com/alltuner/mise-completions-sync/issues/126)) ([476e5e9](https://github.com/alltuner/mise-completions-sync/commit/476e5e90ebd78570e513a62e8ec9677311dfd9c4))


### Bug Fixes

* **registry:** correct xh completion command ([#113](https://github.com/alltuner/mise-completions-sync/issues/113)) ([38401b7](https://github.com/alltuner/mise-completions-sync/commit/38401b7cbc2fd11cf0914fbae76066c9bbfecd89))
* **registry:** generate fnox completions via usage ([#124](https://github.com/alltuner/mise-completions-sync/issues/124)) ([8c821b1](https://github.com/alltuner/mise-completions-sync/commit/8c821b1eed1c0436d1bb34bb55694ec796ff4477))
* **registry:** use right name for flux ([#121](https://github.com/alltuner/mise-completions-sync/issues/121)) ([4a0f671](https://github.com/alltuner/mise-completions-sync/commit/4a0f67177169d0ea6a8b2380c20b44c953c026f9))
* **sync:** report stderr from commands that succeed ([#127](https://github.com/alltuner/mise-completions-sync/issues/127)) ([1d6e7d7](https://github.com/alltuner/mise-completions-sync/commit/1d6e7d72b98593890099a16023583538ab677f70))


### Miscellaneous Chores

* **deps:** update actions/checkout action to v7 ([#110](https://github.com/alltuner/mise-completions-sync/issues/110)) ([4b58e6f](https://github.com/alltuner/mise-completions-sync/commit/4b58e6f06b3e030a1a285d7d946525f61927253f))
* **deps:** update astral-sh/setup-uv action to v9 ([#120](https://github.com/alltuner/mise-completions-sync/issues/120)) ([1c77676](https://github.com/alltuner/mise-completions-sync/commit/1c77676558a71a19584bb24e37d8ad126c2c602e))
* **deps:** update houseabsolute/actions-rust-cross action to v1.0.8 ([#111](https://github.com/alltuner/mise-completions-sync/issues/111)) ([b6cd8b0](https://github.com/alltuner/mise-completions-sync/commit/b6cd8b0b8e392091f85582e190ac038751a46bda))
* **deps:** update rust dependencies ([#116](https://github.com/alltuner/mise-completions-sync/issues/116)) ([1f7c534](https://github.com/alltuner/mise-completions-sync/commit/1f7c534f40afd29ff4f136eabdf9b2eaf0b4d9fb))


### CI/CD Changes

* check docs/tools.md lists the same tools as registry.toml ([#125](https://github.com/alltuner/mise-completions-sync/issues/125)) ([3b66c7d](https://github.com/alltuner/mise-completions-sync/commit/3b66c7dd37eb4b777c3f7a8916acad52f6824169))
* run claude review on renovate PRs and skip forks ([#123](https://github.com/alltuner/mise-completions-sync/issues/123)) ([f67fdad](https://github.com/alltuner/mise-completions-sync/commit/f67fdadf397b9d2a1d2c65e34572b1a12ce39c4c))

## [0.5.10](https://github.com/alltuner/mise-completions-sync/compare/v0.5.9...v0.5.10) (2026-06-09)


### Features

* add --new-only flag ([#83](https://github.com/alltuner/mise-completions-sync/issues/83)) ([26ae9ca](https://github.com/alltuner/mise-completions-sync/commit/26ae9caf25fc890c92067c4b6eb746fbbaa67865))
* **pipx:** add fish support ([#98](https://github.com/alltuner/mise-completions-sync/issues/98)) ([7c329df](https://github.com/alltuner/mise-completions-sync/commit/7c329df376ef174debfe1eb5bc4a05b3b647dfd0))


### Bug Fixes

* **registry:** correct restic completion command ([#107](https://github.com/alltuner/mise-completions-sync/issues/107)) ([019e8d1](https://github.com/alltuner/mise-completions-sync/commit/019e8d1165c6dcfdd597a2086a7e6d1866a6f00f))
* **registry:** remove kubectx (closes [#104](https://github.com/alltuner/mise-completions-sync/issues/104)) ([#106](https://github.com/alltuner/mise-completions-sync/issues/106)) ([57944a5](https://github.com/alltuner/mise-completions-sync/commit/57944a5e52072a1eec91c8abca9388a394c74411))


### Miscellaneous Chores

* **deps:** update astral-sh/setup-uv action to v8.2.0 ([#102](https://github.com/alltuner/mise-completions-sync/issues/102)) ([8d3d29a](https://github.com/alltuner/mise-completions-sync/commit/8d3d29aaf404b7b5793a1aa95d557909dd3ee206))

## [0.5.9](https://github.com/alltuner/mise-completions-sync/compare/v0.5.8...v0.5.9) (2026-05-27)


### Bug Fixes

* **registry:** remove fzf and zoxide (closes [#78](https://github.com/alltuner/mise-completions-sync/issues/78)) ([#96](https://github.com/alltuner/mise-completions-sync/issues/96)) ([8f3f1d2](https://github.com/alltuner/mise-completions-sync/commit/8f3f1d2471691472c898821e89b4286ca2f4b21c))

## [0.5.8](https://github.com/alltuner/mise-completions-sync/compare/v0.5.7...v0.5.8) (2026-05-27)


### Features

* add self-completion subcommand (closes [#75](https://github.com/alltuner/mise-completions-sync/issues/75)) ([#94](https://github.com/alltuner/mise-completions-sync/issues/94)) ([8521f7c](https://github.com/alltuner/mise-completions-sync/commit/8521f7c1f50605085ff3c852469dbe4dc9169a57))
* add talosctl ([#95](https://github.com/alltuner/mise-completions-sync/issues/95)) ([a43f446](https://github.com/alltuner/mise-completions-sync/commit/a43f446f137f76690837bd0e17a040e9f9107d4d))


### Bug Fixes

* **ci:** restore x86_64-unknown-linux-musl release binary ([#90](https://github.com/alltuner/mise-completions-sync/issues/90)) ([0dccee5](https://github.com/alltuner/mise-completions-sync/commit/0dccee5f90df29ac58825515596ed72028f5f449)), closes [#89](https://github.com/alltuner/mise-completions-sync/issues/89)
* use standard pattern for lefthook (closes [#86](https://github.com/alltuner/mise-completions-sync/issues/86)) ([#91](https://github.com/alltuner/mise-completions-sync/issues/91)) ([48b5a51](https://github.com/alltuner/mise-completions-sync/commit/48b5a5175f1d3e840a66a230a52338a987461f26))


### Miscellaneous Chores

* **deps:** update rust crate serde_json to v1.0.150 ([#87](https://github.com/alltuner/mise-completions-sync/issues/87)) ([2581de9](https://github.com/alltuner/mise-completions-sync/commit/2581de9137a55930358c7779a07d98122cf86d0a))

## [0.5.7](https://github.com/alltuner/mise-completions-sync/compare/v0.5.6...v0.5.7) (2026-05-12)


### Features

* add support for tree-sitter ([#77](https://github.com/alltuner/mise-completions-sync/issues/77)) ([afd6605](https://github.com/alltuner/mise-completions-sync/commit/afd660584746e717fdaab9aa7238ce2e571ab305))
* allow overriding output dirs with ENV vars ([#52](https://github.com/alltuner/mise-completions-sync/issues/52)) ([fc423c9](https://github.com/alltuner/mise-completions-sync/commit/fc423c9bd3c610efc69bf97032eaeacb8a047536))
* support tools from alternative backends ([#41](https://github.com/alltuner/mise-completions-sync/issues/41)) ([6e39bc0](https://github.com/alltuner/mise-completions-sync/commit/6e39bc08bf30cf8aba8124591b0f957d10fb4b17))


### Bug Fixes

* merge duplicate tests module in sync.rs ([#82](https://github.com/alltuner/mise-completions-sync/issues/82)) ([c469875](https://github.com/alltuner/mise-completions-sync/commit/c4698753d03a5216e3e7efa34c1bf3c107affe72))
* rename installed binary to misecompsync (closes [#79](https://github.com/alltuner/mise-completions-sync/issues/79)) ([#81](https://github.com/alltuner/mise-completions-sync/issues/81)) ([bd235ff](https://github.com/alltuner/mise-completions-sync/commit/bd235ffd075f86c6cc19ed0b011265a6d07612f9))

## [0.5.6](https://github.com/alltuner/mise-completions-sync/compare/v0.5.5...v0.5.6) (2026-05-04)


### Documentation Updates

* standardize README to alltuner brand structure ([#73](https://github.com/alltuner/mise-completions-sync/issues/73)) ([2057074](https://github.com/alltuner/mise-completions-sync/commit/2057074e75141b738aadb3cd323a01ef60856999))

## [0.5.5](https://github.com/alltuner/mise-completions-sync/compare/v0.5.4...v0.5.5) (2026-05-03)


### Miscellaneous Chores

* **deps:** update rust dependencies ([#71](https://github.com/alltuner/mise-completions-sync/issues/71)) ([ba67f02](https://github.com/alltuner/mise-completions-sync/commit/ba67f02946eeb1815daa8d54e6b27d2dcd9964fe))

## [0.5.4](https://github.com/alltuner/mise-completions-sync/compare/v0.5.3...v0.5.4) (2026-05-03)


### Build System

* track Cargo.lock so release builds with --locked succeed ([#69](https://github.com/alltuner/mise-completions-sync/issues/69)) ([78a9a78](https://github.com/alltuner/mise-completions-sync/commit/78a9a7852b46e707b5ae95d6d92628d0bfb52f38))

## [0.5.3](https://github.com/alltuner/mise-completions-sync/compare/v0.5.2...v0.5.3) (2026-05-03)


### CI/CD Changes

* align PR title check with org canonical workflow ([#67](https://github.com/alltuner/mise-completions-sync/issues/67)) ([73a1093](https://github.com/alltuner/mise-completions-sync/commit/73a10931a2c97106d5a8471be262606a9df4d714))

## [0.5.2](https://github.com/alltuner/mise-completions-sync/compare/v0.5.1...v0.5.2) (2026-05-03)


### Miscellaneous Chores

* **deps:** update amannn/action-semantic-pull-request action to v6 ([#66](https://github.com/alltuner/mise-completions-sync/issues/66)) ([be5454f](https://github.com/alltuner/mise-completions-sync/commit/be5454f69cd32758b59275e990e5228b3af65c27))


### CI/CD Changes

* validate PR titles as conventional commits ([#64](https://github.com/alltuner/mise-completions-sync/issues/64)) ([f27297d](https://github.com/alltuner/mise-completions-sync/commit/f27297def7e61488e24f54ea6f5814a475f43528))

## [0.5.1](https://github.com/alltuner/mise-completions-sync/compare/v0.5.0...v0.5.1) (2026-05-02)


### Bug Fixes

* bundle dependency and registry updates from recent merges ([#59](https://github.com/alltuner/mise-completions-sync/issues/59)) ([98e9409](https://github.com/alltuner/mise-completions-sync/commit/98e9409a7df5d32810ad0d41e58fb046a6926567))
* **registry:** remove mkcert (closes [#50](https://github.com/alltuner/mise-completions-sync/issues/50)) ([#61](https://github.com/alltuner/mise-completions-sync/issues/61)) ([b588589](https://github.com/alltuner/mise-completions-sync/commit/b588589f06c413028438ec9faf367879f29c223b))

## [0.5.0](https://github.com/alltuner/mise-completions-sync/compare/v0.4.4...v0.5.0) (2026-04-01)


### Features

* add new tools ([#40](https://github.com/alltuner/mise-completions-sync/issues/40)) ([4617152](https://github.com/alltuner/mise-completions-sync/commit/461715210f3123aac1ec2471ecb334c0d232808a))
* add prek completion support ([#48](https://github.com/alltuner/mise-completions-sync/issues/48)) ([b2bb8a9](https://github.com/alltuner/mise-completions-sync/commit/b2bb8a982e35c8bf5d08ad3cf15538fa2d9c2510)), closes [#36](https://github.com/alltuner/mise-completions-sync/issues/36)


### Bug Fixes

* **deps:** update rust crate toml to v1 ([#35](https://github.com/alltuner/mise-completions-sync/issues/35)) ([ea3241f](https://github.com/alltuner/mise-completions-sync/commit/ea3241fa003e8c5a60b0c70d07e22cb9f9de8239))
* **generate-registry:** migrate from mise registry.toml to API endpoint ([#42](https://github.com/alltuner/mise-completions-sync/issues/42)) ([329a9b9](https://github.com/alltuner/mise-completions-sync/commit/329a9b97754df3e264ea9d47ce11bbe21a02406e))
* remove unused json import in generate-registry ([#47](https://github.com/alltuner/mise-completions-sync/issues/47)) ([d3e7c29](https://github.com/alltuner/mise-completions-sync/commit/d3e7c29a63751b203108bfa12884156ff5a03b5d))

## [0.4.4](https://github.com/alltuner/mise-completions-sync/compare/v0.4.3...v0.4.4) (2026-02-11)


### Bug Fixes

* remove gcloud from registry ([#32](https://github.com/alltuner/mise-completions-sync/issues/32)) ([#33](https://github.com/alltuner/mise-completions-sync/issues/33)) ([fa296f6](https://github.com/alltuner/mise-completions-sync/commit/fa296f69e5812a0e83c081ec7431d02282681662))

## [0.4.3](https://github.com/alltuner/mise-completions-sync/compare/v0.4.2...v0.4.3) (2026-01-16)


### Bug Fixes

* **ci:** remove auto-generation of tools docs from workflow ([#29](https://github.com/alltuner/mise-completions-sync/issues/29)) ([25d873b](https://github.com/alltuner/mise-completions-sync/commit/25d873b7ea502e9f3cb21a0e21120b88e906060b))

## [0.4.2](https://github.com/alltuner/mise-completions-sync/compare/v0.4.1...v0.4.2) (2026-01-15)


### Bug Fixes

* **ci:** remove auto-generation of tools docs from workflow ([#28](https://github.com/alltuner/mise-completions-sync/issues/28)) ([9cdc1af](https://github.com/alltuner/mise-completions-sync/commit/9cdc1afe9a5c0fb1d0d3b6054fb9b7d131a58ae2))
* **scripts:** handle missing mise in CI gracefully ([#26](https://github.com/alltuner/mise-completions-sync/issues/26)) ([70651da](https://github.com/alltuner/mise-completions-sync/commit/70651daf251e6248f6ff58812fb21f0dcd7c451c))

## [0.4.1](https://github.com/alltuner/mise-completions-sync/compare/v0.4.0...v0.4.1) (2026-01-15)


### Bug Fixes

* **docs:** trigger rebuild on CHANGELOG changes and include in site ([#24](https://github.com/alltuner/mise-completions-sync/issues/24)) ([d1a5bd1](https://github.com/alltuner/mise-completions-sync/commit/d1a5bd1695f9a2d44b8e151475051b9df4918086))

## [0.4.0](https://github.com/alltuner/mise-completions-sync/compare/v0.3.0...v0.4.0) (2026-01-15)


### Features

* **docs:** enhance tool documentation with metadata and status tracking ([#23](https://github.com/alltuner/mise-completions-sync/issues/23)) ([8159951](https://github.com/alltuner/mise-completions-sync/commit/81599513a5e3f689e6b52d09ed0530ecc7dd68bb))


### Bug Fixes

* **registry:** remove tools without completion support ([#21](https://github.com/alltuner/mise-completions-sync/issues/21)) ([4d5e7ba](https://github.com/alltuner/mise-completions-sync/commit/4d5e7ba585cd80b0b70eabc4890909999318295d))

## [0.3.0](https://github.com/alltuner/mise-completions-sync/compare/v0.2.2...v0.3.0) (2026-01-15)


### Features

* add worktrees directory to gitignore ([#15](https://github.com/alltuner/mise-completions-sync/issues/15)) ([c43f8ae](https://github.com/alltuner/mise-completions-sync/commit/c43f8aee52cc323ae6a75305ff13c18025a10c44))
* **docs:** convert from mdBook to MkDocs with Material theme ([#18](https://github.com/alltuner/mise-completions-sync/issues/18)) ([1075920](https://github.com/alltuner/mise-completions-sync/commit/1075920b4285c1373a74aafcd5dafbb0fc50beb1))
* **registry:** pattern-based format with schema versioning ([#17](https://github.com/alltuner/mise-completions-sync/issues/17)) ([e7e72cc](https://github.com/alltuner/mise-completions-sync/commit/e7e72cc86fe1a6ee508dfda625156443d3b3967b))

## [0.2.2](https://github.com/alltuner/mise-completions-sync/compare/v0.2.1...v0.2.2) (2026-01-15)


### Bug Fixes

* **registry:** remove tools without completion support ([#14](https://github.com/alltuner/mise-completions-sync/issues/14)) ([7f3a0b5](https://github.com/alltuner/mise-completions-sync/commit/7f3a0b57bc084eebac2bba345bcaa892965c1165))
* wrap completion commands with mise x for tool availability ([#12](https://github.com/alltuner/mise-completions-sync/issues/12)) ([32f58c5](https://github.com/alltuner/mise-completions-sync/commit/32f58c509744f7e91c4c805c6e69caf322418616))

## [0.2.1](https://github.com/alltuner/mise-completions-sync/compare/v0.2.0...v0.2.1) (2026-01-15)


### Bug Fixes

* **ci:** chain release workflows and always bump patch ([#9](https://github.com/alltuner/mise-completions-sync/issues/9)) ([415f670](https://github.com/alltuner/mise-completions-sync/commit/415f670336f716cfe30c65a3e4174d9e1c15c71d))

## [0.2.0](https://github.com/alltuner/mise-completions-sync/compare/v0.1.0...v0.2.0) (2026-01-15)


### Features

* add release infrastructure and expand registry ([#5](https://github.com/alltuner/mise-completions-sync/issues/5)) ([e36dd40](https://github.com/alltuner/mise-completions-sync/commit/e36dd4046be63cd8b72ed1697601907e473bda4a))
