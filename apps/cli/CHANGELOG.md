# Changelog

## [30.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.25.2...cli-v30.0.0) (2027-01-01)


### ⚠ BREAKING CHANGES

* retire root installer and action paths after the workspace move ([#2002](https://github.com/first-fluke/oh-my-agent/issues/2002))

### Refactoring

* retire root installer and action paths after the workspace move ([#2002](https://github.com/first-fluke/oh-my-agent/issues/2002)) ([e6d8a50](https://github.com/first-fluke/oh-my-agent/commit/e6d8a506364a573d803a2aee0ea6b564805b5e08))

## [29.25.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.25.1...cli-v29.25.2) (2027-01-01)


### Refactoring

* organize applications and shared hook logic into Bun workspaces ([#1996](https://github.com/first-fluke/oh-my-agent/issues/1996)) ([e37a3cd](https://github.com/first-fluke/oh-my-agent/commit/e37a3cde20b49db16e979b3e7f4849d059d8d7f6))

## [29.25.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.25.0...cli-v29.25.1) (2027-01-01)


### Bug Fixes

* **update:** repair commands that lead to a removed workflow file ([#1993](https://github.com/first-fluke/oh-my-agent/issues/1993)) ([c43be8c](https://github.com/first-fluke/oh-my-agent/commit/c43be8c892af74cbf0ec4dbeef76371b61c88c35))

## [29.25.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.24.0...cli-v29.25.0) (2027-01-01)


### Features

* **link:** turn off Claude Code's own commit trailer and pull request line ([#1990](https://github.com/first-fluke/oh-my-agent/issues/1990)) ([95ce5fd](https://github.com/first-fluke/oh-my-agent/commit/95ce5fd4f1dc0d20b796b464e3fec37698b4306d))

## [29.24.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.23.1...cli-v29.24.0) (2027-01-01)


### Features

* **code:** use oma-code 0.3.7 ([#1988](https://github.com/first-fluke/oh-my-agent/issues/1988)) ([d7f99bf](https://github.com/first-fluke/oh-my-agent/commit/d7f99bf938aa682f3d00b43d8828b0fa5587473f))

## [29.23.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.23.0...cli-v29.23.1) (2026-12-30)


### Performance

* **hooks:** route eligible foreground calls through verified oma-code ([#1954](https://github.com/first-fluke/oh-my-agent/issues/1954)) ([42ca448](https://github.com/first-fluke/oh-my-agent/commit/42ca448172e8765cc357c0798f5a6c9f26a87df4))

## [29.23.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.22.2...cli-v29.23.0) (2026-12-30)


### Features

* **code:** use oma-code 0.3.6 ([#1981](https://github.com/first-fluke/oh-my-agent/issues/1981)) ([68ba644](https://github.com/first-fluke/oh-my-agent/commit/68ba644aae12d57a4c0084dc850ee85dc23222d3))

## [29.22.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.22.1...cli-v29.22.2) (2026-12-30)


### Documentation

* **readme:** update tagline to 600+ contributions safely and maintainably ([#1973](https://github.com/first-fluke/oh-my-agent/issues/1973)) ([9a163b9](https://github.com/first-fluke/oh-my-agent/commit/9a163b908f7e5f70f27e8affc342f61e058fb5e7))

## [29.22.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.22.0...cli-v29.22.1) (2026-12-29)


### Bug Fixes

* **cli:** warn that the commands for real links undo what was written into the files ([#1950](https://github.com/first-fluke/oh-my-agent/issues/1950)) ([ab369c0](https://github.com/first-fluke/oh-my-agent/commit/ab369c04eb688023b721f4fcb410b1f2117f1c5c))


### Performance

* **hooks:** stop waiting for checks after a shell command ([#1938](https://github.com/first-fluke/oh-my-agent/issues/1938)) ([b466f5d](https://github.com/first-fluke/oh-my-agent/commit/b466f5dc3efdd8e4e1231c2cc7aee872a146dc73))

## [29.22.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.21.4...cli-v29.22.0) (2026-12-29)


### Features

* **code:** use oma-code 0.3.5 ([#1948](https://github.com/first-fluke/oh-my-agent/issues/1948)) ([0e89281](https://github.com/first-fluke/oh-my-agent/commit/0e89281566bfa57751e04a8f434b5eb1eae616f1))


### Bug Fixes

* **cli:** keep host links from overwriting OMA definitions ([#1947](https://github.com/first-fluke/oh-my-agent/issues/1947)) ([e91872d](https://github.com/first-fluke/oh-my-agent/commit/e91872ded16b802f053d52e48c052f6a3ac4d3d7))

## [29.21.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.21.3...cli-v29.21.4) (2026-12-29)


### Bug Fixes

* **cli:** install on Windows where a folder is a link in Git ([#1943](https://github.com/first-fluke/oh-my-agent/issues/1943)) ([0648806](https://github.com/first-fluke/oh-my-agent/commit/06488064270a837b0d0a205faf893287568e26f4))

## [29.21.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.21.2...cli-v29.21.3) (2026-12-29)


### Bug Fixes

* **cli:** give agents the Serena tools that OMA names ([#1937](https://github.com/first-fluke/oh-my-agent/issues/1937)) ([5032228](https://github.com/first-fluke/oh-my-agent/commit/5032228f9a9e5893ba75b7b9ffa894fcf9846668))

## [29.21.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.21.1...cli-v29.21.2) (2026-12-29)


### Bug Fixes

* **cli:** keep Serena's dashboard page closed when a session starts ([#1935](https://github.com/first-fluke/oh-my-agent/issues/1935)) ([1d75243](https://github.com/first-fluke/oh-my-agent/commit/1d752437ac42bd45f0f82e08688432e0907bb31d))
* **hooks:** start Node at once again for hooks on Windows ([#1934](https://github.com/first-fluke/oh-my-agent/issues/1934)) ([47be8d0](https://github.com/first-fluke/oh-my-agent/commit/47be8d0873e48da16de91c6de4d7c6a4c4ce176c))

## [29.21.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.21.0...cli-v29.21.1) (2026-12-28)


### Bug Fixes

* **hooks:** let the CLI with oma-code 0.3.4 be released ([#1930](https://github.com/first-fluke/oh-my-agent/issues/1930)) ([777b386](https://github.com/first-fluke/oh-my-agent/commit/777b3868b90b81dca96105b791558179f116e388))

## [29.21.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.20.9...cli-v29.21.0) (2026-12-28)


### Features

* **code:** use oma-code 0.3.4 ([#1928](https://github.com/first-fluke/oh-my-agent/issues/1928)) ([563d2d1](https://github.com/first-fluke/oh-my-agent/commit/563d2d14c0ee4f04a7a46d2d91506e72e879eed2))

## [29.20.9](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.20.8...cli-v29.20.9) (2026-12-28)


### Bug Fixes

* **code:** follow TypeScript re-exports to generated files found later ([#1920](https://github.com/first-fluke/oh-my-agent/issues/1920)) ([73c4bdc](https://github.com/first-fluke/oh-my-agent/commit/73c4bdca1adeed3f9f7075a0510d59cadd47e2b9))


### Performance

* **code:** resolve TypeScript alias targets in batches ([#1917](https://github.com/first-fluke/oh-my-agent/issues/1917)) ([f1136e9](https://github.com/first-fluke/oh-my-agent/commit/f1136e91f314dace9fa5c43b38b33477c6a617e6))

## [29.20.8](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.20.7...cli-v29.20.8) (2026-12-28)


### Performance

* **code:** validate Dart package manifests when a definition needs them ([#1919](https://github.com/first-fluke/oh-my-agent/issues/1919)) ([6915b00](https://github.com/first-fluke/oh-my-agent/commit/6915b0034fe7d57ac0b16cb9740763d88a05b93a))

## [29.20.7](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.20.6...cli-v29.20.7) (2026-12-28)


### Performance

* **code:** skip indexing Dart imports without the requested name ([#1914](https://github.com/first-fluke/oh-my-agent/issues/1914)) ([3600c90](https://github.com/first-fluke/oh-my-agent/commit/3600c90a6b9f5f5e33599a7ddcfde6431685edd9))

## [29.20.6](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.20.5...cli-v29.20.6) (2026-12-28)


### Performance

* **code:** prepare TypeScript import names while reading sources ([#1910](https://github.com/first-fluke/oh-my-agent/issues/1910)) ([cd1ca5f](https://github.com/first-fluke/oh-my-agent/commit/cd1ca5f30ad53e2b41aea9bd0325711022de88b7))

## [29.20.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.20.4...cli-v29.20.5) (2026-12-28)


### Performance

* **code:** stop scanning Python imports once a folder can start a program ([#1908](https://github.com/first-fluke/oh-my-agent/issues/1908)) ([00bb07e](https://github.com/first-fluke/oh-my-agent/commit/00bb07e7153812a184fc4b8cdf4257192bb38259))

## [29.20.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.20.3...cli-v29.20.4) (2026-12-28)


### Performance

* **code:** skip unused package and declaration work for top-level Dart references ([#1907](https://github.com/first-fluke/oh-my-agent/issues/1907)) ([711b146](https://github.com/first-fluke/oh-my-agent/commit/711b14680ffaf92c83b844c7f0b58669e7275db8))

## [29.20.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.20.2...cli-v29.20.3) (2026-12-28)


### Performance

* **code:** let Python questions wait less for Windows in large repositories ([#1905](https://github.com/first-fluke/oh-my-agent/issues/1905)) ([3eeecfa](https://github.com/first-fluke/oh-my-agent/commit/3eeecfa24b97d41b473e78393a9f771721bfa13a))

## [29.20.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.20.1...cli-v29.20.2) (2026-12-28)


### Bug Fixes

* **code:** report missing TypeScript dependencies within the project root ([#1899](https://github.com/first-fluke/oh-my-agent/issues/1899)) ([006f889](https://github.com/first-fluke/oh-my-agent/commit/006f889b5ee6ac24037dce3d8912478abd30a284))
* **skills:** check public version tags for the Checkov action ([#1901](https://github.com/first-fluke/oh-my-agent/issues/1901)) ([4784b76](https://github.com/first-fluke/oh-my-agent/commit/4784b768d4da6a6427fc2f93e7a0804933ed2fc8))

## [29.20.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.20.0...cli-v29.20.1) (2026-12-28)


### Performance

* **code:** skip TypeScript source probes below missing directories ([#1898](https://github.com/first-fluke/oh-my-agent/issues/1898)) ([501911d](https://github.com/first-fluke/oh-my-agent/commit/501911d9f64205e08169d6e4178b40ec837dfe15))


### Documentation

* **code:** document large public repository Windows measurements ([#1895](https://github.com/first-fluke/oh-my-agent/issues/1895)) ([0982db1](https://github.com/first-fluke/oh-my-agent/commit/0982db1f6ce0ca5126c7337041bba93a5790e54d))

## [29.20.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.19.0...cli-v29.20.0) (2026-12-28)


### Features

* **memory:** share scoped handoffs across devices through a private gateway ([#1894](https://github.com/first-fluke/oh-my-agent/issues/1894)) ([b6b051c](https://github.com/first-fluke/oh-my-agent/commit/b6b051c37606eba874277d8c8e19b31e953c3972))

## [29.19.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.18.0...cli-v29.19.0) (2026-12-28)


### Features

* **hooks:** deterministic local handoff recall, 200ms AgentMemory search, and bounded card ([#1891](https://github.com/first-fluke/oh-my-agent/issues/1891)) ([1fd3681](https://github.com/first-fluke/oh-my-agent/commit/1fd3681471e7d84b01546c5d7825fae423cb1b02))

## [29.18.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.17.1...cli-v29.18.0) (2026-12-28)


### Features

* **memory:** separate cross-vendor handoff scope, L1 index, and selective capture ([#1889](https://github.com/first-fluke/oh-my-agent/issues/1889)) ([5ea806b](https://github.com/first-fluke/oh-my-agent/commit/5ea806bcc91da005ad9efc49a2d669dfa5e7667e))

## [29.17.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.17.0...cli-v29.17.1) (2026-12-28)


### Bug Fixes

* **skills:** remove SSL-lite boilerplate from skills and obsolete paper citation ([#1881](https://github.com/first-fluke/oh-my-agent/issues/1881)) ([0921c72](https://github.com/first-fluke/oh-my-agent/commit/0921c727dbb9b4e1be00815a4a896e5f18a76f2e))

## [29.17.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.16.5...cli-v29.17.0) (2026-12-27)


### Features

* **cli:** add lightweight opt-in serena code-intelligence provider ([#1874](https://github.com/first-fluke/oh-my-agent/issues/1874)) ([a87bc65](https://github.com/first-fluke/oh-my-agent/commit/a87bc65b9a0f79f0d9e7725ef3f23a1ab08c3814))

## [29.16.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.16.4...cli-v29.16.5) (2026-12-27)


### Performance

* **hooks:** let the installed code tool handle quiet npm hooks ([#1829](https://github.com/first-fluke/oh-my-agent/issues/1829)) ([695ca25](https://github.com/first-fluke/oh-my-agent/commit/695ca25015f36b316445b5d4f97846a1ce6db569))

## [29.16.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.16.3...cli-v29.16.4) (2026-12-27)


### Performance

* **code:** answer quiet tool hooks before starting Node ([#1825](https://github.com/first-fluke/oh-my-agent/issues/1825)) ([b8e837a](https://github.com/first-fluke/oh-my-agent/commit/b8e837a9c7efd7e0929543dde8cc4081023d9cbc))

## [29.16.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.16.2...cli-v29.16.3) (2026-12-27)


### Performance

* **hooks:** let an agent wait less for the hooks around a command ([#1811](https://github.com/first-fluke/oh-my-agent/issues/1811)) ([2f9e0e4](https://github.com/first-fluke/oh-my-agent/commit/2f9e0e48d08dc090fbc28d4d0ccb27294b5efc61))

## [29.16.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.16.1...cli-v29.16.2) (2026-12-27)


### Documentation

* **code:** update documentation for oma-code 0.3.3 ([#1804](https://github.com/first-fluke/oh-my-agent/issues/1804)) ([d162794](https://github.com/first-fluke/oh-my-agent/commit/d162794b86d847e871c8ef5b1beaee1ae8291f4c))

## [29.16.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.16.0...cli-v29.16.1) (2026-12-27)


### Bug Fixes

* **hooks:** notice what a command changes in large repositories ([#1796](https://github.com/first-fluke/oh-my-agent/issues/1796)) ([a236a12](https://github.com/first-fluke/oh-my-agent/commit/a236a12aa59cc758ef1b79789855c4b453a3bd62))

## [29.16.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.15.3...cli-v29.16.0) (2026-12-27)


### Features

* **code:** use oma-code 0.3.3 ([#1784](https://github.com/first-fluke/oh-my-agent/issues/1784)) ([d11fea5](https://github.com/first-fluke/oh-my-agent/commit/d11fea5eb249ae085e518daf1ad207ff8dc24816))

## [29.15.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.15.2...cli-v29.15.3) (2026-12-26)


### Documentation

* **code:** say what the price in the trial with an agent is ([#1774](https://github.com/first-fluke/oh-my-agent/issues/1774)) ([bf99e58](https://github.com/first-fluke/oh-my-agent/commit/bf99e58e307cdfef9e6937fdcff481916c61233b))

## [29.15.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.15.1...cli-v29.15.2) (2026-12-26)


### Documentation

* **code:** say what a small trial with an agent showed ([#1773](https://github.com/first-fluke/oh-my-agent/issues/1773)) ([0e94f82](https://github.com/first-fluke/oh-my-agent/commit/0e94f823d19838177fc695cf1e5ccd66624f5014))

## [29.15.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.15.0...cli-v29.15.1) (2026-12-26)


### Bug Fixes

* **hooks:** see the work inside of a sum before a search is refused ([#1763](https://github.com/first-fluke/oh-my-agent/issues/1763)) ([2e3b624](https://github.com/first-fluke/oh-my-agent/commit/2e3b624555693e0972ab3efb7feb00bb9d5f0a98))


### Documentation

* **web:** bring the translated pages about hooks up to date ([#1764](https://github.com/first-fluke/oh-my-agent/issues/1764)) ([eb6e0ab](https://github.com/first-fluke/oh-my-agent/commit/eb6e0ab7b7574bd12fb4988e92b1241b4085c6c9))

## [29.15.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.14.2...cli-v29.15.0) (2026-12-26)


### Features

* **hooks:** tell the agent of new errors after a shell command ([#1758](https://github.com/first-fluke/oh-my-agent/issues/1758)) ([d97e5db](https://github.com/first-fluke/oh-my-agent/commit/d97e5dbe15d706c1445523cf270863cc1f9620fa))

## [29.14.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.14.1...cli-v29.14.2) (2026-12-26)


### Bug Fixes

* **hooks:** see the work inside of a word before a search is refused ([#1747](https://github.com/first-fluke/oh-my-agent/issues/1747)) ([aa802db](https://github.com/first-fluke/oh-my-agent/commit/aa802dba75757e51f3e16c36bdc34632a2af41eb))


### Documentation

* **code:** update comparison with Serena running Pyright for Python ([#1748](https://github.com/first-fluke/oh-my-agent/issues/1748)) ([68ec04c](https://github.com/first-fluke/oh-my-agent/commit/68ec04cf3dcae662d066ed19aefd7c8477623c4f))

## [29.14.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.14.0...cli-v29.14.1) (2026-12-26)


### Bug Fixes

* **hooks:** refuse only a command that does nothing but search ([#1743](https://github.com/first-fluke/oh-my-agent/issues/1743)) ([56ccc32](https://github.com/first-fluke/oh-my-agent/commit/56ccc328ed9749740937a13374b1cdb5e3068e7b))

## [29.14.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.13.1...cli-v29.14.0) (2026-12-26)


### Features

* **cli:** run a check that failed in a sandbox once more outside of it ([#1735](https://github.com/first-fluke/oh-my-agent/issues/1735)) ([e5e3426](https://github.com/first-fluke/oh-my-agent/commit/e5e3426b059f15aecb94ae9567c9acaeebaba87b))

## [29.13.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.13.0...cli-v29.13.1) (2026-12-26)


### Bug Fixes

* **cli:** let checks and later claims decide about delivered files ([#1729](https://github.com/first-fluke/oh-my-agent/issues/1729)) ([faaa638](https://github.com/first-fluke/oh-my-agent/commit/faaa6382b6745c27c6f6cefc5bbb94679ad251ee))

## [29.13.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.12.3...cli-v29.13.0) (2026-12-26)


### Features

* **code:** use oma-code 0.3.2 ([#1722](https://github.com/first-fluke/oh-my-agent/issues/1722)) ([af8e6e7](https://github.com/first-fluke/oh-my-agent/commit/af8e6e759a29dc5424a8838094a4cfc8cedae774))

## [29.12.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.12.2...cli-v29.12.3) (2026-12-26)


### Bug Fixes

* **cli:** send planning agents to a command that exists ([#1712](https://github.com/first-fluke/oh-my-agent/issues/1712)) ([2b8e8d0](https://github.com/first-fluke/oh-my-agent/commit/2b8e8d0f76e89da3ed771596dafb5a6d6751f885))

## [29.12.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.12.1...cli-v29.12.2) (2026-12-26)


### Documentation

* **cli:** describe rechecks, notes and restore ([#1702](https://github.com/first-fluke/oh-my-agent/issues/1702)) ([9f50a1d](https://github.com/first-fluke/oh-my-agent/commit/9f50a1d771fb293bbc2a87f89effe8b08fcfd736))
* **code:** compare oma-code with Serena and Gortex ([#1700](https://github.com/first-fluke/oh-my-agent/issues/1700)) ([4b0a215](https://github.com/first-fluke/oh-my-agent/commit/4b0a215c0424adb5cf3a4b19477fa7b9600ea258))

## [29.12.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.12.0...cli-v29.12.1) (2026-12-26)


### Bug Fixes

* **cli:** refuse a claim file that an earlier run has left ([#1698](https://github.com/first-fluke/oh-my-agent/issues/1698)) ([52a7259](https://github.com/first-fluke/oh-my-agent/commit/52a7259567f3dd7b4116f41db1253ad080d41054))

## [29.12.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.11.0...cli-v29.12.0) (2026-12-26)


### Features

* **cli:** let a claim say what blocks it and what is only a note ([#1694](https://github.com/first-fluke/oh-my-agent/issues/1694)) ([100c903](https://github.com/first-fluke/oh-my-agent/commit/100c90362fee33b7626ad84ed850b00fc6fd3ef9))


### Bug Fixes

* **cli:** leave a file that another run has claimed, and remove old copies ([#1695](https://github.com/first-fluke/oh-my-agent/issues/1695)) ([49c0552](https://github.com/first-fluke/oh-my-agent/commit/49c0552d4dceb3a173efe868c3b298ec265ae6e4))

## [29.11.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.10.0...cli-v29.11.0) (2026-12-26)


### Features

* **cli:** bring back a delivered file as it was claimed ([#1690](https://github.com/first-fluke/oh-my-agent/issues/1690)) ([f4be1ec](https://github.com/first-fluke/oh-my-agent/commit/f4be1ec9021c5b37ddbe28d6b993d5ea3b1ffaca))

## [29.10.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.9.0...cli-v29.10.0) (2026-12-26)


### Features

* **cli:** do not count ignored files and reports of other checks as changes ([#1687](https://github.com/first-fluke/oh-my-agent/issues/1687)) ([a6bf429](https://github.com/first-fluke/oh-my-agent/commit/a6bf429f2854189a6cf50a8ee4c0a8ba1cabc1b7))
* **cli:** run missing and outdated checks before an agent has to work again ([#1683](https://github.com/first-fluke/oh-my-agent/issues/1683)) ([74249e3](https://github.com/first-fluke/oh-my-agent/commit/74249e3d1734462db3ee0b92874931381d362a73))

## [29.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.8.0...cli-v29.9.0) (2026-12-26)


### Features

* **code:** use oma-code 0.3.1 ([#1680](https://github.com/first-fluke/oh-my-agent/issues/1680)) ([ee6c073](https://github.com/first-fluke/oh-my-agent/commit/ee6c0734e3733a59181edc0db515a09b3afae111))

## [29.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.7.2...cli-v29.8.0) (2026-12-26)


### Features

* **cli:** name the changed files in every reason of finish and resume ([#1676](https://github.com/first-fluke/oh-my-agent/issues/1676)) ([7bd6226](https://github.com/first-fluke/oh-my-agent/commit/7bd622671142215de3719ee383fa2cb2c75514ba))

## [29.7.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.7.1...cli-v29.7.2) (2026-12-26)


### Bug Fixes

* **cli:** name the delivered file that changed, and print only JSON from verify ([#1668](https://github.com/first-fluke/oh-my-agent/issues/1668)) ([20b2761](https://github.com/first-fluke/oh-my-agent/commit/20b2761c8eab46757133e130e9a3449447d64d43))

## [29.7.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.7.0...cli-v29.7.1) (2026-12-26)


### Documentation

* **code:** say that oma-code brings its compilers along ([#1648](https://github.com/first-fluke/oh-my-agent/issues/1648)) ([c733aa3](https://github.com/first-fluke/oh-my-agent/commit/c733aa3e81bb5b0b4171d8adaf9b6cc47965400f))

## [29.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.6.0...cli-v29.7.0) (2026-12-26)


### Features

* **code:** use oma-code 0.3.0 ([#1654](https://github.com/first-fluke/oh-my-agent/issues/1654)) ([4f05a4f](https://github.com/first-fluke/oh-my-agent/commit/4f05a4f624b9b99a0aaab6d731f8bbc522fc9855))

## [29.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.5.0...cli-v29.6.0) (2026-12-26)


### Features

* **skills:** measure a workflow like a skill ([#1542](https://github.com/first-fluke/oh-my-agent/issues/1542)) ([a7ae29f](https://github.com/first-fluke/oh-my-agent/commit/a7ae29fe82b20c1f468ae703fa384978b71e278f))

## [29.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.4.1...cli-v29.5.0) (2026-12-26)


### Features

* **qa:** add oma test-smells command ([#1541](https://github.com/first-fluke/oh-my-agent/issues/1541)) ([3bb9dc9](https://github.com/first-fluke/oh-my-agent/commit/3bb9dc910adb63e549e9197eec3d76644d6e0ed5))

## [29.4.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.4.0...cli-v29.4.1) (2026-12-25)


### Documentation

* **code:** document oma-code 0.2.3 benchmark results ([#1549](https://github.com/first-fluke/oh-my-agent/issues/1549)) ([96411ab](https://github.com/first-fluke/oh-my-agent/commit/96411ab0f1e0ad4c41fe8af909d0f1900c3fb41a))

## [29.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.3.0...cli-v29.4.0) (2026-12-25)


### Features

* **workflows:** move workflow sources into .agents/skills ([#1544](https://github.com/first-fluke/oh-my-agent/issues/1544)) ([4c896b6](https://github.com/first-fluke/oh-my-agent/commit/4c896b61dbcd4477f66fffa92c18c817901afc6d))

## [29.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.2.0...cli-v29.3.0) (2026-12-25)


### Features

* **hooks:** consolidate global hook wrapper into single OMA_HOME copy ([#1543](https://github.com/first-fluke/oh-my-agent/issues/1543)) ([d646c5d](https://github.com/first-fluke/oh-my-agent/commit/d646c5d81f3c4190d2e516ff6da13bac7a157893))

## [29.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.1.0...cli-v29.2.0) (2026-12-25)


### Features

* **code:** use oma-code 0.2.3 ([#1545](https://github.com/first-fluke/oh-my-agent/issues/1545)) ([8ffb10a](https://github.com/first-fluke/oh-my-agent/commit/8ffb10a539d04667699508d4df649b71fea5f309))

## [29.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.0.4...cli-v29.1.0) (2026-12-25)


### Features

* **skills:** keep skills and workflows only in .agents ([0a88eaf](https://github.com/first-fluke/oh-my-agent/commit/0a88eaf7b2076ab14eddd3708d2e1bbee9107155))


### Bug Fixes

* **mcp:** migrate Windows backslash keys in host-mcp ledger ([230ad65](https://github.com/first-fluke/oh-my-agent/commit/230ad6504e5cca3394b445f85087bf0d70592ec2))
* **pi:** give the hooks only what you typed when you call a skill ([bfb1e32](https://github.com/first-fluke/oh-my-agent/commit/bfb1e32e7bee4011ca91a74beb17c69924890608))
* **skills:** harden symlink checks, retired cleanup, and link-text guards ([456665c](https://github.com/first-fluke/oh-my-agent/commit/456665cb48e95371af836d22dc6b437d80dbc899))
* **skills:** make links in ~/.agents/skills that open when the folder is behind a link ([a6b340a](https://github.com/first-fluke/oh-my-agent/commit/a6b340a9da4b83a8d703277074967fda42737eb7))


### Refactoring

* **mcp:** name the files in the record of copied servers with / on Windows too ([b0a1d6e](https://github.com/first-fluke/oh-my-agent/commit/b0a1d6e05421f3c08b59d6dbbd602be24df65527))

## [29.0.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.0.3...cli-v29.0.4) (2026-12-25)


### Bug Fixes

* **code:** resolve oma-code Python and TypeScript review bugs ([#1533](https://github.com/first-fluke/oh-my-agent/issues/1533)) ([a4402ee](https://github.com/first-fluke/oh-my-agent/commit/a4402eeaa418cbcb4b8c38b39af6bd7bd3ad9aaf))

## [29.0.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.0.2...cli-v29.0.3) (2026-12-25)


### Bug Fixes

* **cli:** fix 24h review CLI, Windows shim, and release tag issues ([#1532](https://github.com/first-fluke/oh-my-agent/issues/1532)) ([47df82b](https://github.com/first-fluke/oh-my-agent/commit/47df82bf799ea20c0261e774225c792b6ebf6458))

## [29.0.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.0.1...cli-v29.0.2) (2026-12-25)


### Bug Fixes

* **link:** leave a CLAUDE.md alone that is a link to AGENTS.md ([fb52108](https://github.com/first-fluke/oh-my-agent/commit/fb52108ac6f3ffdd5ff0c3d5a52d2826a4baa31b))
* **mcp:** give Claude Code the servers of a project that also uses Command Code ([6528e34](https://github.com/first-fluke/oh-my-agent/commit/6528e34ff933d30fcf2dcbf2ef9ca6e912186aa0))
* **mcp:** keep your comments in the settings of Codex and Grok ([ab8b167](https://github.com/first-fluke/oh-my-agent/commit/ab8b1672354afbe0cfb8e3dfcf11dce6cdda0e35))
* **mcp:** take a server out of your agent programs when it leaves .agents/mcp.json ([d34399c](https://github.com/first-fluke/oh-my-agent/commit/d34399c0f184ccff7c40761d2d50eebbb8a4510c))


### Refactoring

* **mcp:** keep the comment above a table that is replaced ([8ab3e74](https://github.com/first-fluke/oh-my-agent/commit/8ab3e74c8e934aecaea4e58c9994561f9e453db9))
* **mcp:** write down only a hash of a copied server ([aff44a6](https://github.com/first-fluke/oh-my-agent/commit/aff44a696da6b90c10c52830c15805a5aec39c56))

## [29.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v29.0.0...cli-v29.0.1) (2026-12-25)


### Bug Fixes

* **cli:** let oma describe take --json like every other JSON command ([d86a25d](https://github.com/first-fluke/oh-my-agent/commit/d86a25d67abc260ea0b44e2441dec79f54fe62ce))
* **docs:** show bold text in the Korean, Japanese and Chinese docs ([6c67787](https://github.com/first-fluke/oh-my-agent/commit/6c6778705c61b59161f22a236b4500f44279c692))
* **eval:** stop a live skill eval when the skill is not installed ([2088243](https://github.com/first-fluke/oh-my-agent/commit/208824355ff64ac73e6d52bcb516788091ed7885))
* **install:** show a skill folder line with one kind of separator on Windows ([e726c2e](https://github.com/first-fluke/oh-my-agent/commit/e726c2ea4a1ad55f4831e341fbd967806f7e9158))
* **retro:** keep snapshots with OMA's other records ([fad61a7](https://github.com/first-fluke/oh-my-agent/commit/fad61a7cf0bfee4617c089107354c0f613192e83))
* **skills:** run the projects of a live evaluation on Windows ([5f68aab](https://github.com/first-fluke/oh-my-agent/commit/5f68aab6831bb27e41ca1607e6ea923e0182c339))


### Performance

* **hooks:** start the hooks of your agent faster on Windows ([8c0596f](https://github.com/first-fluke/oh-my-agent/commit/8c0596fde5ff9076518bb8a02ef22d0d5df9f333))


### Refactoring

* **doctor:** read the Codex folder through the one place that knows the hosts ([5c015f2](https://github.com/first-fluke/oh-my-agent/commit/5c015f220578f1bca6c61215d0b00d823063a932))

## [29.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.7.4...cli-v29.0.0) (2026-12-25)


### ⚠ BREAKING CHANGES

* **code:** Questions about symbols work in TypeScript, JavaScript, Python and Dart. In other languages agents search the text. To keep Serena, add it to your agent yourself, under another name than `serena`. The commands `oma serena setup` and `oma serena reaper` are gone.

### Features

* **code:** replace Serena with OMA's own oma-code ([8a7c75b](https://github.com/first-fluke/oh-my-agent/commit/8a7c75b604365562faf37ba68172c648cc3fdcc7))

## [28.7.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.7.3...cli-v28.7.4) (2026-12-25)


### Bug Fixes

* **agent:** review the committed changes of the branch with --no-uncommitted ([04d60ef](https://github.com/first-fluke/oh-my-agent/commit/04d60eff25bf938c2a218a7eb1c3febd9e6a780b))
* **agent:** start reviewers in a mode that changes no file ([b18086c](https://github.com/first-fluke/oh-my-agent/commit/b18086ce0dc950a1765d916f2f29c21e06fb07cc))
* **agent:** start spawned reviewers in a mode that changes no file ([8c634d9](https://github.com/first-fluke/oh-my-agent/commit/8c634d9eefe15207e52654c74fffc581de60b546))
* **codex:** name the setting for reports in a Codex session of the user ([905fd5e](https://github.com/first-fluke/oh-my-agent/commit/905fd5e23b34f3c3b1e16a928a3071cb3f2ea8aa))
* **install:** put a global installation where Claude Code and Codex look for it ([4d3ac3b](https://github.com/first-fluke/oh-my-agent/commit/4d3ac3bed8be775ff6ed89f32ab7884e560a9abd))
* **minimax:** give MiniMax Code answers that it accepts ([a0b4bf0](https://github.com/first-fluke/oh-my-agent/commit/a0b4bf0b21a840889135ec5c26aa99bca7c1dd09))
* **minimax:** start the hooks of MiniMax Code on macOS and Linux ([450aa55](https://github.com/first-fluke/oh-my-agent/commit/450aa5580c307cdf5aaab04a43a9a41b853c22d6))
* name the right settings file and commands in a global installation ([2621924](https://github.com/first-fluke/oh-my-agent/commit/26219241d4e3c968d23fdaf4aad9966e8bed430f))
* **state:** keep the order of events written in the same millisecond ([86230d3](https://github.com/first-fluke/oh-my-agent/commit/86230d34cda071d21f6b9b1e1c9257bfedf94cd1))
* **uninstall:** remove every rule of a global installation from Claude Code ([589f5b1](https://github.com/first-fluke/oh-my-agent/commit/589f5b1908d383343b3b5632f244273e3dc2ab8c))
* **uninstall:** remove the hook copies of a global installation from Antigravity ([ef34cdd](https://github.com/first-fluke/oh-my-agent/commit/ef34cdd3756c39ac190adfbdf7b095209d072036))
* **windows:** let a host find the skills through the link of its mirror ([53213c3](https://github.com/first-fluke/oh-my-agent/commit/53213c38ae4360522571200150657c0c101ef7d0))

## [28.7.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.7.2...cli-v28.7.3) (2026-12-25)


### Bug Fixes

* **hooks:** allow an outside search beside a heredoc block ([0552840](https://github.com/first-fluke/oh-my-agent/commit/055284055d9e1faa737b030ecae535fa4c9af012))
* **hooks:** let the background CLI update run again ([df1084c](https://github.com/first-fluke/oh-my-agent/commit/df1084c7aa83e9c28a073791dfc6061c65057dd2))
* **hooks:** stop what a timed-out hk check started on Windows ([09c373b](https://github.com/first-fluke/oh-my-agent/commit/09c373ba5c109831be21f41b94fe6b8a705893b8))
* **link:** stop on a host name oma does not know before writing anything ([71e96f5](https://github.com/first-fluke/oh-my-agent/commit/71e96f55ba8e604fe5f893131d3ebbe4bd4971f3))
* **update:** remove files of older releases from a project ([81c445e](https://github.com/first-fluke/oh-my-agent/commit/81c445e064f7a43f1b0733a23d2aa36f5111af06))
* **update:** say when role files of a host outside vendors were left behind ([6c083eb](https://github.com/first-fluke/oh-my-agent/commit/6c083eb6abe1d1aac00580a1963e8c49479d22e6))

## [28.7.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.7.1...cli-v28.7.2) (2026-12-25)


### Bug Fixes

* **action:** make the release page where the action is published ([b992827](https://github.com/first-fluke/oh-my-agent/commit/b992827f3e21b7d77007f58db4b933465a6181f7))

## [28.7.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.7.0...cli-v28.7.1) (2026-12-25)


### Bug Fixes

* **agent:** a Codex agent that OMA starts can finish its task ([40ba141](https://github.com/first-fluke/oh-my-agent/commit/40ba1410514b48530655a067f8f291c27db1f8cd))
* **cli:** repair small faults in checks, sessions, skill hints and texts ([df1c396](https://github.com/first-fluke/oh-my-agent/commit/df1c39614b75efc60706e547c44a1b0ae7460091))
* repair small faults in slides, pictures, docs checks and hooks ([286a307](https://github.com/first-fluke/oh-my-agent/commit/286a307397905796d8c81b46db91dd8117f12a22))


### Documentation

* say what the commands do today ([7a1fb1f](https://github.com/first-fluke/oh-my-agent/commit/7a1fb1f31a94b8ee4cfbaea405a787d30f761003))

## [28.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.6.0...cli-v28.7.0) (2026-12-25)


### Features

* **hooks:** the Stop hook asks once for the decisions a run has not recorded ([970e734](https://github.com/first-fluke/oh-my-agent/commit/970e734125bed25ea92fe2ee4612b15a78e1f250))
* **image:** change one thing in a picture with oma image edit ([d050681](https://github.com/first-fluke/oh-my-agent/commit/d050681b27ad3ec41d83beb28b4adefa4f28a386))
* **market:** ask before last30days is installed ([31111d5](https://github.com/first-fluke/oh-my-agent/commit/31111d51292fd230ad51fc7ef6e8bc1b0828698b))
* **oma-backend:** agents copy Node examples that CI builds and tests ([691aa24](https://github.com/first-fluke/oh-my-agent/commit/691aa247e5af9ce23c61fec0b8f78f967a90d031))
* **oma-backend:** agents copy Python examples that CI builds and tests ([f72e9ea](https://github.com/first-fluke/oh-my-agent/commit/f72e9eaf9fd250295f718b958eeeebc88a610237))
* **oma-backend:** agents copy Rust examples that CI builds and tests ([68ebca7](https://github.com/first-fluke/oh-my-agent/commit/68ebca7e1b9b2f264f5bdd1988d4872e65ea4b2a))
* **run:** give each task of a plan a folder, and merge the finished ones after a yes ([fd2bee1](https://github.com/first-fluke/oh-my-agent/commit/fd2bee13163358860d3494559bbeb2fb3ddbc290))
* **verify:** run the stack checks of what an engineer changed ([6033fbb](https://github.com/first-fluke/oh-my-agent/commit/6033fbb4b34e288524616668907569de7f955bbc))


### Bug Fixes

* **cli:** a scratch HOME no longer replaces the real background services ([bf9be02](https://github.com/first-fluke/oh-my-agent/commit/bf9be0254ca25d309d29621470c5fd18d7c542f5))
* **hooks:** a workflow that has ended is not sent back to work ([ca98830](https://github.com/first-fluke/oh-my-agent/commit/ca98830f41042b78851cfbb078f178e7dc8d2a2d))
* **hooks:** fewer wrong hints, and no missed workflow calls ([0812ba8](https://github.com/first-fluke/oh-my-agent/commit/0812ba8f9564d1519c3427000dd4a064a32b9dfc))
* **image:** a run never replaces a manifest.json that is already there ([8f4280c](https://github.com/first-fluke/oh-my-agent/commit/8f4280c8b97bb5603dae2d91ab268b809d14b464))
* **image:** agy makes pictures without any permission ([7bb27dd](https://github.com/first-fluke/oh-my-agent/commit/7bb27dd3e0b8beb6c760b1e8b564bc598c4daf74))
* **memory:** the login service started again every ten seconds on macOS ([0c8f846](https://github.com/first-fluke/oh-my-agent/commit/0c8f846ba5fef696e59ed332f24d4b87306eac24))
* **oma-backend:** the Litestar example left every path with /schema in it open without a token ([fd8770d](https://github.com/first-fluke/oh-my-agent/commit/fd8770d341920502bfa1138e909851ed0b2c708e))
* repair more small faults found beside the review ([593696d](https://github.com/first-fluke/oh-my-agent/commit/593696d2834baf4005b9dcba8a80d731e58ab26a))


### Performance

* **cli:** start the hooks of your agent faster ([1a099dc](https://github.com/first-fluke/oh-my-agent/commit/1a099dccaf78a2f151e8f823a154d434f24ce512))


### Refactoring

* **oma-backend:** each example file stands in one text only ([732233b](https://github.com/first-fluke/oh-my-agent/commit/732233b7a4e4af2cf4788c462af2cee42bee56c3))
* **oma-refactor:** a quarter of the text does the same work ([b2950e3](https://github.com/first-fluke/oh-my-agent/commit/b2950e3d66c4fd87ff866a76b30b6c1a4b6dc5b1))
* **skills:** four code skills begin with the work instead of a form ([32e6619](https://github.com/first-fluke/oh-my-agent/commit/32e6619fa26738f25fbcb3a04ba3e4c691839c1a))

## [28.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.5.0...cli-v28.6.0) (2026-12-25)


### Features

* **goal:** oma goal cycle says whether a review round is left ([8bef58a](https://github.com/first-fluke/oh-my-agent/commit/8bef58a56c356b0cde257b0fbddc4185bc3294f8))
* **hooks:** a reviewing role can no longer edit the project ([b11d527](https://github.com/first-fluke/oh-my-agent/commit/b11d527b226440fe053fb115880e6dd412adff5d))
* **image:** say what each image service can do in oma image doctor ([c6f585d](https://github.com/first-fluke/oh-my-agent/commit/c6f585df491853c86a043b0b4bc9b7fb2a97277a))
* **skills:** let the check of an evaluation task read the answer ([cc0b019](https://github.com/first-fluke/oh-my-agent/commit/cc0b01942ccfe7e4e08d4eba7971cd2c04e36400))
* **slide:** the text of an exported PPTX can be edited ([99c7423](https://github.com/first-fluke/oh-my-agent/commit/99c74235ed7d56889efb9d7230612aeb833af4ce))


### Bug Fixes

* **doctor:** report the skills that the plugin and oma install both bring ([1cfd292](https://github.com/first-fluke/oh-my-agent/commit/1cfd2927767753aa5e5ce5992c7261921f9828e4))
* **plugin:** put back the workflow commands and the engineer role that a release removed ([119253c](https://github.com/first-fluke/oh-my-agent/commit/119253ca470bf50f49a886fad582c2b52d92d638))
* repair the small faults that turned up beside other findings ([395d68c](https://github.com/first-fluke/oh-my-agent/commit/395d68c19acb10953034a28dab7f78b65830302d))
* **skills:** let a skill be as short as it can be ([75523ce](https://github.com/first-fluke/oh-my-agent/commit/75523cec03e467f7918c90cf98f496c76d06b99a))
* **skills:** outside skills run at the version that was read, not at the newest one ([e1549d7](https://github.com/first-fluke/oh-my-agent/commit/e1549d76d4c3847c2f5b62532079030fc03545d5))
* **workflows:** a run has one session number ([14b1dde](https://github.com/first-fluke/oh-my-agent/commit/14b1dde86ab6ff79962bd5215ac3586a3052037a))
* **workflows:** an agent reads its workflow or skill again after a context compaction ([360c796](https://github.com/first-fluke/oh-my-agent/commit/360c796d7473d4ae34f4826e3a2824ddef94a123))

## [28.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.4.0...cli-v28.5.0) (2026-12-25)


### Features

* **codex:** let Codex list skills with their descriptions again ([f510db1](https://github.com/first-fluke/oh-my-agent/commit/f510db12f827f97c7d742589a2d2e368dfbadaf3))
* **mcp:** write a server with an address for every host in its form ([5b1d125](https://github.com/first-fluke/oh-my-agent/commit/5b1d125673fd5cacbf0a0e5192be91742d4c65a2))
* **oma-mode:** an engineer role takes a change that needs several skills ([a43994d](https://github.com/first-fluke/oh-my-agent/commit/a43994d45e777bd0ec0249dcf78e6395e11aa359))
* **plugin:** offer the workflow commands from the first session ([29c577e](https://github.com/first-fluke/oh-my-agent/commit/29c577e1249560258fb06b5ebc5ad75615f4a183))
* **stack:** find a project's languages and frameworks with oma stack detect ([d059462](https://github.com/first-fluke/oh-my-agent/commit/d05946276d7a93d604e12d70ed5fee536f2c36f8))
* **ultrawork:** a check shows that each due review ran on its own ([60dae74](https://github.com/first-fluke/oh-my-agent/commit/60dae740b18dc252c7cac544f922215302e32314))
* **voice:** oma voice say and transcribe make files over Voicebox or VoiceStudio ([69b5828](https://github.com/first-fluke/oh-my-agent/commit/69b58283db4d12bde53c895880da42ae1df6d04d))


### Bug Fixes

* **cli:** name --session-id where messages asked for a removed option ([44d3e3b](https://github.com/first-fluke/oh-my-agent/commit/44d3e3b4641d29045a7c568f2f9504443395b8eb))
* **cursor:** hooks and roles also run in its new terminal program ([70976b2](https://github.com/first-fluke/oh-my-agent/commit/70976b29dbb7cd842121f5d24b56832aec2f319d))
* **oma-mobile:** the Flutter examples work with go_router 18 ([4656d40](https://github.com/first-fluke/oh-my-agent/commit/4656d402c5a12a14b16f83af14c7cbe0c2bd80c8))
* **skills:** scroll videos and GSAP use the skill version that was read ([c464d00](https://github.com/first-fluke/oh-my-agent/commit/c464d00bc6f9bf1c3a476f6b921818f29c996392))
* **ultrawork:** the size and the kind of a change decide which of the ten reviews run ([456e93d](https://github.com/first-fluke/oh-my-agent/commit/456e93de9d890e95e1f032ef5b94420ff343ae6d))


### Refactoring

* **oma-frontend:** a visual effect reads only the guide it needs ([0ca1267](https://github.com/first-fluke/oh-my-agent/commit/0ca1267735720f4bea5c3839f619c150bfdc8fe9))
* **oma-mode:** one table picks the route, and every round runs every check ([d0fdcba](https://github.com/first-fluke/oh-my-agent/commit/d0fdcbadfb8ada1405b72e1ce7ee9cf722dbe6f4))
* **review:** /review uses the checklist of oma-qa and says where its report is ([68d21ca](https://github.com/first-fluke/oh-my-agent/commit/68d21ca7233cc2f2a669e7214fed78d17514fe5c))

## [28.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.3.0...cli-v28.4.0) (2026-12-24)


### Features

* **oma-mode:** a judge role decides completion, and a sixth judgment fails ([820d3fd](https://github.com/first-fluke/oh-my-agent/commit/820d3fdf8df33e49ffe23bb79731c85e66cc9531))


### Bug Fixes

* **hooks:** the guards and hints of OMA take effect in Grok ([2b058e3](https://github.com/first-fluke/oh-my-agent/commit/2b058e3940da5b403cc603436e1d484e185b1c64))
* **image:** make one picture with one vendor, and name what it costs ([87648c0](https://github.com/first-fluke/oh-my-agent/commit/87648c0a1bf33fa28ab6b7f773d446b2023eb7e8))
* **skills:** keep an evaluation alive when a CLI gets its task late ([a88b2f1](https://github.com/first-fluke/oh-my-agent/commit/a88b2f190ff2ea2b17a5f063294778c9832a42a9))


### Refactoring

* **oma-slide:** the first slide needs half as much reading ([d2a885b](https://github.com/first-fluke/oh-my-agent/commit/d2a885b1590f0da7839417e36edf9b39fe61a55b))
* **skills:** the shared documents keep what only OMA knows ([712b7f9](https://github.com/first-fluke/oh-my-agent/commit/712b7f9daeb9251711b566d00db8908707fe8a2a))
* **workflows:** /debug, /plan and /brainstorm start from their skill and keep only the order ([a1c78f5](https://github.com/first-fluke/oh-my-agent/commit/a1c78f5796a5ce746d7f23ce5909d873af9144d1))

## [28.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.2.0...cli-v28.3.0) (2026-12-24)


### Features

* **code:** oma code hotspots ranks the code to refactor first ([571684c](https://github.com/first-fluke/oh-my-agent/commit/571684c6e9a7c0ce71b268933008d13c4754e161))
* **documents:** read Office files, and read Korean and English scans without a server ([9c7cd9d](https://github.com/first-fluke/oh-my-agent/commit/9c7cd9d32faf8f79f4ed2525e94e28c736080713))
* **observability:** show how slow, how big and how faulty the model calls of an app are ([7ac3062](https://github.com/first-fluke/oh-my-agent/commit/7ac3062f4fe4663233ed1d7f57c5487c87e2e134))
* **oma-dev-workflow:** offer hk to projects that have no hook manager ([093ce89](https://github.com/first-fluke/oh-my-agent/commit/093ce89535671ef739c6887b62ebb5165f0d23e3))
* **skills:** compare two texts of a skill, also on tasks with real work ([3549129](https://github.com/first-fluke/oh-my-agent/commit/3549129155732b82e0d3c121653301afc82c4eb4))
* **verify:** check what refactor, db, docs, terraform and architecture work leaves behind ([be00fe0](https://github.com/first-fluke/oh-my-agent/commit/be00fe08fcea62dabdf9ff559ae81da7ca7d8935))


### Bug Fixes

* **claude:** ask again before bun run and bunx tsx ([b1f56cb](https://github.com/first-fluke/oh-my-agent/commit/b1f56cb00f3fb691108404372432e43e0b7c3c94))
* **db:** say in the skill that a new migration needs a way back ([4c85a81](https://github.com/first-fluke/oh-my-agent/commit/4c85a81ff25326a95e8d86007d4e29fca6b82196))
* **docs:** say that OMA is not measured yet instead of ranking it first ([fcb522a](https://github.com/first-fluke/oh-my-agent/commit/fcb522ad98745d6b14e7e284b30e6bb18311fecb))
* **hooks:** end or pause a workflow when the user says so ([5189c8f](https://github.com/first-fluke/oh-my-agent/commit/5189c8f4edb1b837fa616cc6e5e9d7a985ac0279))
* **hooks:** guards stop filters and quoted text no more, and let reviewers run ([0f5f984](https://github.com/first-fluke/oh-my-agent/commit/0f5f984c71f1808bf4b8d95d187617864d4defef))
* **hooks:** shorten test output only for commands that run tests ([58024e1](https://github.com/first-fluke/oh-my-agent/commit/58024e118eac9377c778297dcd9fcc13164b9d56))
* **hooks:** start, end and hint by what the prompt asks ([4f43369](https://github.com/first-fluke/oh-my-agent/commit/4f433690da833cbe452356cff3f7df01f68fd17f))
* **observability:** a database outage no longer takes out all pods, and logs are cleaned too ([87d8a9e](https://github.com/first-fluke/oh-my-agent/commit/87d8a9edb0113630395ad2d040a83cbaf2e8de93))
* **observability:** the first setup delivers logs and metrics, and mesh queries find their spans ([bd810c2](https://github.com/first-fluke/oh-my-agent/commit/bd810c26b3504d55f068a55d3b9c045b12391408))
* **skills:** a skill installed alone brings the rule file it points to ([e6baca7](https://github.com/first-fluke/oh-my-agent/commit/e6baca713828b49f4c6de11b4cae36b76792d0af))
* **skills:** explanations and architecture work also search while the code search tool is down ([5561ca2](https://github.com/first-fluke/oh-my-agent/commit/5561ca2ff8e49b41256290dbcd62d03c85cb8ca9))
* **skills:** history commands no longer download old files one by one ([350ffb1](https://github.com/first-fluke/oh-my-agent/commit/350ffb13faf29733d5bb7b9bec16472876e558f0))
* **ultrawork:** every phase ends at a limit, and the workflow is /work plus ten reviews ([783fecc](https://github.com/first-fluke/oh-my-agent/commit/783fecc5107521a9e84cf82dccb36fe69120bc58))
* **video:** put the narration and the pictures of a run into its video ([b300ef2](https://github.com/first-fluke/oh-my-agent/commit/b300ef2089d31a7931d4133f06cf05000100cc10))
* **work:** later agents get the finished work of earlier ones, by one set of rules ([4937f19](https://github.com/first-fluke/oh-my-agent/commit/4937f1961ac7d35f26cf60c49a77df5a8d87df13))


### Refactoring

* **agents:** each role gets the shared rules from one line that oma adds ([0a4faad](https://github.com/first-fluke/oh-my-agent/commit/0a4faadeab88cf7443b8eec59e6db0748bdae5b9))
* **docs:** the docs workflow says in one table what each mode does ([2ffabd4](https://github.com/first-fluke/oh-my-agent/commit/2ffabd4171fceabccd7bd6269e2483a0b33f6b09))
* **hooks:** the merge check has a file of its own ([14eb23f](https://github.com/first-fluke/oh-my-agent/commit/14eb23f4f5155fd5d5c46eaa2968e4ed942d29ad))
* **oma-dev-workflow:** the guides leave out what mise and Release Please document themselves ([0623f73](https://github.com/first-fluke/oh-my-agent/commit/0623f732c8db318791fd9c2a4a5434a94ed61f86))
* **oma-refactor:** the rules of a refactoring stand without the theory around them ([ce282f2](https://github.com/first-fluke/oh-my-agent/commit/ce282f2e1941f2facfeb0e3da647700520fb323a))
* **oma-scm:** the merge risk guide is about the risk, not about the inside of a hook ([e7cb384](https://github.com/first-fluke/oh-my-agent/commit/e7cb384a7eb2d139fc74167c59880ed361f88ae1))
* **rules:** the language rule that every session reads is three items long ([69b4139](https://github.com/first-fluke/oh-my-agent/commit/69b4139ae2ed9080018155bd9f88d329cd8a0792))
* **skills:** one document holds the rules for experiments and lessons ([6fad2d8](https://github.com/first-fluke/oh-my-agent/commit/6fad2d8659258c13139fd33cd57485747ec2d9fa))
* **skills:** one document says what to do when the run itself is in trouble ([2f13212](https://github.com/first-fluke/oh-my-agent/commit/2f13212475dfa95acafb1caf963cdf07d2f8081e))

## [28.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.1.4...cli-v28.2.0) (2026-12-24)


### Features

* **design:** write DESIGN.md in the format Google published ([b0aaa48](https://github.com/first-fluke/oh-my-agent/commit/b0aaa4899047ee817caafcc36d04cb9fee3e51e3))
* **recap:** recap the days from --since to --until ([773e22b](https://github.com/first-fluke/oh-my-agent/commit/773e22bf2a57312d4df1dfe5a845d2b071d83e9b))
* **scholar:** cite a paper and hand sources to a draft in one table ([7aee5d9](https://github.com/first-fluke/oh-my-agent/commit/7aee5d90de06f695f897cbc32ffd41d8230cce6a))
* **security:** connect Cloudflare's security-audit skill at one reviewed commit ([0a968ef](https://github.com/first-fluke/oh-my-agent/commit/0a968ef75518fe2c9e72330ac99e47c46d81be41))


### Bug Fixes

* **oma-refactor:** refactoring goes on to the end and starts with the code that needs it most ([1a95067](https://github.com/first-fluke/oh-my-agent/commit/1a9506740782509995f2448d0972c8a7d67e24b4))
* **skills:** agents can search the project while the code search tool is down ([5e8e7f1](https://github.com/first-fluke/oh-my-agent/commit/5e8e7f14e6f1a87a65d3efb09d6660773c58049a))
* **skills:** evaluation tasks accept every right answer and no wrong one ([94bb556](https://github.com/first-fluke/oh-my-agent/commit/94bb556bbab28b0fce35e1f14e1daca0b5baec8c))
* **skills:** evaluations say how sure they are and which model ran ([45860f0](https://github.com/first-fluke/oh-my-agent/commit/45860f0f82a8f754ed22f4b165c67e22ad9a717b))
* **skills:** name correctness in qa-reviewer and update the CI sample versions ([32052d0](https://github.com/first-fluke/oh-my-agent/commit/32052d01d2ed46d749cdbbc1a190c71dd462ff6a))
* **verify:** check every role and blame no agent for another's files ([928dc8b](https://github.com/first-fluke/oh-my-agent/commit/928dc8b732436c60888e2db10b00359bc377a922))


### Refactoring

* **agents:** refactor-engineer leaves the procedure to oma-refactor ([5b8a2ff](https://github.com/first-fluke/oh-my-agent/commit/5b8a2fff12f22d7f3d6f79fc00d601d93fd40eb8))
* **architecture:** each analysis method is explained in one place ([02db67d](https://github.com/first-fluke/oh-my-agent/commit/02db67db27d4c106980b075691c997eba6f63c05))
* **architecture:** the workflow names the documents instead of repeating them ([2701105](https://github.com/first-fluke/oh-my-agent/commit/2701105938c4096b059ba60354c520d9701f06aa))
* **observability:** one table names the guide for a question ([98ac776](https://github.com/first-fluke/oh-my-agent/commit/98ac776df01262579a98fc9802ca4a98fb19edc2))
* **observability:** the list of mistakes has one line for each mistake ([b7c2bbe](https://github.com/first-fluke/oh-my-agent/commit/b7c2bbe9bb03279010d3f2c4d59af6f8c26f8982))
* **oma-debug:** one document holds the debug steps ([08e6ed9](https://github.com/first-fluke/oh-my-agent/commit/08e6ed9de520016bec1d8d141a3e5c0b8e30258f))
* **video:** the workflow keeps the order and leaves formats and tables to oma-video ([cbac084](https://github.com/first-fluke/oh-my-agent/commit/cbac084572307be3eb7c3327ffb5929e5d1b16a7))

## [28.1.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.1.3...cli-v28.1.4) (2026-12-24)


### Bug Fixes

* **agents:** give agents the tools of the session, and no reviewer an edit tool ([450810e](https://github.com/first-fluke/oh-my-agent/commit/450810ef6129c0cbf0c5cbc3d04081540eb1f25d))
* **architecture:** stakeholder agents start as Orca workers inside Orca ([53867e5](https://github.com/first-fluke/oh-my-agent/commit/53867e5d56cf142eec004fd192fe344bdf4e0669))
* **hooks:** let a persistent workflow wait for its workers ([cd77de4](https://github.com/first-fluke/oh-my-agent/commit/cd77de41c26a4564d1ae0374926b53893ba020b6))
* **link:** link skills and commands into a fresh checkout ([6c20d27](https://github.com/first-fluke/oh-my-agent/commit/6c20d275b537ddca0f6af63ba83105616635b2ec))
* **observability:** the Collector examples start and collect, and answers contain the files ([d9312fc](https://github.com/first-fluke/oh-my-agent/commit/d9312fcf20c7889185c8ea849333c4df6ccf6c20))
* **oma-dev-workflow:** hooks from mise.toml install beside OMA's own hook and stay current ([a159da8](https://github.com/first-fluke/oh-my-agent/commit/a159da832a970c8fea199789920ef305b22f640b))
* **skills:** keep a week's recap in that week and write papers in their language ([8f3bc9e](https://github.com/first-fluke/oh-my-agent/commit/8f3bc9ec5daa5725007866a7a1913178e5ddc0bc))
* **slide:** keep titles, lists, tables and notes when a PowerPoint file is imported ([276693b](https://github.com/first-fluke/oh-my-agent/commit/276693be793024907c95a9f9ce6113b0f6006391))


### Refactoring

* **frontend:** say the proxy.ts and design review advice once ([f0744db](https://github.com/first-fluke/oh-my-agent/commit/f0744dbcd3df54281d680fab5b6310346d3994e3))
* **mobile:** load only the platform rules of the platform in use ([6d1bed4](https://github.com/first-fluke/oh-my-agent/commit/6d1bed4ebdaccd0e1ed428594d1541b68e8291d0))
* **qa:** the test-smell guide is short, and --explain says what a smell means ([b9b2e53](https://github.com/first-fluke/oh-my-agent/commit/b9b2e539b985a7a1148fe39d5a5e719ee591e551))
* **security:** scan results follow a short contract, not a 28 KB schema ([a2b7f8a](https://github.com/first-fluke/oh-my-agent/commit/a2b7f8ae46e5ffc2bfbd69e312d963e1eb2cc5da))
* **tf-infra:** the Terraform rules stand in SKILL.md only ([73ac2e9](https://github.com/first-fluke/oh-my-agent/commit/73ac2e9de7eab12c36104c7a7b9ec5aa407bf192))

## [28.1.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.1.2...cli-v28.1.3) (2026-12-24)


### Bug Fixes

* **agent:** say when a run does not count, and start Cursor with its CLI alone ([f34cee7](https://github.com/first-fluke/oh-my-agent/commit/f34cee7ca1ee013e39c9c3122795be1849acd57c))
* **agents:** debug, architecture and brainstorm instructions follow the shared rules ([65ab0ab](https://github.com/first-fluke/oh-my-agent/commit/65ab0abcc3b28ff5a39baee0915cbe0f7e6164c7))
* **convert:** keep HWP table columns and PDF list numbers as in the document ([3306025](https://github.com/first-fluke/oh-my-agent/commit/33060258205fad44250d7631deab02cedb8bbc72))
* **docs:** fail a docs check that found nothing to read ([87a0229](https://github.com/first-fluke/oh-my-agent/commit/87a0229ca337ee0832e3712bb87e0146cdef4c2b))
* **frontend:** skills and rules give web and Angular advice that works today ([6cd2b43](https://github.com/first-fluke/oh-my-agent/commit/6cd2b43535dedf18b00af84790e02d371b4cbf3a))
* **market:** accept the engine's current brief and run its discovery steps ([5087ee2](https://github.com/first-fluke/oh-my-agent/commit/5087ee2b64359e9fa3cedeb619772c71b05fec34))
* **mobile:** keep each account's data apart and stay signed in offline ([9ba91be](https://github.com/first-fluke/oh-my-agent/commit/9ba91be585ae0eedc8896668793d8150b5fdb230))
* **mobile:** refresh keeps the list, and translations and iOS generator errors resolve ([30053f3](https://github.com/first-fluke/oh-my-agent/commit/30053f388ea9173700a18ddc9e9c5c77fb5e87e6))
* **models:** run agents on the model and effort that the config names ([c7ec7b9](https://github.com/first-fluke/oh-my-agent/commit/c7ec7b90680856fe9cdb24ee762bbdd48de33624))
* **observability:** alerts, SLO rules and canary checks fire when something breaks ([d2460b3](https://github.com/first-fluke/oh-my-agent/commit/d2460b36e7007e356846c8dd58fd06a91aeb19e4))
* **observability:** personal data stays out of the backend, and tenants stay apart ([18fd0d2](https://github.com/first-fluke/oh-my-agent/commit/18fd0d2391b474cae16f8b97e7476586953a646d))
* **oma-backend:** backend examples keep archived items archived and limit sign-ins ([0d9ee1f](https://github.com/first-fluke/oh-my-agent/commit/0d9ee1fc31be82d0e0a25e2cb5e738ee111b5941))
* **oma-mode:** name the files that broke a passed check, and route copy work to /unslop ([3577535](https://github.com/first-fluke/oh-my-agent/commit/357753501fa431b18c10bf817c76a1a23755d4e4))
* **qa:** the test audit flags fewer sound tests, and reviews rank by severity ([d3b2383](https://github.com/first-fluke/oh-my-agent/commit/d3b2383f18f01a72d4d25eebea3f14deac3706b0))
* **scholar:** find older papers and stop sending an e-mail to OpenAlex ([0819ac1](https://github.com/first-fluke/oh-my-agent/commit/0819ac11fbf6c0ac0f71f08b64df38afddbb8e7c))
* **security:** findings get a severity, and the checks run without paid tools ([22d9168](https://github.com/first-fluke/oh-my-agent/commit/22d91684be000510f171ec7ae478b8e2528e0bb3))
* **skills:** checks no longer pass raw SQL, broken indexes or skipped apps ([ceaa671](https://github.com/first-fluke/oh-my-agent/commit/ceaa671f86d2e9bf1030a13a5f38dd677797c898))
* **skills:** skill choice, context loading and /deepinit are described as they work ([93c3943](https://github.com/first-fluke/oh-my-agent/commit/93c39434b737fea0634ad27124fbb1d890218946))
* **tf-infra:** examples grant, block and run only what they claim ([a2a183a](https://github.com/first-fluke/oh-my-agent/commit/a2a183a96c84768bf9096c9afd60c2d8495fd3c7))
* **voice:** make audio files without playing them and send long text as it is ([313558d](https://github.com/first-fluke/oh-my-agent/commit/313558de1aacfeccaae7d0e0d8103b667451a125))
* **workflows:** the commands of a run work with parallel agents and several chats ([378f815](https://github.com/first-fluke/oh-my-agent/commit/378f8151842c62aff97068ab9f13134070934a66))


### Refactoring

* **agents:** keep only role rules in three definitions ([0feef89](https://github.com/first-fluke/oh-my-agent/commit/0feef89aabde0628c6126ad503fa32bdb598caec))
* **brainstorm:** the workflow owns the brainstorm steps ([d67d8e6](https://github.com/first-fluke/oh-my-agent/commit/d67d8e62d603141a637e9c50af316ec302c278d9))
* **pm:** show two short plan examples, with inputs for parallel tasks ([793e225](https://github.com/first-fluke/oh-my-agent/commit/793e225ccfe2fb9970e8d061ced2eb58d4f38af4))
* **workflows:** /schedule leaves the checks to the command ([56777a3](https://github.com/first-fluke/oh-my-agent/commit/56777a3575de5123159393d80e25999755b87b8d))

## [28.1.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.1.1...cli-v28.1.2) (2026-12-24)


### Bug Fixes

* **agents:** follow the session's model in Claude Code ([#1428](https://github.com/first-fluke/oh-my-agent/issues/1428)) ([68c3781](https://github.com/first-fluke/oh-my-agent/commit/68c37815a5659b36a06d0a16f8a953cc7753922f))

## [28.1.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.1.0...cli-v28.1.1) (2026-12-24)


### Bug Fixes

* **serena:** start the installed oma on Windows ([#1372](https://github.com/first-fluke/oh-my-agent/issues/1372)) ([ceda73e](https://github.com/first-fluke/oh-my-agent/commit/ceda73e4bb2091eeb7682ab6e497a0ca041a91d5))

## [28.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.18...cli-v28.1.0) (2026-12-24)


### Features

* **serena:** start Dart 3.13 when no version is set ([#1332](https://github.com/first-fluke/oh-my-agent/issues/1332)) ([a49a75c](https://github.com/first-fluke/oh-my-agent/commit/a49a75c6bd24e601a956cc16aba2b175e399ce30))


### Bug Fixes

* **serena:** tell Dart only about files that have changed ([#1331](https://github.com/first-fluke/oh-my-agent/issues/1331)) ([48462b0](https://github.com/first-fluke/oh-my-agent/commit/48462b0cd3f74aa833cc4494ef5ec0c08a60b098))

## [28.0.18](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.17...cli-v28.0.18) (2026-12-23)


### Bug Fixes

* **serena:** answer when code is also used outside the project ([#1324](https://github.com/first-fluke/oh-my-agent/issues/1324)) ([de04a6d](https://github.com/first-fluke/oh-my-agent/commit/de04a6d795522e26c578e139804d0a9864511074))
* **serena:** ask Dart again when a checkout makes it start over ([#1326](https://github.com/first-fluke/oh-my-agent/issues/1326)) ([2b85c82](https://github.com/first-fluke/oh-my-agent/commit/2b85c824e166d4a7bfd1b3f92ac72d91b1224143))
* **serena:** find keyword arguments and quoted names in Python ([#1327](https://github.com/first-fluke/oh-my-agent/issues/1327)) ([62c55d6](https://github.com/first-fluke/oh-my-agent/commit/62c55d621273648be68a55335b4db5355863699d))

## [28.0.17](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.16...cli-v28.0.17) (2026-12-23)


### Bug Fixes

* **update:** report serena correctly and keep the repository's own hooks and settings ([#1321](https://github.com/first-fluke/oh-my-agent/issues/1321)) ([9c4e568](https://github.com/first-fluke/oh-my-agent/commit/9c4e568b93069bf0bd26d9a88c543ae98926a0ca))

## [28.0.16](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.15...cli-v28.0.16) (2026-12-23)


### Bug Fixes

* **serena:** let exactly one session ask for the handshake ([#1318](https://github.com/first-fluke/oh-my-agent/issues/1318)) ([ce23f70](https://github.com/first-fluke/oh-my-agent/commit/ce23f70e70514b2b57a0908751b8dc5351b2595e))

## [28.0.15](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.14...cli-v28.0.15) (2026-12-23)


### Bug Fixes

* **serena:** end serena for a deleted worktree and hung language servers ([#1313](https://github.com/first-fluke/oh-my-agent/issues/1313)) ([033181e](https://github.com/first-fluke/oh-my-agent/commit/033181e18f775737a7bb7e513f5e11b03a6a3ab6))

## [28.0.14](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.13...cli-v28.0.14) (2026-12-23)


### Bug Fixes

* **serena:** turn usage reporting off by default ([#1312](https://github.com/first-fluke/oh-my-agent/issues/1312)) ([0788012](https://github.com/first-fluke/oh-my-agent/commit/0788012ec8064560743fa35fac0d8f889d29f96e))

## [28.0.13](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.12...cli-v28.0.13) (2026-12-23)


### Bug Fixes

* **serena:** keep serena off for every session that calls no tool ([#1307](https://github.com/first-fluke/oh-my-agent/issues/1307)) ([49feafe](https://github.com/first-fluke/oh-my-agent/commit/49feafe45ebbcf6f58e33cef80da7cc01ce191c5))

## [28.0.12](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.11...cli-v28.0.12) (2026-12-23)


### Bug Fixes

* **serena:** run the windows background tasks without a window ([#1303](https://github.com/first-fluke/oh-my-agent/issues/1303)) ([90fbbe4](https://github.com/first-fluke/oh-my-agent/commit/90fbbe49005fff1349b55c2347a03d634fa9bf0d))
* **state:** keep the result when windows holds the lock folder ([#1304](https://github.com/first-fluke/oh-my-agent/issues/1304)) ([2cf439a](https://github.com/first-fluke/oh-my-agent/commit/2cf439a71eac1e3fc2cef5fbc7af4b9881c9b11b))

## [28.0.11](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.10...cli-v28.0.11) (2026-12-23)


### Bug Fixes

* **test:** keep tests away from the real home and scheduler ([#1302](https://github.com/first-fluke/oh-my-agent/issues/1302)) ([8e1b377](https://github.com/first-fluke/oh-my-agent/commit/8e1b37789602a27f596b01e3a5f973f01cdf5024))

## [28.0.10](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.9...cli-v28.0.10) (2026-12-23)


### Bug Fixes

* **serena:** check dart projects on windows ([#1298](https://github.com/first-fluke/oh-my-agent/issues/1298)) ([7e22ebb](https://github.com/first-fluke/oh-my-agent/commit/7e22ebb21a74dd296dc9ba5286632a494bfb019f))
* **serena:** install the oma-dart-check launcher on windows ([#1300](https://github.com/first-fluke/oh-my-agent/issues/1300)) ([c13bcfb](https://github.com/first-fluke/oh-my-agent/commit/c13bcfb78e2df1fe8bb1b7174b774bb11286ae33))
* **serena:** skip the dart startup wait that cannot end ([#1299](https://github.com/first-fluke/oh-my-agent/issues/1299)) ([86395a7](https://github.com/first-fluke/oh-my-agent/commit/86395a77d8c9fb8c78e0760675efab65c1db9d05))

## [28.0.9](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.8...cli-v28.0.9) (2026-12-23)


### Bug Fixes

* **hooks:** stop all processes of a timed-out invariant on Windows ([#1294](https://github.com/first-fluke/oh-my-agent/issues/1294)) ([3336f9e](https://github.com/first-fluke/oh-my-agent/commit/3336f9ef1f5ff3f84649d20a6874b3bc7fe21b0b))
* **serena:** share stored handshake answers across tool list settings ([#1292](https://github.com/first-fluke/oh-my-agent/issues/1292)) ([3736ca3](https://github.com/first-fluke/oh-my-agent/commit/3736ca38749c32016c7dd810f5f4c577101e519c))

## [28.0.8](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.7...cli-v28.0.8) (2026-12-23)


### Bug Fixes

* **serena:** probe a started daemon once more after the deadline ([#1286](https://github.com/first-fluke/oh-my-agent/issues/1286)) ([93a1341](https://github.com/first-fluke/oh-my-agent/commit/93a134127b8928431d4ca0e1e1f20ff1c5b5c779))

## [28.0.7](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.6...cli-v28.0.7) (2026-12-23)


### Documentation

* **study:** record what R2 may load and how its model is pinned ([74a8776](https://github.com/first-fluke/oh-my-agent/commit/74a8776bcf7a5c4f74f5326399d88349d74d6264))

## [28.0.6](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.5...cli-v28.0.6) (2026-12-23)


### Documentation

* **study:** isolate the agents after the R1 smoke test ([#1288](https://github.com/first-fluke/oh-my-agent/issues/1288)) ([1aba569](https://github.com/first-fluke/oh-my-agent/commit/1aba569b7990a428696d76e066c1b218c2e91bfe))
* **study:** record the R1 smoke test and what it changed ([da82c10](https://github.com/first-fluke/oh-my-agent/commit/da82c10b0954a1db3288fb2431e46436bb920fde))

## [28.0.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.4...cli-v28.0.5) (2026-12-23)


### Documentation

* **study:** add the study runner and the install cutoff ([#1285](https://github.com/first-fluke/oh-my-agent/issues/1285)) ([eb42272](https://github.com/first-fluke/oh-my-agent/commit/eb4227234ba45229084a44c6f51d198635076739))
* **study:** record the install cutoff, the study runner and the effort level ([ca98e7a](https://github.com/first-fluke/oh-my-agent/commit/ca98e7ac583b3c93179580c6748beb41b3513394))
* **study:** record which checks ran without an agent ([271f75a](https://github.com/first-fluke/oh-my-agent/commit/271f75a5dd612e85f8e014e0a8f9841bd20b592d))

## [28.0.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.3...cli-v28.0.4) (2026-12-23)


### Documentation

* **study:** complete the oracle before the first agent run ([#1283](https://github.com/first-fluke/oh-my-agent/issues/1283)) ([6a93e2a](https://github.com/first-fluke/oh-my-agent/commit/6a93e2a05b6e2d0dd99d5c098ac4fa7063d502f6))
* **study:** record the held-out files, the clean copy and the contract order ([7703fd7](https://github.com/first-fluke/oh-my-agent/commit/7703fd7848acc9416eeecd1fa0350fd2e729fdba))

## [28.0.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.2...cli-v28.0.3) (2026-12-22)


### Documentation

* **study:** add the 16 task definitions ([#1204](https://github.com/first-fluke/oh-my-agent/issues/1204)) ([0c52399](https://github.com/first-fluke/oh-my-agent/commit/0c523999e866d3c05e801e345fdeff8984e9331f))
* **study:** apply the owner's decisions to the task contracts ([ea96810](https://github.com/first-fluke/oh-my-agent/commit/ea96810b8db61cb74fce393fab00bdae75119228))
* **study:** nest amendment 10 under its list number ([3890577](https://github.com/first-fluke/oh-my-agent/commit/389057736c87c2997ea48aaece44108a48e9e0b3))
* **study:** record how the contracts were reviewed ([4e64fa3](https://github.com/first-fluke/oh-my-agent/commit/4e64fa32d97b6cdbcdf4745b0fa5af685bcbac87))

## [28.0.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.1...cli-v28.0.2) (2026-12-22)


### Bug Fixes

* **update:** finish the update when AgentMemory is not ready ([#1279](https://github.com/first-fluke/oh-my-agent/issues/1279)) ([d1a3f19](https://github.com/first-fluke/oh-my-agent/commit/d1a3f19b42d784708dd460d9baa7497f9b255252))

## [28.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v28.0.0...cli-v28.0.1) (2026-12-22)


### Bug Fixes

* **install:** keep the saved vendors list with --yes ([a40aa5f](https://github.com/first-fluke/oh-my-agent/commit/a40aa5f3a74c02caba02b1eda8374941b1044b2e))

## [28.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.10.5...cli-v28.0.0) (2026-12-22)


### ⚠ BREAKING CHANGES

* **release:** releases no longer carry prompt-manifest.json, and the copy on main no longer changes. CLIs up to 26.0.1 read it to find new assets, so their `oma update` stops at the frozen version.
* **cli:** `oma verify triggers` is removed. Run the test cli/commands/verify/triggers.test.ts in the OMA repository instead.
* **cli:** `oma video generate --visual aigc` is removed. Use `--visual generate` or `--visual stock`. The key video.providers.pixelle is ignored and `oma doctor` names it; `default_visual: aigc` is read as auto.
* **cli:** schedule list --json no longer has malformedManifestEntries. Such rows are skipped on every read and leave the file with the next write.
* **cli:** `oma recap --tool gemini` and `oma memory import --source gemini` are gone. Gemini CLI is no longer a supported vendor. An unknown `--tool` name is now an error instead of an empty recap.
* **cli:** `oma bridge <url>` and OMA_BRIDGE_URL are gone. Point the MCP client at the URL itself.
* **agents:** `tools` in a file you wrote or changed under .agents/agents/, including its variants/, reach every host unchanged. Leave `tools` out to give the agent the host's default tools, or write the names your host uses.
* **cleanup:** `oma cleanup` no longer empties .gemini/antigravity/ in a project and no longer removes old pids.txt lists. Delete the folder by hand if you want it gone, and drop --yes from scripts: the command asks nothing.
* **agent:** oma retro --interactive is gone. Use oma retro; notes that were saved before stay in .serena/retrospectives.
* **agent:** without `-w`, `oma agent spawn` no longer reads monorepo configs to find a package. It starts in the first usual folder that exists, such as apps/web or apps/api. Pass `-w` for any other.
* **hooks:** with refactor_guard enabled, a stop checks the files git reports as changed. Files that were over the budget before the session count too. Projects without git are not checked.
* **hooks:** OMA_HOOK_DEDUP and OMA_HOOK_DEDUP_DIR are gone. A global hook does not run where the project registers its own oma hooks, even when the host has not trusted the project hooks yet. If you have a global install, run `oma --global update` once.
* **hooks:** hook scripts are no longer copied into .claude/hooks/oma and its siblings, and changes made to such a copy have no effect any more. The pi, OpenCode, Kilo and Command Code bridges need this CLI or a newer one.
* **cli:** the skill lab is removed: `oma skill matrix`, `optimize`, `meta-optimize`, `procedure`, `evolution-stats`, `promotions` and `rollback`, the whole `oma harness` group, `oma state heal-check` and `oma doctor --heal-check`. The doctor JSON has no selfHealing field, and session snapshots no longer announce skill promotions.

The migration steps are in [#1270](https://github.com/first-fluke/oh-my-agent/pull/1270).

### Refactoring

* **agent:** remove the guided retro and workspace guessing ([8b3a2f3](https://github.com/first-fluke/oh-my-agent/commit/8b3a2f309a16413d408047e0c5344635958d6c22))
* **agents:** write an agent's tools as they are ([58912a4](https://github.com/first-fluke/oh-my-agent/commit/58912a493202da4aef6d2e5e12290fa371b818ec))
* **cleanup:** stop deleting Gemini folders ([1c7cd15](https://github.com/first-fluke/oh-my-agent/commit/1c7cd1515b99149c56f6f8d3d3a1d3badb6c2181))
* **cli:** drop old schedule, recap and bridge inputs ([adb8f1b](https://github.com/first-fluke/oh-my-agent/commit/adb8f1bc217c20693d647f5cbbd7117b29e83171))
* **cli:** remove the skill lab ([b2196b4](https://github.com/first-fluke/oh-my-agent/commit/b2196b45884683533927281d12c1ff446307941c))
* **cli:** remove verify triggers and aigc video scenes ([5d4de05](https://github.com/first-fluke/oh-my-agent/commit/5d4de05d24f553531beff72ac57970637c71f5f8))
* **hooks:** run hooks without script copies ([6a98ca6](https://github.com/first-fluke/oh-my-agent/commit/6a98ca6511fb829d5a3985c4aae3b4bc4120d2b3))
* **release:** stop publishing prompt-manifest.json ([10fcd0c](https://github.com/first-fluke/oh-my-agent/commit/10fcd0cc18ae810fe2fa7863bf05a73b9180280f))

## [27.10.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.10.4...cli-v27.10.5) (2026-12-22)


### Bug Fixes

* **codex:** record hook trust next to a folder with brackets ([41c2400](https://github.com/first-fluke/oh-my-agent/commit/41c24006e07307827c4acbf235b4621e9e71048c))
* **config:** report settings that oma does not know ([bd5445c](https://github.com/first-fluke/oh-my-agent/commit/bd5445c474c6566e605c4842cc3387cbe8cb7eee))
* **deps:** drop the unused remark dependency ([7f3c8c3](https://github.com/first-fluke/oh-my-agent/commit/7f3c8c39082bcf4bebaa2db2ed95c0b3e0f1ea31))
* **docs:** list every doc in sync after a single-file verify ([7b3ac75](https://github.com/first-fluke/oh-my-agent/commit/7b3ac75895c233cb8e0782d44e025c968a73a0a0))
* **dsh:** follow the installed oh-my-agent release instead of 20.4.1 ([5e8a42a](https://github.com/first-fluke/oh-my-agent/commit/5e8a42a7aede9abc6b17adc81c4a06e44f0c2c33))
* **install:** find oh-my-opencode in a normal config ([3943826](https://github.com/first-fluke/oh-my-agent/commit/394382654a533b929360a563d598eff292ef7e4c))
* **install:** save Honcho settings where oma reads them ([9d61d39](https://github.com/first-fluke/oh-my-agent/commit/9d61d3956ee020ab719b50b132299757b0ec423c))
* **link:** keep the mode of a settings file ([bcf288b](https://github.com/first-fluke/oh-my-agent/commit/bcf288bb181e8ce9e31118d6b7af5f9c5e4c970e))
* **model:** accept the suggested model block and roles without a model ([9d4558e](https://github.com/first-fluke/oh-my-agent/commit/9d4558e74d922152759a22bc75137694ab064c50))
* **recap:** read Cursor chats above 1 MB ([569d7b4](https://github.com/first-fluke/oh-my-agent/commit/569d7b43176840b894738bebc9b5fa6f5ad19866))
* **skills:** measure context without a script that is not shipped ([40a3596](https://github.com/first-fluke/oh-my-agent/commit/40a35961a2d6383f25715553c77cfb6e75b8e741))
* **video:** stop charging for aigc scenes that are only placeholders ([4e78c86](https://github.com/first-fluke/oh-my-agent/commit/4e78c8654796a55ecc5173dc24c5e87bb846cbcf))


### Refactoring

* **cli:** simplify agent, state, recap, retro and git code ([a2dc287](https://github.com/first-fluke/oh-my-agent/commit/a2dc2872b06e5dd2aa97d31a67dba9c6dfd596c8))
* **cli:** simplify docs, search, slide, video and verify ([9938d52](https://github.com/first-fluke/oh-my-agent/commit/9938d520c27da02259ffdb453d7316334d5a5ec1))
* **cli:** simplify schedules, memory commands and Serena setup ([bd3f170](https://github.com/first-fluke/oh-my-agent/commit/bd3f17032f19ac437275d950a0b6d34226a75f18))
* **cli:** simplify skill evaluation, lint and doctor ([c48a40c](https://github.com/first-fluke/oh-my-agent/commit/c48a40ca7f0b281b3e709c1318b7db103ea4f36b))
* **install:** share steps and drop unused code in install and update ([cb7b67f](https://github.com/first-fluke/oh-my-agent/commit/cb7b67f3a0930952ab530d44f0f46d7f9f67b557))
* **link:** simplify migrations, link and host settings ([9501408](https://github.com/first-fluke/oh-my-agent/commit/9501408e8806803a1d3d1c4fa07429caa1ff5573))
* **scripts:** share the plugin export, release and benchmark steps ([c1f07aa](https://github.com/first-fluke/oh-my-agent/commit/c1f07aa9f2814cac6a7d2a1ceebe4c2490ebd543))

## [27.10.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.10.3...cli-v27.10.4) (2026-12-22)


### Refactoring

* **hooks:** run handlers only inside the CLI and drop the duplicated hook code ([#1259](https://github.com/first-fluke/oh-my-agent/issues/1259)) ([86c3da8](https://github.com/first-fluke/oh-my-agent/commit/86c3da8fed8250eaafeb43ade81fb41e2c0a3ee9))

## [27.10.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.10.2...cli-v27.10.3) (2026-12-22)


### Bug Fixes

* **agent:** accept multi-line prompts and find the plan of isolated runs ([#1241](https://github.com/first-fluke/oh-my-agent/issues/1241)) ([e944cc8](https://github.com/first-fluke/oh-my-agent/commit/e944cc8c4ab02165a8013ad47669b03e112ff744))
* **agent:** keep hold of agent processes on busy and Windows machines ([#1251](https://github.com/first-fluke/oh-my-agent/issues/1251)) ([6cea014](https://github.com/first-fluke/oh-my-agent/commit/6cea014d4f74a2eb565ae00f6fd8e0ca890e798d))
* **cli:** correct what stats, retro and cleanup report ([#1250](https://github.com/first-fluke/oh-my-agent/issues/1250)) ([70ac3fd](https://github.com/first-fluke/oh-my-agent/commit/70ac3fd0e9d605ebfb4853ba9fdd1d017bd3545f))
* **hooks:** close the gaps in the secret guard, merge gate, workflows and test filter ([#1244](https://github.com/first-fluke/oh-my-agent/issues/1244)) ([ff636f8](https://github.com/first-fluke/oh-my-agent/commit/ff636f82f291b0127e7c71c7a0bbae8f6cc327df))
* **install:** never delete files that only share a name with another tool ([#1232](https://github.com/first-fluke/oh-my-agent/issues/1232)) ([0c0f9f6](https://github.com/first-fluke/oh-my-agent/commit/0c0f9f6d8ca1b58fddfde93c8c1906185617cfa0))
* **kiro:** write MCP servers to the file Kiro reads ([#1242](https://github.com/first-fluke/oh-my-agent/issues/1242)) ([c7b5c93](https://github.com/first-fluke/oh-my-agent/commit/c7b5c9307af72d3fe0bca57c70b33713abe8bae7))
* **memory:** back up the folder AgentMemory really stores its data in ([#1231](https://github.com/first-fluke/oh-my-agent/issues/1231)) ([8990de0](https://github.com/first-fluke/oh-my-agent/commit/8990de04d516a07dfd5db43e8c7a0973e3f9795e))
* **memory:** import Gemini and Cursor conversations again ([#1236](https://github.com/first-fluke/oh-my-agent/issues/1236)) ([cf8dbe6](https://github.com/first-fluke/oh-my-agent/commit/cf8dbe661cf49562ac89ee213b022d47e24c93ae))
* **recap:** read the folders CLAUDE_CONFIG_DIR and CODEX_HOME name ([#1249](https://github.com/first-fluke/oh-my-agent/issues/1249)) ([2e83153](https://github.com/first-fluke/oh-my-agent/commit/2e831530c43098fa2818258ce6a38360e7a27705))
* **serena:** start serena and language servers on use and stop them when idle ([#1228](https://github.com/first-fluke/oh-my-agent/issues/1228)) ([fd17b30](https://github.com/first-fluke/oh-my-agent/commit/fd17b30cc9405e0aff08fb2e2ff4d1402d2b6879))
* **skills:** let Codex run skill evaluations again ([#1248](https://github.com/first-fluke/oh-my-agent/issues/1248)) ([c159bd6](https://github.com/first-fluke/oh-my-agent/commit/c159bd6f41a94222cd234c7eefef208b72eb5998))
* **uninstall:** remove the hooks, agents and services oma installed ([#1253](https://github.com/first-fluke/oh-my-agent/issues/1253)) ([a25c41b](https://github.com/first-fluke/oh-my-agent/commit/a25c41b97769632dcba0077668a9473eb1ea4f13))
* **update:** stop downloading the installed release again ([#1256](https://github.com/first-fluke/oh-my-agent/issues/1256)) ([18be26a](https://github.com/first-fluke/oh-my-agent/commit/18be26acf3952de9883b8b08c15b9efc7291d26f))


### Refactoring

* **agents:** write agent and rule files on one path ([#1252](https://github.com/first-fluke/oh-my-agent/issues/1252)) ([677f9fd](https://github.com/first-fluke/oh-my-agent/commit/677f9fda3ffa2522bb3cf2c063ea3ddbee65b609))
* **migrations:** remove retired files from one table ([#1247](https://github.com/first-fluke/oh-my-agent/issues/1247)) ([02a7fc1](https://github.com/first-fluke/oh-my-agent/commit/02a7fc122ab4c164c5d5757068347f50b44b9190))

## [27.10.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.10.1...cli-v27.10.2) (2026-12-22)


### Bug Fixes

* **agent:** stop leaking Codex effort and dropping Kiro and Kimi models ([#1238](https://github.com/first-fluke/oh-my-agent/issues/1238)) ([fe9e8bd](https://github.com/first-fluke/oh-my-agent/commit/fe9e8bd40d013d0293ed68970aeec499b3c84679))
* **doctor:** report real issues, project MCP files and profile JSON ([#1254](https://github.com/first-fluke/oh-my-agent/issues/1254)) ([1c8bd13](https://github.com/first-fluke/oh-my-agent/commit/1c8bd133b6d0bd5e802893d20d1de6568ad6a900))
* **link:** keep the user's own links and stop starting git per skill ([#1239](https://github.com/first-fluke/oh-my-agent/issues/1239)) ([29d4c60](https://github.com/first-fluke/oh-my-agent/commit/29d4c60183507f6cea380c0b9ff4f8df16e80670))
* **schedule:** register hourly and daily periods on Linux and Windows ([#1233](https://github.com/first-fluke/oh-my-agent/issues/1233)) ([91f0f27](https://github.com/first-fluke/oh-my-agent/commit/91f0f279c71b4e2a4ebf52c127b9fa6f07b13126))
* **serena:** read the documented reaper keys and name Windows projects correctly ([#1240](https://github.com/first-fluke/oh-my-agent/issues/1240)) ([3f8c135](https://github.com/first-fluke/oh-my-agent/commit/3f8c13588ff9a0635bed38304e72f4632ff4465d))
* **skills:** reject unknown checkers and keep --json output clean ([#1243](https://github.com/first-fluke/oh-my-agent/issues/1243)) ([7fce9bf](https://github.com/first-fluke/oh-my-agent/commit/7fce9bf8168c6bf1985589f3094e9cc45244af88))

## [27.10.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.10.0...cli-v27.10.1) (2026-12-22)


### Bug Fixes

* **update:** keep the user's own .agents/eval files ([#1230](https://github.com/first-fluke/oh-my-agent/issues/1230)) ([a830b0c](https://github.com/first-fluke/oh-my-agent/commit/a830b0cf36c46c8c7f2c7a206e3a944f7a8e3570))

## [27.10.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.9.0...cli-v27.10.0) (2026-12-21)


### Features

* **skills:** add dart tests to the serena repl test-smell audit ([#1225](https://github.com/first-fluke/oh-my-agent/issues/1225)) ([9c5a2cb](https://github.com/first-fluke/oh-my-agent/commit/9c5a2cb0ae2c773d0a9136094ce8f94efffb6f45))

## [27.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.8.1...cli-v27.9.0) (2026-12-21)


### Features

* **skills:** add a serena repl test-smell audit to oma-qa ([#1221](https://github.com/first-fluke/oh-my-agent/issues/1221)) ([a71934d](https://github.com/first-fluke/oh-my-agent/commit/a71934d45b653a07237be86954fbcfb6a1546ae6))

## [27.8.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.8.0...cli-v27.8.1) (2026-12-21)


### Refactoring

* **scripts:** replace runtime assert calls with invariant checks ([#1216](https://github.com/first-fluke/oh-my-agent/issues/1216)) ([296a298](https://github.com/first-fluke/oh-my-agent/commit/296a298b43202d448cf2648c285efc9f1a6dcade))

## [27.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.7.1...cli-v27.8.0) (2026-12-20)


### Features

* **cli:** turn off Command Code commit trailers ([#1208](https://github.com/first-fluke/oh-my-agent/issues/1208)) ([2f4c0e2](https://github.com/first-fluke/oh-my-agent/commit/2f4c0e29413f21d947ee3e3e64b315aa3a9354fe))

## [27.7.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.7.0...cli-v27.7.1) (2026-12-20)


### Bug Fixes

* change the license to MITNC-1.0 ([1407d41](https://github.com/first-fluke/oh-my-agent/commit/1407d41634762aa97da1f66a18309772071a1e47))

## [27.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.6.4...cli-v27.7.0) (2026-12-19)


### Features

* **hooks:** report and update an oma CLI older than the project ([#1199](https://github.com/first-fluke/oh-my-agent/issues/1199)) ([2fbb239](https://github.com/first-fluke/oh-my-agent/commit/2fbb23950ab2cef0ee1d18f78572c4a67d92dd0f))

## [27.6.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.6.3...cli-v27.6.4) (2026-12-19)


### Bug Fixes

* **update:** refuse to downgrade project assets with an older CLI ([#1198](https://github.com/first-fluke/oh-my-agent/issues/1198)) ([1cd23d8](https://github.com/first-fluke/oh-my-agent/commit/1cd23d8d1310387921e16e2ec7c76d8cf847bd65))

## [27.6.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.6.2...cli-v27.6.3) (2026-12-19)


### Documentation

* **study:** record the change selection ([48e20c6](https://github.com/first-fluke/oh-my-agent/commit/48e20c6762eb81589243329554f7fbf9c439f2d5))
* **study:** record the change selection ([13b9ad9](https://github.com/first-fluke/oh-my-agent/commit/13b9ad9dfaaba99c5c0dbc8674b1062872036947))

## [27.6.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.6.1...cli-v27.6.2) (2026-12-19)


### Documentation

* add the verified-workflow study design ([#1193](https://github.com/first-fluke/oh-my-agent/issues/1193)) ([11a3430](https://github.com/first-fluke/oh-my-agent/commit/11a3430dffee726671431daa2f215743d95c1ac9))

## [27.6.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.6.0...cli-v27.6.1) (2026-12-19)


### Bug Fixes

* **serena:** trust projects before the first session on a new install ([#1190](https://github.com/first-fluke/oh-my-agent/issues/1190)) ([3b979e0](https://github.com/first-fluke/oh-my-agent/commit/3b979e02123e54ed517019a767e1cbe4a8e2e721))

## [27.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.5.0...cli-v27.6.0) (2026-12-19)


### Features

* **serena:** trust all projects by default with an opt-out ([#1183](https://github.com/first-fluke/oh-my-agent/issues/1183)) ([29c6800](https://github.com/first-fluke/oh-my-agent/commit/29c6800bb4502d247482ff4e84ecb511ff944115))

## [27.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.4.6...cli-v27.5.0) (2026-12-19)


### Features

* **serena:** explain a failed daemon start and a missing cleanup timer ([#1182](https://github.com/first-fluke/oh-my-agent/issues/1182)) ([0a13e10](https://github.com/first-fluke/oh-my-agent/commit/0a13e1031ef587b55a9a7c931c740ef77b0aae61))

## [27.4.6](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.4.5...cli-v27.4.6) (2026-12-19)


### Bug Fixes

* **serena:** make the bridge fail open and recover a dead daemon ([#1179](https://github.com/first-fluke/oh-my-agent/issues/1179)) ([1200fb8](https://github.com/first-fluke/oh-my-agent/commit/1200fb8e92f4e9e5bc7a8d7fab7c58a998f5b211))

## [27.4.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.4.4...cli-v27.4.5) (2026-12-19)


### Bug Fixes

* **serena:** guard the Python adapter against upstream renames ([#1178](https://github.com/first-fluke/oh-my-agent/issues/1178)) ([1e21d53](https://github.com/first-fluke/oh-my-agent/commit/1e21d539886e4150592590187c1ed98abfda2bdf))

## [27.4.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.4.3...cli-v27.4.4) (2026-12-18)


### Documentation

* add maintainer follow CTA to README ([e2601de](https://github.com/first-fluke/oh-my-agent/commit/e2601dead5e2dfdaf609cbc630ff3bc47a7b0e07))

## [27.4.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.4.2...cli-v27.4.3) (2026-12-18)


### Bug Fixes

* **schedule:** launch oma through a stable bin and repair Windows tasks on update ([#1175](https://github.com/first-fluke/oh-my-agent/issues/1175)) ([83e5c33](https://github.com/first-fluke/oh-my-agent/commit/83e5c331611630b5fbc0c10e3e770621c5987f42))

## [27.4.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.4.1...cli-v27.4.2) (2026-12-18)


### Bug Fixes

* **schedule:** resolve Node through stable paths in generated jobs ([#1173](https://github.com/first-fluke/oh-my-agent/issues/1173)) ([d5f04c1](https://github.com/first-fluke/oh-my-agent/commit/d5f04c157fde911f6acbbadc995acba4f47a529d))

## [27.4.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.4.0...cli-v27.4.1) (2026-12-18)


### Documentation

* say contributions instead of commits in the tagline ([#1169](https://github.com/first-fluke/oh-my-agent/issues/1169)) ([85e6a0c](https://github.com/first-fluke/oh-my-agent/commit/85e6a0c589276002fed85f069281dd8ea6c54ede))

## [27.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.3.0...cli-v27.4.0) (2026-12-18)


### Features

* **cli:** add Qoder CLI vendor support ([#1166](https://github.com/first-fluke/oh-my-agent/issues/1166)) ([8004de7](https://github.com/first-fluke/oh-my-agent/commit/8004de7375badfc40f71c452ba8aa8171008cf81))

## [27.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.2.0...cli-v27.3.0) (2026-12-17)


### Features

* **cli:** add MiniMax Code (mcode) vendor support ([#1163](https://github.com/first-fluke/oh-my-agent/issues/1163)) ([26c69fd](https://github.com/first-fluke/oh-my-agent/commit/26c69fdd624ae3381493ba0a8f2e4c5d5dd2e31e))

## [27.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.1.6...cli-v27.2.0) (2026-12-17)


### Features

* **commandcode:** seed and manage the HUD statusline config ([#1160](https://github.com/first-fluke/oh-my-agent/issues/1160)) ([6c7fc92](https://github.com/first-fluke/oh-my-agent/commit/6c7fc92a21f8ada0b789afb48463d21f5763ff13))

## [27.1.6](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.1.5...cli-v27.1.6) (2026-12-11)


### Bug Fixes

* **scm:** keep windows merge invariants inside their budget ([#1157](https://github.com/first-fluke/oh-my-agent/issues/1157)) ([e69570d](https://github.com/first-fluke/oh-my-agent/commit/e69570d562cead3034cefbb65ce413e34c1aa454))

## [27.1.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.1.4...cli-v27.1.5) (2026-12-10)


### Bug Fixes

* **cli:** hash hook manifests over line-ending-normalized content ([#1154](https://github.com/first-fluke/oh-my-agent/issues/1154)) ([a2d8706](https://github.com/first-fluke/oh-my-agent/commit/a2d8706513ae74de80a0cd7487c7e99d663456e2))

## [27.1.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.1.3...cli-v27.1.4) (2026-12-10)


### Bug Fixes

* **cli:** preserve user configuration and harden update, scheduling, and releases ([#1152](https://github.com/first-fluke/oh-my-agent/issues/1152)) ([6252bd1](https://github.com/first-fluke/oh-my-agent/commit/6252bd140e14c3dd38fc1a2258f6c5e05cb4892f))

## [27.1.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.1.2...cli-v27.1.3) (2026-12-10)


### Bug Fixes

* **commandcode:** raise subagentMaxTurns in the user settings file only ([#1149](https://github.com/first-fluke/oh-my-agent/issues/1149)) ([6cf6bb1](https://github.com/first-fluke/oh-my-agent/commit/6cf6bb1a69edfcee8c8c243ec5a25716a00ab162))

## [27.1.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.1.1...cli-v27.1.2) (2026-12-09)


### Bug Fixes

* **update:** remove dangling vendor wrappers in every vendor folder ([#1146](https://github.com/first-fluke/oh-my-agent/issues/1146)) ([99461b6](https://github.com/first-fluke/oh-my-agent/commit/99461b60dd4cee3b581b35f2f000e10f6c14c4f7))

## [27.1.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.1.0...cli-v27.1.1) (2026-12-09)


### Bug Fixes

* **doctor:** fix hook order, serena and timezone false alarms; prune retired workflows ([#1137](https://github.com/first-fluke/oh-my-agent/issues/1137)) ([fc9d89e](https://github.com/first-fluke/oh-my-agent/commit/fc9d89e79d1fd4ed2f0f9b00b1fd432210b262d3))

## [27.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v27.0.0...cli-v27.1.0) (2026-12-09)


### Features

* **commandcode:** raise agent turn cap and reasoning effort to the maximum ([#1138](https://github.com/first-fluke/oh-my-agent/issues/1138)) ([3c0877d](https://github.com/first-fluke/oh-my-agent/commit/3c0877daad7f4392e23d026e6a668aa8197e0282))

## [27.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v26.0.2...cli-v27.0.0) (2026-12-09)


### ⚠ BREAKING CHANGES

* **cli:** oma agent parallel, oma dashboard terminal and oma dashboard web no longer exist. Start agents with oma agent spawn and check them with oma agent status.

### Features

* **cli:** remove oma agent parallel and the oma dashboard commands ([#1133](https://github.com/first-fluke/oh-my-agent/issues/1133)) ([7161f86](https://github.com/first-fluke/oh-my-agent/commit/7161f86bbecbb00cb708e415921556a4aea7d593))


### Bug Fixes

* **codex:** refresh hook trust under literal TOML keys ([#1114](https://github.com/first-fluke/oh-my-agent/issues/1114)) ([5547502](https://github.com/first-fluke/oh-my-agent/commit/5547502810ddbeb1a3303816940d6dedd5cfb510))

## [26.0.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v26.0.1...cli-v26.0.2) (2026-12-09)


### Bug Fixes

* **update:** install only the running CLI's verified release and prune retired workflow wrappers ([#1136](https://github.com/first-fluke/oh-my-agent/issues/1136)) ([30862dd](https://github.com/first-fluke/oh-my-agent/commit/30862dd2285dbcba3c9e1c7543a5f4cfe9ec5f73))

## [26.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v26.0.0...cli-v26.0.1) (2026-12-09)


### Documentation

* **i18n:** sync locales after Orca dispatch, drop inventory counts, fix worktree tests ([#1132](https://github.com/first-fluke/oh-my-agent/issues/1132)) ([bfdc8e0](https://github.com/first-fluke/oh-my-agent/commit/bfdc8e0f74ac8bb7ca42787139a3c2388e47148b))

## [26.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.9.0...cli-v26.0.0) (2026-12-09)


### ⚠ BREAKING CHANGES

* **config:** custom_presets and agents.orchestrator are no longer read. A model_preset that names a custom preset stops dispatch with "Unknown model_preset"; set a built-in preset and move the entries to agents.<id>.

### Features

* **config:** resolve models in two steps and drop custom_presets ([#1127](https://github.com/first-fluke/oh-my-agent/issues/1127)) ([c8cca19](https://github.com/first-fluke/oh-my-agent/commit/c8cca199cd827572aa1ce6735d30d16cbd41db66))

## [25.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.8.1...cli-v25.9.0) (2026-12-09)


### Features

* **orchestration:** dispatch through Orca workers and retire /orchestrate and /ralph ([#1126](https://github.com/first-fluke/oh-my-agent/issues/1126)) ([d7eb60d](https://github.com/first-fluke/oh-my-agent/commit/d7eb60d3c59d1dcc33b6c73d8228dc7100a01054))

## [25.8.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.8.0...cli-v25.8.1) (2026-12-09)


### Bug Fixes

* **opencode:** stop nested installs failing with Duplicate plugin ID ([#1123](https://github.com/first-fluke/oh-my-agent/issues/1123)) ([79cbaf2](https://github.com/first-fluke/oh-my-agent/commit/79cbaf2adc6265df19f28de6f41260d4aead162f))

## [25.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.7.0...cli-v25.8.0) (2026-12-09)


### Features

* **monid:** add oma-monid skill with bunx Monid CLI wrapper ([#1118](https://github.com/first-fluke/oh-my-agent/issues/1118)) ([11d4672](https://github.com/first-fluke/oh-my-agent/commit/11d4672558cdac82b7c615189fa782895630254d))

## [25.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.6.1...cli-v25.7.0) (2026-12-09)


### Features

* **install:** add role install presets ([#1112](https://github.com/first-fluke/oh-my-agent/issues/1112)) ([6b195d1](https://github.com/first-fluke/oh-my-agent/commit/6b195d1301b7b39a5d0ec055047629ea60b23bd8))

## [25.6.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.6.0...cli-v25.6.1) (2026-12-09)


### Bug Fixes

* **codex:** generate native Windows hook commands ([#1111](https://github.com/first-fluke/oh-my-agent/issues/1111)) ([2312ab3](https://github.com/first-fluke/oh-my-agent/commit/2312ab328882ed7a3d8583f3414b50fea92651e1))

## [25.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.5.0...cli-v25.6.0) (2026-12-08)


### Features

* **claude:** set feedbackDrafts to off in user settings ([#1109](https://github.com/first-fluke/oh-my-agent/issues/1109)) ([3346037](https://github.com/first-fluke/oh-my-agent/commit/334603769675afa78aea1ba62c554e8173a21e89))

## [25.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.4.1...cli-v25.5.0) (2026-12-07)


### Features

* **verify:** add oma-mode judge gate and test-smells check ([#1105](https://github.com/first-fluke/oh-my-agent/issues/1105)) ([4f9cbf5](https://github.com/first-fluke/oh-my-agent/commit/4f9cbf53af089a84d287d70977fff744850be10f))

## [25.4.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.4.0...cli-v25.4.1) (2026-12-05)


### Bug Fixes

* **scm:** gate windows merge invariants without a checkout ([#1102](https://github.com/first-fluke/oh-my-agent/issues/1102)) ([42d3d86](https://github.com/first-fluke/oh-my-agent/commit/42d3d86f0bcf53ec27a7c03f395bed52653158a6))

## [25.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.3.0...cli-v25.4.0) (2026-12-05)


### Features

* **qwen:** check and fix security.folderTrust.enabled in user settings ([#1100](https://github.com/first-fluke/oh-my-agent/issues/1100)) ([053d59f](https://github.com/first-fluke/oh-my-agent/commit/053d59f92740b45d0d4368e2e0ad3162b6105527))

## [25.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.2.2...cli-v25.3.0) (2026-12-05)


### Features

* **scm:** enforce merge result invariants ([#1098](https://github.com/first-fluke/oh-my-agent/issues/1098)) ([5ff172e](https://github.com/first-fluke/oh-my-agent/commit/5ff172e2d38f10b40b00aa66e5e39d0242a9a584))

## [25.2.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.2.1...cli-v25.2.2) (2026-12-04)


### Bug Fixes

* **frontend:** correct prop drilling resolution priority ([#1094](https://github.com/first-fluke/oh-my-agent/issues/1094)) ([5b9560a](https://github.com/first-fluke/oh-my-agent/commit/5b9560a42331ca37ced552dbb8bca6332260f6da))

## [25.2.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.2.0...cli-v25.2.1) (2026-12-04)


### Bug Fixes

* preserve persistent schedule and global link sources ([#1092](https://github.com/first-fluke/oh-my-agent/issues/1092)) ([51bcdc2](https://github.com/first-fluke/oh-my-agent/commit/51bcdc2058bbc18bcade3dfd5e8b45086d948bf0))

## [25.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.1.6...cli-v25.2.0) (2026-12-04)


### Features

* **workflows:** add unslop copy review ([328f0e3](https://github.com/first-fluke/oh-my-agent/commit/328f0e31ad8dd7c28c67b431e4a5311246a13919))
* **workflows:** add unslop copy review ([fbe4799](https://github.com/first-fluke/oh-my-agent/commit/fbe479951f9a415979616079501c32cba4a485ac))


### Bug Fixes

* **workflows:** use one style pass for localized UI copy ([241bfca](https://github.com/first-fluke/oh-my-agent/commit/241bfcacb71adb49e062541524a7ac93ff0a0fb1))

## [25.1.6](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.1.5...cli-v25.1.6) (2026-12-03)


### Bug Fixes

* **link:** disable Copilot CLI co-author trailers in projects ([#1085](https://github.com/first-fluke/oh-my-agent/issues/1085)) ([a93b497](https://github.com/first-fluke/oh-my-agent/commit/a93b4970ab28ab96c6a6e441290f0530d863911f))

## [25.1.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.1.4...cli-v25.1.5) (2026-12-03)


### Documentation

* **dev-workflow:** preserve Terraform when adopting Varlock ([39c7be5](https://github.com/first-fluke/oh-my-agent/commit/39c7be55fd22806e33548e6d300056e624664ee0))
* **dev-workflow:** preserve Terraform when adopting Varlock ([3e70195](https://github.com/first-fluke/oh-my-agent/commit/3e701954461a4deed6aec134fc55b9353e1b6adb))

## [25.1.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.1.3...cli-v25.1.4) (2026-12-03)


### Documentation

* **dev-workflow:** recommend varlock for environment management ([fad6475](https://github.com/first-fluke/oh-my-agent/commit/fad6475da1c91d3f3fab94d39490c16ee49c2b1c))
* **dev-workflow:** recommend Varlock for environment management ([5403c01](https://github.com/first-fluke/oh-my-agent/commit/5403c013933c0b50eb356f90e54a7b640598d7c8))
* **dev-workflow:** sync claude plugin varlock guidance ([aba7e5a](https://github.com/first-fluke/oh-my-agent/commit/aba7e5aa13247af3eb5cad0c6a1afc954afd1b70))

## [25.1.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.1.2...cli-v25.1.3) (2026-12-02)


### Bug Fixes

* **cli:** use npm lifecycle tooling in Windows bootstrap ([f2001ee](https://github.com/first-fluke/oh-my-agent/commit/f2001eed340958df8a7b0c66cb4c08dc1fac7a92))
* **cli:** use npm lifecycle tooling in Windows bootstrap ([04a0722](https://github.com/first-fluke/oh-my-agent/commit/04a0722d8151671db0f9982704896f6e50b79b50))

## [25.1.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.1.1...cli-v25.1.2) (2026-12-02)


### Bug Fixes

* **cli:** preserve rapid backup snapshots during rotation ([ff111d4](https://github.com/first-fluke/oh-my-agent/commit/ff111d418dc7a3f11da35b6215bb4ac302b5137d))
* **cli:** preserve rapid backup snapshots during rotation ([10557ba](https://github.com/first-fluke/oh-my-agent/commit/10557bab17baae3da4ee4d93d65a4d58dbc1ba68))

## [25.1.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.1.0...cli-v25.1.1) (2026-12-02)


### Bug Fixes

* **cli:** canonicalize Windows stale-launcher test path ([4d37f9d](https://github.com/first-fluke/oh-my-agent/commit/4d37f9d0df33962fc709b6fdee46732d319cc6ad))
* **cli:** canonicalize Windows stale-launcher test path ([428dc1a](https://github.com/first-fluke/oh-my-agent/commit/428dc1acf958ed3839033f6e236fb8077f2483b3))
* **cli:** use native Windows path canonicalization ([d4f4154](https://github.com/first-fluke/oh-my-agent/commit/d4f4154b032f6dfaf1d52402a1ad4d59fe888aec))

## [25.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.0.8...cli-v25.1.0) (2026-12-01)


### Features

* **agents:** add design reviewer and improve specialist routing ([ee9457a](https://github.com/first-fluke/oh-my-agent/commit/ee9457a98ddecfbcec00a7fbd4a0097d6b22c4da))


### Bug Fixes

* **serena:** raise the default tool answer limit ([634f704](https://github.com/first-fluke/oh-my-agent/commit/634f7049c2d1e65e7a9e95a11c6f9ee498cdec90))
* **update:** verify the installed CLI and PATH after updating ([1a7f64c](https://github.com/first-fluke/oh-my-agent/commit/1a7f64c1c4e01f07d97fabcacea444d718a114b4))


### Refactoring

* **hooks:** share dispatch and response rendering ([b338d12](https://github.com/first-fluke/oh-my-agent/commit/b338d12ef0f4c3cf91e1f828699d88c5fac5575f))

## [25.0.8](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.0.7...cli-v25.0.8) (2026-12-01)


### Bug Fixes

* **search:** use Context7 CLI for documentation ([907ce4d](https://github.com/first-fluke/oh-my-agent/commit/907ce4daac1de59869ae40162befd824d2e8be74))

## [25.0.7](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.0.6...cli-v25.0.7) (2026-11-30)


### Bug Fixes

* **ci:** honor Git ignore rules in emit drift checks ([56e5173](https://github.com/first-fluke/oh-my-agent/commit/56e51736350b7e84691fde2b58ccdcf3e034b467))

## [25.0.6](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.0.5...cli-v25.0.6) (2026-11-30)


### Bug Fixes

* **hooks:** clarify Serena REPL search guidance ([1573a59](https://github.com/first-fluke/oh-my-agent/commit/1573a595ef63120ace3e67a7880d79e74911af74))

## [25.0.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.0.4...cli-v25.0.5) (2026-11-30)


### Bug Fixes

* **cli:** clean up Serena sessions and update the active install ([#1068](https://github.com/first-fluke/oh-my-agent/issues/1068)) ([376e38a](https://github.com/first-fluke/oh-my-agent/commit/376e38ab9cb40a95f56809551c4f406bc14a77d7))

## [25.0.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.0.3...cli-v25.0.4) (2026-11-30)


### Bug Fixes

* **serena:** publish daemon registry updates atomically ([6af8ae7](https://github.com/first-fluke/oh-my-agent/commit/6af8ae78357d75f4b3437207b3d2dba13aa3e46e))

## [25.0.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.0.2...cli-v25.0.3) (2026-11-29)


### Bug Fixes

* **serena:** recover shared bridge sessions and daemons ([5662b2f](https://github.com/first-fluke/oh-my-agent/commit/5662b2fd01f7348a4e47d134a3e9e668119ccc57))

## [25.0.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.0.1...cli-v25.0.2) (2026-11-29)


### Bug Fixes

* **cli:** harden Serena REPL and legacy CUE migration ([94cb64a](https://github.com/first-fluke/oh-my-agent/commit/94cb64a626688613415bb86d686359a2a1c44b26))

## [25.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v25.0.0...cli-v25.0.1) (2026-11-29)


### Documentation

* **serena:** update guidance for the v2 REPL ([2b7318a](https://github.com/first-fluke/oh-my-agent/commit/2b7318a00df822971fbb3f7bf56b9b128d58d366))

## [25.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v24.0.0...cli-v25.0.0) (2026-11-29)


### ⚠ BREAKING CHANGES

* **serena:** OMA-managed Serena integrations require Serena v2 and expose initial_instructions and serena_repl as the MCP entry points.

### Features

* **serena:** switch to the v2 REPL ([d653bc3](https://github.com/first-fluke/oh-my-agent/commit/d653bc322f3289ad8108617ed7be32af7be7fdfd))

## [24.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v23.0.2...cli-v24.0.0) (2026-11-29)


### ⚠ BREAKING CHANGES

* **config:** OMA reads YAML configuration only. Run oma update to migrate existing CUE files.

### Features

* **config:** remove CUE configuration support ([f47fe99](https://github.com/first-fluke/oh-my-agent/commit/f47fe992e1c0642d98af31daf5d659d9780f1331))

## [23.0.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v23.0.1...cli-v23.0.2) (2026-11-28)


### Bug Fixes

* **vendors:** record native skill discovery for kimi and zcode ([297b464](https://github.com/first-fluke/oh-my-agent/commit/297b46499c9c26ac3da3f7dc498db5a03fe7efde))

## [23.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v23.0.0...cli-v23.0.1) (2026-11-28)


### Bug Fixes

* **hooks:** suppress Korean confirmation questions about persistent modes ([2c09e1a](https://github.com/first-fluke/oh-my-agent/commit/2c09e1ae624c21a36e076c298f7d391346a397f0))
* **serena:** recover unresponsive shared daemons and add fallback GC watcher ([28f675b](https://github.com/first-fluke/oh-my-agent/commit/28f675bbd8f67a942b9085b2b1ee2e1d396c7ff4))

## [23.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v22.0.0...cli-v23.0.0) (2026-11-28)


### ⚠ BREAKING CHANGES

* **oma-mode:** add oma-mode with judge, open-ended protocol, and deprecate ralph

### Features

* **oma-mode:** add oma-mode with judge, open-ended protocol, and deprecate ralph ([171def3](https://github.com/first-fluke/oh-my-agent/commit/171def3b33faabc6dd71dc66648fc3043a3730a7))

## [22.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v21.2.0...cli-v22.0.0) (2026-11-26)


### ⚠ BREAKING CHANGES

* **explain:** Removes `oma diagram`, `oma explain render --archify` / `--no-archify`, and the `diagram:` config section. Use the upstream `archify` skill route in `_shared/conditional/diagram-engine.md` instead.

### Features

* **explain:** route understand-anything and archify as skills ([74293f4](https://github.com/first-fluke/oh-my-agent/commit/74293f461a1768ce4dd7ce125d4cb1ec88dfda94))

## [21.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v21.1.0...cli-v21.2.0) (2026-11-25)


### Features

* **browser:** support ego lite as a browser selection ([b380533](https://github.com/first-fluke/oh-my-agent/commit/b380533f2b7536c24e3e48a3c4d93b6b2de17727))

## [21.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v21.0.1...cli-v21.1.0) (2026-11-25)


### Features

* **frontend:** enforce prop drilling limit with resolution order ([34aee41](https://github.com/first-fluke/oh-my-agent/commit/34aee418a6a6b6d229876b1a5cc28b96255f08ad))

## [21.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v21.0.0...cli-v21.0.1) (2026-11-20)


### Documentation

* **skills:** add cli runtime checks and patch detection to oma-qa ([d059294](https://github.com/first-fluke/oh-my-agent/commit/d05929446a69aa1b60d18f0268cccdb232d83ab2))
* **skills:** add provenance and subtraction-first to oma-refactor ([3bf310d](https://github.com/first-fluke/oh-my-agent/commit/3bf310d87cb68ca8c8348de2597d6995c525172c))

## [21.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.47.0...cli-v21.0.0) (2026-11-18)


### ⚠ BREAKING CHANGES

* **agent:** agy subagents and `oma image` require agy 1.5.10 or later; an older agy is refused with a prompt to run `agy update`.

### Features

* **agent:** run agy subagents over agy acp instead of print mode ([8dc42cd](https://github.com/first-fluke/oh-my-agent/commit/8dc42cd719414cd36a06dc3fca2cdff394291291))
* **image:** generate antigravity images over agy acp ([e7ea745](https://github.com/first-fluke/oh-my-agent/commit/e7ea745b5c2d9eb576bc47d1d1608e49a7a9422b))
* **model:** add gemini 4 hydrogen to the antigravity registry ([b2abff6](https://github.com/first-fluke/oh-my-agent/commit/b2abff6f4075b4cfa77ffd4dff96d1a9bed39f42))

## [20.47.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.46.0...cli-v20.47.0) (2026-11-16)


### Features

* **agent:** add an edit-only permission level and a per-spawn model id ([454199f](https://github.com/first-fluke/oh-my-agent/commit/454199fd989098b39e7c21edb1ccfa4babe988f3))
* **agent:** add oma agent batch for worklists ([81f3796](https://github.com/first-fluke/oh-my-agent/commit/81f3796dd4784e0dc6ae6b46426e50d9185e9fa1))
* **hooks:** refuse a commit while a subagent is running ([52c1e1f](https://github.com/first-fluke/oh-my-agent/commit/52c1e1faad87de3e8bf76586364062a3e6235969))
* **skills:** route a task handed to a named vendor to orchestration ([c583457](https://github.com/first-fluke/oh-my-agent/commit/c5834579224f5e56725cd382d8b7ac854cf23f5c))

## [20.46.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.45.2...cli-v20.46.0) (2026-11-16)


### Features

* **cli:** lift vendor resource limits on link ([b68adfa](https://github.com/first-fluke/oh-my-agent/commit/b68adfa75cf62a0334f57406c5ac5fab6e0f3621))


### Bug Fixes

* **claude:** drop the no-op adaptive thinking opt-out ([52565e8](https://github.com/first-fluke/oh-my-agent/commit/52565e821af22c2a9624133aa8546ab64a0aa1b2))

## [20.45.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.45.1...cli-v20.45.2) (2026-11-16)


### Refactoring

* **skills:** fold oma-coordination into shared policy and orchestration ([f469ede](https://github.com/first-fluke/oh-my-agent/commit/f469ede979ae8dc7f5d8df3ff249bd028fc807c6))

## [20.45.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.45.0...cli-v20.45.1) (2026-11-15)


### Bug Fixes

* **codex:** stop writing keys codex ignores in agent files ([d5d0a72](https://github.com/first-fluke/oh-my-agent/commit/d5d0a72a8485f9d9a24eca04cc3f876f00aa7706))
* **rules:** keep path-scoped rules free of skill file references ([bf6dedb](https://github.com/first-fluke/oh-my-agent/commit/bf6dedb1cbdb32eaf7814353a4fdd97de746da36))

## [20.45.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.44.2...cli-v20.45.0) (2026-11-15)


### Features

* **hooks:** add skill hints for docs, explanation, scholar, skill-creation ([a76d9d0](https://github.com/first-fluke/oh-my-agent/commit/a76d9d0960fc7a020412718c91b538a9c5dc1feb))


### Bug Fixes

* **agents:** give the grok review role a list without the edit tool ([e316c95](https://github.com/first-fluke/oh-my-agent/commit/e316c95ade5b7f59e8822135a21300153e4b360a))


### Documentation

* **workflows:** remove duplicated text in ultrawork and fix deepinit ([d2c393a](https://github.com/first-fluke/oh-my-agent/commit/d2c393ac5a78cab3c4111a4ff6525a24b92ebf52))

## [20.44.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.44.1...cli-v20.44.2) (2026-11-15)


### Refactoring

* **skills:** bring legacy-shaped skills to the ssl-lite template ([755cfb3](https://github.com/first-fluke/oh-my-agent/commit/755cfb3fd11b906fd2cceab3fcd357fde9b98b8b))
* **workflows:** move stack-set generation specs into their skills ([0a20db4](https://github.com/first-fluke/oh-my-agent/commit/0a20db453ad90d75ed912351959f4a1bd4dd1149))

## [20.44.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.44.0...cli-v20.44.1) (2026-11-15)


### Refactoring

* **rules:** let skills own the rules that had no load scope ([eaebdb3](https://github.com/first-fluke/oh-my-agent/commit/eaebdb34eafeacb29c9b504f14d1ac95b70bffdd))

## [20.44.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.43.5...cli-v20.44.0) (2026-11-15)


### Features

* **cli:** add vendor_auto_update config key ([8fcb3a1](https://github.com/first-fluke/oh-my-agent/commit/8fcb3a13ce9ba4f85cad47238840e174df919af1))

## [20.43.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.43.4...cli-v20.43.5) (2026-11-14)


### Bug Fixes

* **docs:** ignore placeholder table cells in the i18n em-dash lint ([18236af](https://github.com/first-fluke/oh-my-agent/commit/18236af877b30395b50a125f0f10bbdb48455d30))


### Documentation

* **i18n:** unify glossary terms and remove prose em-dashes ([dee2073](https://github.com/first-fluke/oh-my-agent/commit/dee207315e5152da54d9d95762f90add5f61e6c6))

## [20.43.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.43.3...cli-v20.43.4) (2026-11-14)


### Documentation

* **i18n:** resync remaining translated pages ([db32097](https://github.com/first-fluke/oh-my-agent/commit/db320971aeb075bcb84b790d78da739e85a616a9))

## [20.43.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.43.2...cli-v20.43.3) (2026-11-14)


### Documentation

* **i18n:** resync more translated pages ([0f564bd](https://github.com/first-fluke/oh-my-agent/commit/0f564bd04f80c78328c811ea79c126e83de1e3a4))

## [20.43.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.43.1...cli-v20.43.2) (2026-11-14)


### Bug Fixes

* **docs:** skip generator regions in the i18n em-dash lint ([5e7d4b1](https://github.com/first-fluke/oh-my-agent/commit/5e7d4b15feda2fa124596e2aa46ec260755a8c42))


### Refactoring

* **agents:** remove the unused charter stripping ([4b629e3](https://github.com/first-fluke/oh-my-agent/commit/4b629e3658503b91728a486124df80652287a91c))


### Documentation

* **i18n:** resync translations and add missing pages ([f7817d1](https://github.com/first-fluke/oh-my-agent/commit/f7817d1c66186c01e0a8adb011fef5b33ee6ca56))

## [20.43.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.43.0...cli-v20.43.1) (2026-11-14)


### Documentation

* **i18n:** sync translations with the english docs ([dd90d46](https://github.com/first-fluke/oh-my-agent/commit/dd90d466f2b25281bbdba2617171bd966bb48da7))

## [20.43.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.42.3...cli-v20.43.0) (2026-11-14)


### Features

* **skills:** move the python backend preset to litestar ([c13fc36](https://github.com/first-fluke/oh-my-agent/commit/c13fc367bf55776070aef7862884ad36fc35a4ee))


### Bug Fixes

* **agents:** give allowlisted subagents the code-intelligence tools ([8ea342c](https://github.com/first-fluke/oh-my-agent/commit/8ea342c107121c182e44d086606f1652877f8c3f))
* **dashboard:** report the latest turn of a progress file ([c863395](https://github.com/first-fluke/oh-my-agent/commit/c863395357043033b5ddda9f37448e40fcbe3094))
* **install:** keep the preset verify contract in stack.yaml ([128af89](https://github.com/first-fluke/oh-my-agent/commit/128af89d19d03d86c1719064164537e8934e135d))
* **rules:** skip unscoped rules when generating claude rules ([6f68a51](https://github.com/first-fluke/oh-my-agent/commit/6f68a519327b97cc07bb5fefda93c8ce327b7d92))
* **slide:** stop flagging allowlisted font stylesheets ([47ef13a](https://github.com/first-fluke/oh-my-agent/commit/47ef13adbd084d3541ba8a681743c4f42f666eb3))
* **verify:** drop the charter preflight check ([814e1ec](https://github.com/first-fluke/oh-my-agent/commit/814e1ece7acceb8f222e3641fe5e395d07ddf070))
* **video:** call image and slide with their current flags ([96e2f7d](https://github.com/first-fluke/oh-my-agent/commit/96e2f7d6edc3a89838b4240a9829505d939ed40a))
* **workflows:** retire the tools workflow and mcp toolGroups ([9243e55](https://github.com/first-fluke/oh-my-agent/commit/9243e557a9898b1804f920e4bf618d0d27655396))


### Documentation

* describe how workflows and skill hints actually start ([2074964](https://github.com/first-fluke/oh-my-agent/commit/2074964ffff52391a767e46274f61586d6261b5c))
* **i18n:** partially sync translations with the english docs ([0f961b7](https://github.com/first-fluke/oh-my-agent/commit/0f961b7540c4ce874a956fbe27c7622105f4e6a4))
* **skills:** prune and correct skills, workflows, and shared protocols ([7220f96](https://github.com/first-fluke/oh-my-agent/commit/7220f960cf09b246ac9673f674ac1e546aac4676))

## [20.42.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.42.2...cli-v20.42.3) (2026-11-12)


### Bug Fixes

* detect PATH-shadowing oma installs and stop creating them ([#1015](https://github.com/first-fluke/oh-my-agent/issues/1015)) ([f90b56d](https://github.com/first-fluke/oh-my-agent/commit/f90b56d2c3f0910ee7ccaf491adb0137a79a69b9))

## [20.42.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.42.1...cli-v20.42.2) (2026-11-12)


### Bug Fixes

* **hooks:** run oma once when copilot loads claude hooks ([ee6e966](https://github.com/first-fluke/oh-my-agent/commit/ee6e966f245a3cd5d72f3f686117a6729690a7ed))
* **link:** close host trust gaps found in a live install ([0aa2399](https://github.com/first-fluke/oh-my-agent/commit/0aa23994e90431252837b13c75d617d73eec27bb))
* **link:** record host trust so gated vendors run oma hooks ([200c4ad](https://github.com/first-fluke/oh-my-agent/commit/200c4ad7f194a57e5c5ed9ed7a36ef0b09a70119))

## [20.42.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.42.0...cli-v20.42.1) (2026-11-12)


### Bug Fixes

* **claude:** re-approve the code-intelligence mcp server after esc ([534c397](https://github.com/first-fluke/oh-my-agent/commit/534c397ce2395e6cddca127263ea5cceddf662a1))

## [20.42.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.41.1...cli-v20.42.0) (2026-11-12)


### Features

* **hooks:** detect skill loads on every hooked vendor ([6f8bed2](https://github.com/first-fluke/oh-my-agent/commit/6f8bed2612d679c93c82f9553c748827658b9eb9))


### Bug Fixes

* **hooks:** discover skills of a global install in skill-injector ([3bdecf2](https://github.com/first-fluke/oh-my-agent/commit/3bdecf228cf27c81c04d3b89cb84b0bb092968e4))
* **hooks:** match grok's standard-toolset edit tools ([7d19496](https://github.com/first-fluke/oh-my-agent/commit/7d194966fc85c6db534404bf6a336794748c8fd9))
* **hooks:** record the real host for claude-dialect vendors ([272ddfe](https://github.com/first-fluke/oh-my-agent/commit/272ddfee955bf7dedc7c6f6a424f1b808a626c95))
* **hooks:** run oma once when grok or cursor load claude hooks ([c0d493d](https://github.com/first-fluke/oh-my-agent/commit/c0d493d75e1fb5b2a522e491d90de9d89d63cc16))
* **hooks:** track kiro v3 str_replace and fs_append edits ([f98eb5d](https://github.com/first-fluke/oh-my-agent/commit/f98eb5dea0f7072f3fc86a056bd789540947214d))
* **opencode:** load the oma plugin on opencode 2.x installs ([e8937a3](https://github.com/first-fluke/oh-my-agent/commit/e8937a3f9f0525272afc1560ec2fbb1b771d51cb))

## [20.41.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.41.0...cli-v20.41.1) (2026-11-12)


### Bug Fixes

* **hooks:** end idle skill-routing sessions so archive collects them ([6a78141](https://github.com/first-fluke/oh-my-agent/commit/6a7814122465d34a83bc815863e0bd3b841d62d2))

## [20.41.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.40.6...cli-v20.41.0) (2026-11-12)


### Features

* **hooks:** record skill routing source as skill.routed events ([6e18985](https://github.com/first-fluke/oh-my-agent/commit/6e18985d13cdfa08a38d6d22575a4ea83ad45396))


### Documentation

* **skills:** record runtime route selections as decisions ([4239114](https://github.com/first-fluke/oh-my-agent/commit/4239114dea81a0be5b24323fb950ed538751f0e2))

## [20.40.6](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.40.5...cli-v20.40.6) (2026-11-11)


### Documentation

* add claude.md with commands and architecture ([e7ac17c](https://github.com/first-fluke/oh-my-agent/commit/e7ac17c0c604bcd834c49c689b9e62dbf3c1af40))

## [20.40.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.40.4...cli-v20.40.5) (2026-11-10)


### Bug Fixes

* **serena:** detect and stop bridge daemons on windows ([8e3d148](https://github.com/first-fluke/oh-my-agent/commit/8e3d148de83a40eb330e87d6bf4490634695de70))

## [20.40.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.40.3...cli-v20.40.4) (2026-11-10)


### Bug Fixes

* **memory:** seed agentmemory engine log level to error ([7dcd614](https://github.com/first-fluke/oh-my-agent/commit/7dcd614f5c49d6cb5a0b47ec7027730177811b6c))

## [20.40.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.40.2...cli-v20.40.3) (2026-11-10)


### Bug Fixes

* **config:** warn about cue fallback once with an install hint ([7eaa4b0](https://github.com/first-fluke/oh-my-agent/commit/7eaa4b086e080650844135a12ede3a889876c84b))
* **memory:** make the windows agentmemory task registrable ([df5ce26](https://github.com/first-fluke/oh-my-agent/commit/df5ce26f138d6a9fff151e75ee0ef9bde8d7bd77))

## [20.40.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.40.1...cli-v20.40.2) (2026-11-10)


### Bug Fixes

* **antigravity:** emit path-free hook commands in project hooks.json ([a6daac3](https://github.com/first-fluke/oh-my-agent/commit/a6daac3b9dd762ffa30f3c46dd8346aa4090f536))

## [20.40.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.40.0...cli-v20.40.1) (2026-11-10)


### Refactoring

* **config:** consolidate provider, credential and fallback keys ([9668e56](https://github.com/first-fluke/oh-my-agent/commit/9668e5682f66cd38f6c5973f85a37d053643ee77))

## [20.40.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.39.0...cli-v20.40.0) (2026-11-09)


### Features

* **config:** declare LLM providers under providers and agents.default ([8589636](https://github.com/first-fluke/oh-my-agent/commit/8589636edbbb10841ad397de88ca04b52c3889cc))

## [20.39.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.38.4...cli-v20.39.0) (2026-11-09)


### Features

* **qwen:** record project hook approval on link ([acdb9dc](https://github.com/first-fluke/oh-my-agent/commit/acdb9dcfcfb914bde00bd168b81183f752856df1))

## [20.38.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.38.3...cli-v20.38.4) (2026-11-08)


### Bug Fixes

* **antigravity:** write unquoted hook and HUD commands on Windows ([29a9e60](https://github.com/first-fluke/oh-my-agent/commit/29a9e6022ee3dff3a2b3fca15e963d13de8ab65f))

## [20.38.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.38.2...cli-v20.38.3) (2026-11-08)


### Bug Fixes

* **ci:** ignore skills/_shared in the installed-domain inventory ([b07276f](https://github.com/first-fluke/oh-my-agent/commit/b07276fe25a663c3522d8113aafa3e7645090e11))

## [20.38.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.38.1...cli-v20.38.2) (2026-11-08)


### Refactoring

* **emit:** share one _shared tree in whole-package plugin trees ([44c9c39](https://github.com/first-fluke/oh-my-agent/commit/44c9c39d38adc0036ec9a2693846b43dbd833ba5))

## [20.38.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.38.0...cli-v20.38.1) (2026-11-08)


### Bug Fixes

* **emit:** keep the GitHub archive under the plugin-directory limits ([2a76c60](https://github.com/first-fluke/oh-my-agent/commit/2a76c6084c19f25a39eedbec1988a084cc547d4d))

## [20.38.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.37.1...cli-v20.38.0) (2026-11-08)


### Features

* **emit:** package oma as a plugin for every supported host ([a513d1e](https://github.com/first-fluke/oh-my-agent/commit/a513d1e73fc64878e5f30cc90da1989573526831))

## [20.37.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.37.0...cli-v20.37.1) (2026-11-07)


### Bug Fixes

* **cli:** fail closed on check errors and remove shell-dependent Windows paths ([25536c1](https://github.com/first-fluke/oh-my-agent/commit/25536c12c7d0609eb20d8b56f8f1b1c083219760))
* **hooks:** harden Stop-gate deactivation, state claims, and Windows gate spawn ([bae23a5](https://github.com/first-fluke/oh-my-agent/commit/bae23a5ed30f3fa7bfc900093cac4c10aff4c92a))


### Documentation

* **workflows:** drop Gemini dispatch and align quota guidance with spawn enforcement ([934b8a0](https://github.com/first-fluke/oh-my-agent/commit/934b8a062bad3d2ec8777ef2dc6d183b37bd5d4c))

## [20.37.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.36.8...cli-v20.37.0) (2026-11-07)


### Features

* support Kilo Code CLI as an opencode-family vendor ([ceecc9f](https://github.com/first-fluke/oh-my-agent/commit/ceecc9fec4c9d389c136b816d116c8174df566b1))

## [20.36.8](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.36.7...cli-v20.36.8) (2026-11-07)


### Bug Fixes

* **install:** own Windows hardlink/copy workflow links via a ledger ([5b3cbc2](https://github.com/first-fluke/oh-my-agent/commit/5b3cbc2eef9288750ab446fe4d94472110ace72d))

## [20.36.7](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.36.6...cli-v20.36.7) (2026-11-07)


### Bug Fixes

* correct Windows path, link, and process handling across the CLI ([dcccdac](https://github.com/first-fluke/oh-my-agent/commit/dcccdac6d538b289066d922c14d70c19023c6151))

## [20.36.6](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.36.5...cli-v20.36.6) (2026-11-07)


### Bug Fixes

* **doctor:** resolve executables on Windows PATH and PATHEXT ([00e0240](https://github.com/first-fluke/oh-my-agent/commit/00e0240eaa17469d0207b04a36d1e4b79858136f))
* **memory:** authenticate AgentMemory REST calls with the bearer secret ([c233d7e](https://github.com/first-fluke/oh-my-agent/commit/c233d7e3cd518f50052773a070e6f8543831ba93))

## [20.36.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.36.4...cli-v20.36.5) (2026-11-06)


### Documentation

* **install:** align readmes with automatic language detection ([52a6fec](https://github.com/first-fluke/oh-my-agent/commit/52a6fecf22cc84609f7289bdd486806e85ef77ba))

## [20.36.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.36.3...cli-v20.36.4) (2026-11-06)


### Bug Fixes

* **install:** use system language without prompting ([35991f3](https://github.com/first-fluke/oh-my-agent/commit/35991f349c61079a0a377c62acdcf02cce792384))

## [20.36.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.36.2...cli-v20.36.3) (2026-11-06)


### Bug Fixes

* **runtime:** recover ownership after interrupted process inspection ([98f696a](https://github.com/first-fluke/oh-my-agent/commit/98f696adb29423553444300540f80cd81508baaa))

## [20.36.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.36.1...cli-v20.36.2) (2026-11-06)


### Bug Fixes

* **ci:** check generated documentation before pushing ([6ebc2a7](https://github.com/first-fluke/oh-my-agent/commit/6ebc2a7254d22e1445a2942c848f476394b0f229))
* **ci:** reduce release history query batch size ([5c52302](https://github.com/first-fluke/oh-my-agent/commit/5c5230277dcc3e897e454499d235230f4cd25774))
* **ci:** verify checkout installs and public npm artifacts ([418d6e0](https://github.com/first-fluke/oh-my-agent/commit/418d6e0bd7a08cdddc67d18c8223fed51014466c))

## [20.36.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.36.0...cli-v20.36.1) (2026-11-06)


### Documentation

* add installation instructions for ai agents ([288b159](https://github.com/first-fluke/oh-my-agent/commit/288b1598801b9f1256e5ea85e65d259b49ee7116))
* move human and agent installation to readme top ([e0da002](https://github.com/first-fluke/oh-my-agent/commit/e0da00262fc21eb5677d091b17eacb894b8f084f))

## [20.36.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.35.0...cli-v20.36.0) (2026-11-05)


### Features

* **vendors:** add native packages and agent integrations ([44325b5](https://github.com/first-fluke/oh-my-agent/commit/44325b53f922e927326c18da3c302d6fedca030b))

## [20.35.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.34.4...cli-v20.35.0) (2026-11-05)


### Features

* **rules:** add completion rules to generated AGENTS.md ([45f85de](https://github.com/first-fluke/oh-my-agent/commit/45f85de3204822da00ea9f689907c905b9f86c2d))

## [20.34.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.34.3...cli-v20.34.4) (2026-11-05)


### Documentation

* **dev-workflow:** keep integration tests out of default gates ([80e7ea0](https://github.com/first-fluke/oh-my-agent/commit/80e7ea0e2f00c2c715c7b6fd590d2b0af0d89e50))

## [20.34.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.34.2...cli-v20.34.3) (2026-11-05)


### Refactoring

* **video:** drop unused VideoConfig.language ([6351da1](https://github.com/first-fluke/oh-my-agent/commit/6351da179c9218832c02496f83ef23e287eca47f))


### Documentation

* **i18n:** treat oma-config language as prompt-language fallback ([729dfdc](https://github.com/first-fluke/oh-my-agent/commit/729dfdc0bb9c3f330aeaabc99e1b444fbade7cfe))

## [20.34.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.34.1...cli-v20.34.2) (2026-11-04)


### Bug Fixes

* **dev-workflow:** use package-manager mise prerequisites ([#969](https://github.com/first-fluke/oh-my-agent/issues/969)) ([d033b5e](https://github.com/first-fluke/oh-my-agent/commit/d033b5eac888d615821ca97710dcfff36401ba11)), closes [#964](https://github.com/first-fluke/oh-my-agent/issues/964)

## [20.34.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.34.0...cli-v20.34.1) (2026-11-03)


### Bug Fixes

* **qwen:** use native shared skill discovery ([#965](https://github.com/first-fluke/oh-my-agent/issues/965)) ([99317ab](https://github.com/first-fluke/oh-my-agent/commit/99317ab3642a18b1b32b0b7eb33bf3e9bb77053c))

## [20.34.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.33.0...cli-v20.34.0) (2026-11-03)


### Features

* **skills:** recommend interface design reviews for product ui ([64510f8](https://github.com/first-fluke/oh-my-agent/commit/64510f895d48b3d331393d06fda2e173e424b0d2))

## [20.33.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.32.0...cli-v20.33.0) (2026-11-02)


### Features

* **grok-bot:** add install target and marketplace entry ([fa2bdc2](https://github.com/first-fluke/oh-my-agent/commit/fa2bdc23fa908e1f3be71fd3a09f0ad9abaff0be))

## [20.32.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.31.0...cli-v20.32.0) (2026-11-02)


### Features

* **skills:** route stack posters to upstream stack-diagram skill ([dc0de06](https://github.com/first-fluke/oh-my-agent/commit/dc0de067e2f62e2f895a1fe67bd50afed436f2c2))

## [20.31.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.30.0...cli-v20.31.0) (2026-11-02)


### Features

* **hooks:** route persistent workflows by explicit name only ([77d28af](https://github.com/first-fluke/oh-my-agent/commit/77d28af1d6c5bc2e90b47a47af4152bd8b14636e))

## [20.30.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.29.1...cli-v20.30.0) (2026-11-01)


### Features

* **agents:** tier codex native spawns without model slugs ([976b4d0](https://github.com/first-fluke/oh-my-agent/commit/976b4d0f92f5ac7e3b25b9b42432a0b31b8b81ca))


### Bug Fixes

* **agents:** let codex native agents inherit the session model ([5c23049](https://github.com/first-fluke/oh-my-agent/commit/5c230493a22d9ee1dee0976a9233483a7a726f55))

## [20.29.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.29.0...cli-v20.29.1) (2026-11-01)


### Bug Fixes

* **agents:** pin preset models in native agent files ([98959ec](https://github.com/first-fluke/oh-my-agent/commit/98959ecabc822a82d8d5fe677032028f8825ecb4))

## [20.29.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.28.0...cli-v20.29.0) (2026-11-01)


### Features

* **design:** add data grid rules for admin surfaces ([3c97597](https://github.com/first-fluke/oh-my-agent/commit/3c97597009fa7bc91a289c482e8c6ec137b8c2ed))

## [20.28.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.27.0...cli-v20.28.0) (2026-10-31)


### Features

* **video:** adopt motion principles for authored videos ([9cec5a3](https://github.com/first-fluke/oh-my-agent/commit/9cec5a3d4f1a7e89088c8b1fa85ed4eb2c4036b7))
* **video:** mask personal information in demo captures ([cbfa782](https://github.com/first-fluke/oh-my-agent/commit/cbfa7828e428cc8c6e553f0b9fe2d186b032eb5b))

## [20.27.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.26.0...cli-v20.27.0) (2026-10-30)


### Features

* **video:** route sound effects to earshot ([2a370ce](https://github.com/first-fluke/oh-my-agent/commit/2a370ceeda59d4a05d629c3dfdbda620078a9a96))
* **voice:** support VoiceStudio as a speech backend ([ac46ba2](https://github.com/first-fluke/oh-my-agent/commit/ac46ba2891b3d173e5c2dabdd731880d9c4de627))

## [20.26.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.25.0...cli-v20.26.0) (2026-10-30)


### Features

* **models:** move built-in presets to the latest models ([079caf8](https://github.com/first-fluke/oh-my-agent/commit/079caf8fd8e6a2eae0e2db99a6efae7128cf98f1))

## [20.25.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.24.0...cli-v20.25.0) (2026-10-30)


### Features

* **antigravity:** switch presets to Gemini 4 Argon and 3.8 Flash ([90bea8b](https://github.com/first-fluke/oh-my-agent/commit/90bea8ba587621391072f08fd9c9ee1ff04e9fbc))
* **codex:** move custom agents to gpt-6.1-terra and gpt-6-luna ([f01f7d7](https://github.com/first-fluke/oh-my-agent/commit/f01f7d76465c34a8508e12b54ad07f1230e9f424))

## [20.24.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.23.0...cli-v20.24.0) (2026-10-30)


### Features

* **plugin:** emit a hook-free entry for the plugin directory ([bd2e575](https://github.com/first-fluke/oh-my-agent/commit/bd2e575b718c52f5b74eb83b321a741158aabfdc))


### Bug Fixes

* **cli:** show the repository link when gh cannot star ([efbcf2a](https://github.com/first-fluke/oh-my-agent/commit/efbcf2a24e193c2ce31fe19577effba91605cca5))


### Documentation

* **readme:** lead with throughput and drop gate promotion ([e462fa3](https://github.com/first-fluke/oh-my-agent/commit/e462fa3d867558bfeca802bafadd78b6b01b02db))

## [20.23.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.22.0...cli-v20.23.0) (2026-10-30)


### Features

* **slide:** add native-pptx route via upstream ppt-master ([dce69cc](https://github.com/first-fluke/oh-my-agent/commit/dce69cc37d6cc367bf3ed3442aa0241c8928e718))


### Refactoring

* **cli:** install upstream skills via skills cli, drop tarballs ([6965f73](https://github.com/first-fluke/oh-my-agent/commit/6965f739ff36381c0a06fa94f915f87ab69c93ed))

## [20.22.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.21.0...cli-v20.22.0) (2026-10-29)


### Features

* **academic-writing:** add research abstract guide ([825b953](https://github.com/first-fluke/oh-my-agent/commit/825b95396f06ba899d5d033e2540439023670d45))
* **benchmarks:** add skillsbench and workbuddy external runners ([b9b5876](https://github.com/first-fluke/oh-my-agent/commit/b9b58765f0cb0b9a31ef45b9cef18d1258cf82e6))
* **mobile:** add kotlin-android variant ([f7f1dfa](https://github.com/first-fluke/oh-my-agent/commit/f7f1dfa69f3c65f02ccc1ac4e2203dfbb3c8272f))

## [20.21.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.20.1...cli-v20.21.0) (2026-10-29)


### Features

* **antigravity:** align hooks, mcp sync, recap, and rules with agy ([0267876](https://github.com/first-fluke/oh-my-agent/commit/0267876630852b68769ec891ee8819b64a07ef78))

## [20.20.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.20.0...cli-v20.20.1) (2026-10-28)


### Bug Fixes

* **release:** keep domain plugin versions in sync ([0abe07e](https://github.com/first-fluke/oh-my-agent/commit/0abe07ee30ab623a77fe0daed1a1f96a61ec14df))

## [20.20.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.19.0...cli-v20.20.0) (2026-10-28)


### Features

* **install:** scope native plugins and workflow availability ([57fde58](https://github.com/first-fluke/oh-my-agent/commit/57fde5804aecccfb5fe0e958d5d6d5a1e0fdc010))

## [20.19.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.18.0...cli-v20.19.0) (2026-10-28)


### Features

* **growth:** add adoption reports and revise article generation ([9a55a63](https://github.com/first-fluke/oh-my-agent/commit/9a55a636e5becde7ce4cf0466436f01306fc52d4))
* **web:** add task guides and a worked repair ([95a1e51](https://github.com/first-fluke/oh-my-agent/commit/95a1e51e578ec3ba6099a66f111e7c4893c98081))

## [20.18.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.17.0...cli-v20.18.0) (2026-10-27)


### Features

* **design:** route admin interfaces through interface design ([82649cb](https://github.com/first-fluke/oh-my-agent/commit/82649cbd70fe1a1997bf149241fbcfb629510c5e))
* **install:** add selective setup and reliable plugin wiring ([2a29d3a](https://github.com/first-fluke/oh-my-agent/commit/2a29d3a8eb4d760e4e4000b484c9f04761c59f5c))

## [20.17.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.16.0...cli-v20.17.0) (2026-10-27)


### Features

* **design:** route design skills and visual implementations ([a1cae9e](https://github.com/first-fluke/oh-my-agent/commit/a1cae9e6e1df247479dd696088cfa93db7d0e2e6))


### Refactoring

* **skills:** remove runtime provenance and history prose ([a5b8582](https://github.com/first-fluke/oh-my-agent/commit/a5b858227ab43410fcf1ef5f13196664ed4dc943))

## [20.16.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.15.0...cli-v20.16.0) (2026-10-26)


### Features

* **video:** delegate media editing to ffmpeg skill ([a5993ae](https://github.com/first-fluke/oh-my-agent/commit/a5993ae07317774f3498d3181a2153d75cc75a4d))

## [20.15.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.14.0...cli-v20.15.0) (2026-10-26)


### Features

* **search:** add exa provider and simplify search routing ([aafee62](https://github.com/first-fluke/oh-my-agent/commit/aafee62fe5f9846bd8213b59610a35a9b1360318))

## [20.14.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.13.0...cli-v20.14.0) (2026-10-26)


### Features

* **translation:** delegate prose styling to language skills ([90f9ae5](https://github.com/first-fluke/oh-my-agent/commit/90f9ae5049fae119ade1be3e4a11cf16fa12779a))

## [20.13.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.12.2...cli-v20.13.0) (2026-10-24)


### Features

* **agent:** enforce session deadlines and owned process cancellation ([6dc64fa](https://github.com/first-fluke/oh-my-agent/commit/6dc64fa7dd8f887a4a1c88595d89aebb9f307025))

## [20.12.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.12.1...cli-v20.12.2) (2026-10-22)


### Bug Fixes

* **install:** require consent before removing other tools ([cd9cb2f](https://github.com/first-fluke/oh-my-agent/commit/cd9cb2ffe7c3793c5df36b5834e6cb76fbd1be4f))

## [20.12.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.12.0...cli-v20.12.1) (2026-10-22)


### Bug Fixes

* **skills:** clarify refactor task boundaries ([c9edb95](https://github.com/first-fluke/oh-my-agent/commit/c9edb9554e20ec4366c15f8dec2a04e9427ae99f))

## [20.12.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.11.1...cli-v20.12.0) (2026-10-22)


### Features

* **agents:** define shared worker collaboration rules ([e869361](https://github.com/first-fluke/oh-my-agent/commit/e869361d623cdfbc0521a0b44c4930f77293e487))

## [20.11.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.11.0...cli-v20.11.1) (2026-10-22)


### Bug Fixes

* **docs:** keep generated catalog comments valid in MDX ([799a81f](https://github.com/first-fluke/oh-my-agent/commit/799a81f3241d54356cee680c366db2ef6ab4f677))

## [20.11.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.10.5...cli-v20.11.0) (2026-10-22)


### Features

* **media:** support existing video and audio processing ([dbbce44](https://github.com/first-fluke/oh-my-agent/commit/dbbce440a82d40aa720afa4844e09aad948f28c0))

## [20.10.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.10.4...cli-v20.10.5) (2026-10-22)


### Documentation

* add verified workflow reproduction artifacts ([3282ad0](https://github.com/first-fluke/oh-my-agent/commit/3282ad075c4c227a472d72af7235170a1a816c01))

## [20.10.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.10.3...cli-v20.10.4) (2026-10-21)


### Bug Fixes

* **hooks:** bind stop gates to checked code ([22b860d](https://github.com/first-fluke/oh-my-agent/commit/22b860d93d713f3df6b4b32d41a40d10ff078b71)), closes [#911](https://github.com/first-fluke/oh-my-agent/issues/911)

## [20.10.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.10.2...cli-v20.10.3) (2026-10-20)


### Documentation

* sync package readme with project overview ([e4f7285](https://github.com/first-fluke/oh-my-agent/commit/e4f7285b9f1a05ee2e9579d48a95e1e8623022ec))

## [20.10.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.10.1...cli-v20.10.2) (2026-10-20)


### Documentation

* remove explainer videos from product readmes ([922095f](https://github.com/first-fluke/oh-my-agent/commit/922095fd9b262049fed0a06e2a0a4e6f4465bf16))

## [20.10.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.10.0...cli-v20.10.1) (2026-10-20)


### Documentation

* add harness architecture and refine multilingual readmes ([b9dd122](https://github.com/first-fluke/oh-my-agent/commit/b9dd1226443239708869b9ca8b5bea8a6b0950f4))

## [20.10.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.9.0...cli-v20.10.0) (2026-10-20)


### Features

* **hooks:** report diagnostic changes after native edits ([263efba](https://github.com/first-fluke/oh-my-agent/commit/263efba689424e9359e321996f4414c0dfb259a7))
* **runtime:** capture native tool traces and spawn usage ([f234619](https://github.com/first-fluke/oh-my-agent/commit/f2346196635ff45d92a197c4330d0d39d3737fd9))

## [20.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.8.1...cli-v20.9.0) (2026-10-20)


### Features

* **benchmarks:** add Harness² external benchmark track ([6ff011a](https://github.com/first-fluke/oh-my-agent/commit/6ff011ac0d3200af4ce1f51b9b7f70308970544b))

## [20.8.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.8.0...cli-v20.8.1) (2026-10-20)


### Bug Fixes

* **qwen:** align HUD and hook matchers with Qwen Code 0.25 ([55c3657](https://github.com/first-fluke/oh-my-agent/commit/55c36573b2838f8bfa0e428abc1cf0f792c90591))

## [20.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.7.0...cli-v20.8.0) (2026-10-20)


### Features

* **qwen:** align settings with Qwen Code 0.25 ([b7d17ee](https://github.com/first-fluke/oh-my-agent/commit/b7d17eef3b91ac4a6b97e77eb0f9650e1615d98d))

## [20.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.6.0...cli-v20.7.0) (2026-10-19)


### Features

* **qwen:** default git co-author attribution off ([3a2724a](https://github.com/first-fluke/oh-my-agent/commit/3a2724a1e53e9fe1be15d3c0985895d5dbec2a72))

## [20.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.5.1...cli-v20.6.0) (2026-10-19)


### Features

* **serena:** support 2.0 and compatible future versions ([7da81af](https://github.com/first-fluke/oh-my-agent/commit/7da81af1c3329249fe297850dea0e381afde465e))


### Bug Fixes

* **cli:** move artifact layout migration into platform ([07627cf](https://github.com/first-fluke/oh-my-agent/commit/07627cfd41baba2e7129ba2b611849bf380b79ff))
* **uninstall:** require explicit confirmation in CI ([69e39a1](https://github.com/first-fluke/oh-my-agent/commit/69e39a1d72b9f19777ca5a72044bd6575b1f1d61))


### Refactoring

* **cli:** split oversized serena and link modules ([c748376](https://github.com/first-fluke/oh-my-agent/commit/c748376fa26f96eee35366c0aa36fd203f106e13))

## [20.5.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.5.0...cli-v20.5.1) (2026-10-17)


### Bug Fixes

* **rules:** match the workflow hook contract ([3b32be5](https://github.com/first-fluke/oh-my-agent/commit/3b32be579b1e45716014daf15af6789b1f462241))
* **skills:** reject an unfinished validation hook ([3f45f1e](https://github.com/first-fluke/oh-my-agent/commit/3f45f1ecb214ddf4c64efb69e7dc116bfb2fb2fb))

## [20.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.4.2...cli-v20.5.0) (2026-10-17)


### Features

* **dsh:** initialize OMA automatically on first use ([#897](https://github.com/first-fluke/oh-my-agent/issues/897)) ([b4e305a](https://github.com/first-fluke/oh-my-agent/commit/b4e305aff89da1cdd8fcac3b3e753ca3c714796b))

## [20.4.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.4.1...cli-v20.4.2) (2026-10-16)


### Bug Fixes

* **db:** strengthen application ownership guidance ([464232d](https://github.com/first-fluke/oh-my-agent/commit/464232dc24fc3756b466115a506d1ee553df080a))

## [20.4.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.4.0...cli-v20.4.1) (2026-10-16)


### Bug Fixes

* **serena:** reclaim abandoned empty registry locks ([8c8e026](https://github.com/first-fluke/oh-my-agent/commit/8c8e026b9901d3d2abbae1761ffe319284822c7e))

## [20.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.3.0...cli-v20.4.0) (2026-10-15)


### Features

* **docs:** consolidate artifact storage and migrate legacy paths ([c9169af](https://github.com/first-fluke/oh-my-agent/commit/c9169afa163ddaa76da1a2daec5b7ac8cec2be6e))

## [20.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.2.1...cli-v20.3.0) (2026-10-15)


### Features

* **qwen:** disable automatic memory saving by default ([65d43bd](https://github.com/first-fluke/oh-my-agent/commit/65d43bd65d5d5bc8456a4d7f67a52ddb582a1041))


### Bug Fixes

* **dispatch:** reject unsupported read-only execution ([7a8b4f6](https://github.com/first-fluke/oh-my-agent/commit/7a8b4f65789a187075e4e75f61cfbb6a634a4c85))
* **kiro:** register the post-tool refactor guard hook ([98902f8](https://github.com/first-fluke/oh-my-agent/commit/98902f86306901547383ac9953d44bd6a180782a))

## [20.2.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.2.0...cli-v20.2.1) (2026-10-15)


### Bug Fixes

* **config:** save preferences where they take effect in CUE projects ([6ca1310](https://github.com/first-fluke/oh-my-agent/commit/6ca131083b3b2d82ee04dfe83c7fbb640105dd1f))
* **dashboard:** open the browser once the server listens ([77b465f](https://github.com/first-fluke/oh-my-agent/commit/77b465f568c9f44e8ad8933ff3a5c25021b7c737))
* **update:** remove stray template configs and flag the old timezone ([99a6bf6](https://github.com/first-fluke/oh-my-agent/commit/99a6bf68aa51d485c69137bc4e0b088ba8253510))

## [20.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.1.0...cli-v20.2.0) (2026-10-15)


### Features

* **verify:** read stack manifests for frontend checks ([3bf76ad](https://github.com/first-fluke/oh-my-agent/commit/3bf76adcd12b1f9a743186709ea16c7039f044c1))


### Bug Fixes

* **agents:** correct stale agent and skill references ([bdec0a7](https://github.com/first-fluke/oh-my-agent/commit/bdec0a7550194d4eead56933d4260235aebf358b))
* **cli:** name the replacement for removed command spellings ([d1b2eae](https://github.com/first-fluke/oh-my-agent/commit/d1b2eae662007ccd9b6b805b9a8e43f9e508a8b2))
* **config:** keep CUE-only projects on a single config file ([85a9cd3](https://github.com/first-fluke/oh-my-agent/commit/85a9cd345acf92ee1d1ffc0cd04d07184ca91584))
* **explain:** date artifacts in the configured timezone ([f2b2342](https://github.com/first-fluke/oh-my-agent/commit/f2b2342caac886232dbb68ea787696dc7d053d33))
* **install:** stop shipping maintainer defaults to every install ([2a8826d](https://github.com/first-fluke/oh-my-agent/commit/2a8826d3f564cad65e550eb4750b398b361442d0))
* **link:** record the real OpenCode config path in dry runs ([b0aae1b](https://github.com/first-fluke/oh-my-agent/commit/b0aae1b23530dcc0a19863c81c771792529a89b1))


### Documentation

* sync supported agents, the spec, and the READMEs with the code ([fd4ae27](https://github.com/first-fluke/oh-my-agent/commit/fd4ae27270163cc3486962ba8748f4148f9be455))

## [20.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.0.1...cli-v20.1.0) (2026-10-15)


### Features

* **cli:** install oma globally in the bootstrap scripts ([6c6010f](https://github.com/first-fluke/oh-my-agent/commit/6c6010fc1c6858d01051c0a4c3bcd27d31546ae2))


### Bug Fixes

* **hooks:** persist workflows invoked as slash commands ([a4f5975](https://github.com/first-fluke/oh-my-agent/commit/a4f5975c6afba0befc2a784884ef3542f69711d3))


### Documentation

* **readme:** reposition oma as a specialist team ([dbda1da](https://github.com/first-fluke/oh-my-agent/commit/dbda1da7228160e6b78cdeb1a8711b3362b13ce3))

## [20.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v20.0.0...cli-v20.0.1) (2026-10-14)


### Bug Fixes

* **cli:** hide internal commands and describe every public one ([5ba9f79](https://github.com/first-fluke/oh-my-agent/commit/5ba9f793ae31ca8b7f51f9ae1558ed2cf24e740f))

## [20.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v19.1.0...cli-v20.0.0) (2026-10-14)


### ⚠ BREAKING CHANGES

* **cli:** `oma skills matrix` is rejected like the other plural spellings; use `oma skill matrix`.

### Bug Fixes

* **cli:** print a single JSON document from retro --json ([e995353](https://github.com/first-fluke/oh-my-agent/commit/e9953535d5330971d54f6c826f07d9c9d96cf06e))
* **cli:** publish skills matrix as skill matrix ([52ae343](https://github.com/first-fluke/oh-my-agent/commit/52ae343dbd20dfd3551d8fd7a995d4827a021eb8))
* **cli:** show duration defaults that already carry a unit as given ([1f3345a](https://github.com/first-fluke/oh-my-agent/commit/1f3345a13d4de5a57e580f61875ada95c974aae8))


### Documentation

* **readme:** add the DeepSeek Harness section to translations ([5854765](https://github.com/first-fluke/oh-my-agent/commit/58547659541bda42521792decc631e905e31441c))

## [19.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v19.0.2...cli-v19.1.0) (2026-10-14)


### Features

* **cli:** generate the docs CLI registry and skill catalog ([3cc2c80](https://github.com/first-fluke/oh-my-agent/commit/3cc2c806a001d774f877f7b467de04468c7a6ed6))

## [19.0.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v19.0.1...cli-v19.0.2) (2026-10-13)


### Bug Fixes

* **cli:** absolutize every relative link in the package readme ([c03ba50](https://github.com/first-fluke/oh-my-agent/commit/c03ba5068391886e14d22d9d697c07e7a4dccb93))


### Documentation

* **readme:** correct verification claims and event log lookup ([2859b73](https://github.com/first-fluke/oh-my-agent/commit/2859b73bf647719c3cef1ea14c280674b85f29dc))

## [19.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v19.0.0...cli-v19.0.1) (2026-10-12)


### Bug Fixes

* **mcp:** repair pinned local serena bridge settings ([28ecef5](https://github.com/first-fluke/oh-my-agent/commit/28ecef524dc50cf077e3667f4558039cfdc2dc4a))

## [19.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v18.0.2...cli-v19.0.0) (2026-10-11)


### ⚠ BREAKING CHANGES

* **emit:** Root plugin skills now require the shared skills tree. Use OMA preset installation instead of npx skills or APM installation.

### Bug Fixes

* **emit:** share resources once in full plugin packages ([0f7024e](https://github.com/first-fluke/oh-my-agent/commit/0f7024ea329d2cc7ab8b9d9fadb5e175048b204d))

## [18.0.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v18.0.1...cli-v18.0.2) (2026-10-10)


### Bug Fixes

* **state:** migrate runtime receipts without live owners ([ce4e4a0](https://github.com/first-fluke/oh-my-agent/commit/ce4e4a01fc437f58e838536e0aac009c64cdb089))

## [18.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v18.0.0...cli-v18.0.1) (2026-10-10)


### Documentation

* **dev-workflow:** require explicit biome no-re-export-all rule ([9821ad3](https://github.com/first-fluke/oh-my-agent/commit/9821ad3f91d87552cce4aefa3c07f7208f5d9a87))

## [18.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v17.1.1...cli-v18.0.0) (2026-10-10)


### ⚠ BREAKING CHANGES

* **security:** replace the oma-deepsec skill and /deepsec workflow with oma-security and /security without compatibility aliases. Deepsec remains the default source scanning engine.

### Features

* **security:** replace deepsec workflow with security ([43200a2](https://github.com/first-fluke/oh-my-agent/commit/43200a28e580055422070d4ca62bfb0d8d0a2299))


### Bug Fixes

* **hooks:** restrict design workflow to visual requests ([464592f](https://github.com/first-fluke/oh-my-agent/commit/464592f94eb497324c471e8e00862b1f8166e5c6))

## [17.1.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v17.1.0...cli-v17.1.1) (2026-10-10)


### Bug Fixes

* **skills:** bundle shared resources for standalone installs ([7f78296](https://github.com/first-fluke/oh-my-agent/commit/7f782964c2f5deba1ba9e1f45200268657802559)), closes [#866](https://github.com/first-fluke/oh-my-agent/issues/866)

## [17.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v17.0.2...cli-v17.1.0) (2026-10-10)


### Features

* **dev-workflow:** add tooling profiles and validation guidance ([218eb61](https://github.com/first-fluke/oh-my-agent/commit/218eb616644df177b5ee9d8c831236a835cb3f39))


### Bug Fixes

* **cli:** preserve legacy global services during home migration ([07aa576](https://github.com/first-fluke/oh-my-agent/commit/07aa5766ca9c64cf6967c81b4e4384c8a763cf05))
* **migration:** preserve canonical Serena logs ([9ae9d65](https://github.com/first-fluke/oh-my-agent/commit/9ae9d6587647651b89acbd8455c5558ff53f509d))

## [17.0.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v17.0.1...cli-v17.0.2) (2026-10-09)


### Bug Fixes

* **emit:** stop generating CLAUDE.md ([a1e81d0](https://github.com/first-fluke/oh-my-agent/commit/a1e81d055843eda1628f98789b8944c07dc17be2))

## [17.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v17.0.0...cli-v17.0.1) (2026-10-09)


### Bug Fixes

* **skills:** remove reduced-motion defaults ([742b594](https://github.com/first-fluke/oh-my-agent/commit/742b5942a37fb960e99f9c3b91a0288a4e92c4a9))

## [17.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v16.1.0...cli-v17.0.0) (2026-10-09)


### ⚠ BREAKING CHANGES

* **home:** OMA_HOME selects the global data home rather than a project installation target. Global storage now uses ~/.oma by default; old paths require migration and are not read as runtime fallbacks.

### Features

* **home:** unify global storage and default memory setup ([b3607ff](https://github.com/first-fluke/oh-my-agent/commit/b3607ffbb4551e29e1e0523079be30edd5888d10))
* **memory:** add shared AgentMemory readiness lifecycle ([0e67915](https://github.com/first-fluke/oh-my-agent/commit/0e67915e19c652889cdd6a75937ad4ec7af77e5a))
* **memory:** isolate AgentMemory by project and profile ([46a3bc8](https://github.com/first-fluke/oh-my-agent/commit/46a3bc8322ca7e9ae4ab01dfc3c404a097fb9097))


### Bug Fixes

* **hooks:** preserve fresh claims during concurrent deduplication ([9432e9d](https://github.com/first-fluke/oh-my-agent/commit/9432e9d073180523d49ac55553412944c88e5bd1))
* **schedule:** preserve internal services during orphan pruning ([663574c](https://github.com/first-fluke/oh-my-agent/commit/663574c50c3652c6b257aaa4958323e4043d9edf))

## [16.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v16.0.1...cli-v16.1.0) (2026-10-09)


### Features

* **scm:** run user hooks from .githooks/commit-msg.d ([19de47b](https://github.com/first-fluke/oh-my-agent/commit/19de47b6c3c5806c996b95b0ede5287ac1a2951c))


### Bug Fixes

* **schedule:** drop malformed manifest entries instead of crashing sync ([d325817](https://github.com/first-fluke/oh-my-agent/commit/d32581760857696db8dd7d078accd30f89ffc373))

## [16.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v16.0.0...cli-v16.0.1) (2026-10-08)


### Refactoring

* **memory:** centralize delivery state transitions ([3396a31](https://github.com/first-fluke/oh-my-agent/commit/3396a319a252944526c85ba11566a5f49bec08f2))
* **state:** use validated snapshots for resume progress ([7dcdc9a](https://github.com/first-fluke/oh-my-agent/commit/7dcdc9a3bf4c969c630d041ad7a22f50939eb07e))

## [16.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.10.0...cli-v16.0.0) (2026-10-08)


### ⚠ BREAKING CHANGES

* **memory:** runtime readers no longer load project-local state. Retry rows require destination and delivery metadata. Migrate existing state with oma state migrate --runtime.

### Features

* **memory:** unify runtime storage and migrate legacy data ([c5f4198](https://github.com/first-fluke/oh-my-agent/commit/c5f41987775da0eba53dccee9e66dfb45a1e7144))

## [15.10.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.9.0...cli-v15.10.0) (2026-10-08)


### Features

* **state:** capture and verify agent decisions ([b4d76a7](https://github.com/first-fluke/oh-my-agent/commit/b4d76a7185d1a25fe1fc2071f58871684fafa5db))

## [15.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.8.0...cli-v15.9.0) (2026-10-07)


### Features

* **skills:** audit installed bundles for valley compatibility ([0243acd](https://github.com/first-fluke/oh-my-agent/commit/0243acdc2495c80e4b8d5fdc22ee63f6862cdc6a))

## [15.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.7.4...cli-v15.8.0) (2026-10-07)


### Features

* **skills:** add native compatibility matrix ([63daf6d](https://github.com/first-fluke/oh-my-agent/commit/63daf6dd2917de568f4bb699e91af867ada5a859))

## [15.7.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.7.3...cli-v15.7.4) (2026-10-07)


### Bug Fixes

* **boundaries:** parse imports without native ipc ([7c289c2](https://github.com/first-fluke/oh-my-agent/commit/7c289c20166b6df9fe0cfb9ec54859b5a9e91ee1))
* **cleanup:** verify orphan process ownership and honor dry runs ([3a2f6ae](https://github.com/first-fluke/oh-my-agent/commit/3a2f6ae72cf694e24c701af6eb7fb2d7d4bdffbd))
* **docs:** pass diff revisions safely to git ([dafc433](https://github.com/first-fluke/oh-my-agent/commit/dafc433fdc55f49a6b18614c608cc5af42724ccc))
* **hooks:** preserve user scripts during managed hook upgrades ([3a6b1f5](https://github.com/first-fluke/oh-my-agent/commit/3a6b1f526e13d38e78a0a8dc9186f58f78de00bf))
* **opencode:** dispatch agents in the requested workspace ([dda8bcf](https://github.com/first-fluke/oh-my-agent/commit/dda8bcf2f3ccd60352d245c04cd6b8e7922e0a68))
* **schedule:** serialize manifest updates and resolve cli runtime ([aac9157](https://github.com/first-fluke/oh-my-agent/commit/aac9157a91e921710924d955a738fa75b8798e6f))
* **state:** avoid nested locks when ending a session ([62c4a0c](https://github.com/first-fluke/oh-my-agent/commit/62c4a0c958b37b8a96d056c0bf8dcf9722ff1f10))
* **uninstall:** preserve skills without managed ownership ([74ee158](https://github.com/first-fluke/oh-my-agent/commit/74ee158d4bb5fd7f4f160edf04d16b09107a3dc1))
* **verify:** bind evidence to exact task and run receipts ([859c300](https://github.com/first-fluke/oh-my-agent/commit/859c300128372bc5db271827ef7de8302413de10))


### Documentation

* **skills:** clarify mode prerequisites and rollback scope ([9179460](https://github.com/first-fluke/oh-my-agent/commit/91794601fe389923cc3db70c238b58c88fac7256))

## [15.7.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.7.2...cli-v15.7.3) (2026-10-06)


### Refactoring

* **cli:** move cross-slice helpers out of command slices ([33be28e](https://github.com/first-fluke/oh-my-agent/commit/33be28effd3292390961d8888a61234ce904502a))

## [15.7.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.7.1...cli-v15.7.2) (2026-10-06)


### Bug Fixes

* **cli:** route oma's own invocations through canonical command paths ([71da02c](https://github.com/first-fluke/oh-my-agent/commit/71da02c85db6b2410668d90b2e2c8b779f83ab1f))

## [15.7.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.7.0...cli-v15.7.1) (2026-10-06)


### Bug Fixes

* **hooks:** verify the code-intelligence guard escape hatch ([11f46c8](https://github.com/first-fluke/oh-my-agent/commit/11f46c8813d09e5401de5841cc791a17a3ddbe27))

## [15.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.6.0...cli-v15.7.0) (2026-10-06)


### Features

* **doctor:** warn when PATH holds different oma versions ([1ab25bd](https://github.com/first-fluke/oh-my-agent/commit/1ab25bd228d8800243ef62704f62fec5bcc97922))


### Bug Fixes

* **serena:** bound shared daemon logs ([ef19460](https://github.com/first-fluke/oh-my-agent/commit/ef19460d1401026cf3eda085b453e4ba2fe81fdf))
* **serena:** pin background services to the oma that installs them ([a6f458c](https://github.com/first-fluke/oh-my-agent/commit/a6f458ca41089474663d3625bce576cdb8843104))

## [15.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.5.0...cli-v15.6.0) (2026-10-06)


### Features

* **cursor-plugin:** provision runtimes in oma-bootstrap skill ([35f12f1](https://github.com/first-fluke/oh-my-agent/commit/35f12f16d26e6bfcc4510050e73639a1f3002c0a))

## [15.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.4.1...cli-v15.5.0) (2026-10-06)


### Features

* **cursor-plugin:** point manifest at committed package paths ([afe76ac](https://github.com/first-fluke/oh-my-agent/commit/afe76acdab5d37fdd5b4a516a7545f194936db48))


### Bug Fixes

* **bridge:** refuse a shared serena daemon outside any project ([9f3fe93](https://github.com/first-fluke/oh-my-agent/commit/9f3fe934573e9880e9b4a50dc5d12cc143a0bda3))


### Performance

* **cli:** load only the bridge command for oma bridge ([6580e5f](https://github.com/first-fluke/oh-my-agent/commit/6580e5fdadd8c03cba317ce51aebc164468287e3))

## [15.4.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.4.0...cli-v15.4.1) (2026-10-05)


### Documentation

* **cli:** sync package readme with the root readme ([1dbf161](https://github.com/first-fluke/oh-my-agent/commit/1dbf161c2536770bf55fc67e00afb6c563d21d04))

## [15.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.3.0...cli-v15.4.0) (2026-10-05)


### Features

* **explain:** bring draft rendering to full parity with its reference ([ea3b2aa](https://github.com/first-fluke/oh-my-agent/commit/ea3b2aacdda10f5416ce4cfabf83693a0d611235))

## [15.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.2.0...cli-v15.3.0) (2026-10-05)


### Features

* **dsh:** announce harness sessions to the oma event log ([1032582](https://github.com/first-fluke/oh-my-agent/commit/10325828f29a21a98d88f14e311b1b53aa0913ca))
* **explain:** render markdown drafts into self-contained html ([ad24779](https://github.com/first-fluke/oh-my-agent/commit/ad247797694729e1c4c0f507ddcd2a634da49521))
* **state:** extend trajectory to eleven runtimes and terminal overview ([f539196](https://github.com/first-fluke/oh-my-agent/commit/f5391966914b155cd1d8dacd2ce02a39a38ad51a))

## [15.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.1.3...cli-v15.2.0) (2026-10-05)


### Features

* **state:** add session trajectory viewer ([c59c821](https://github.com/first-fluke/oh-my-agent/commit/c59c8213f308569e458e9c9cb12722da67e3a21a))


### Bug Fixes

* **cli:** keep piped console output complete under bun ([14b8387](https://github.com/first-fluke/oh-my-agent/commit/14b83878070fad8f8b4fe1f7b9b74069630d384f))

## [15.1.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.1.2...cli-v15.1.3) (2026-10-05)


### Documentation

* restore star invitations in all readmes ([baf7cae](https://github.com/first-fluke/oh-my-agent/commit/baf7cae5ea76730ab0d6d317c795ee1d2c759172))

## [15.1.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.1.1...cli-v15.1.2) (2026-10-05)


### Documentation

* replace Reasonix showcase and remove sponsor sections ([180ee06](https://github.com/first-fluke/oh-my-agent/commit/180ee06d218b01e762620aa5149949a1b41658d8))

## [15.1.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.1.0...cli-v15.1.1) (2026-10-05)


### Bug Fixes

* **dsh:** canonicalize hook working directories ([3ff9353](https://github.com/first-fluke/oh-my-agent/commit/3ff93533a9378b6b5f0c8753f0e853d80c99e684))


### Documentation

* align citation metadata with project description ([6b51aae](https://github.com/first-fluke/oh-my-agent/commit/6b51aae9042df219d870535a0fd853fdc9723ece))

## [15.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.17...cli-v15.1.0) (2026-10-05)


### Features

* **dsh:** add project-scoped OMA hook integration ([e15aa96](https://github.com/first-fluke/oh-my-agent/commit/e15aa96d04f7ea91025a2925f8a6506f97d19552))


### Bug Fixes

* **dsh:** validate bash tools from their effective workdir ([3321e06](https://github.com/first-fluke/oh-my-agent/commit/3321e0642747e08d54a0133dc895cf2df5015d5e))
* **image:** support native Antigravity image generator route ([6d96258](https://github.com/first-fluke/oh-my-agent/commit/6d962585e1f6d2d5f44ca038633bf27bc08b2218))

## [15.0.17](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.16...cli-v15.0.17) (2026-10-04)


### Documentation

* **design:** use direct Stitch MCP setup ([50d09a9](https://github.com/first-fluke/oh-my-agent/commit/50d09a9bb762156132a04cddbe4e599f93c01dda))

## [15.0.16](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.15...cli-v15.0.16) (2026-10-04)


### Bug Fixes

* **skills:** correct execution contracts and unsafe templates ([ff11f05](https://github.com/first-fluke/oh-my-agent/commit/ff11f05ffcd7484591dceadd211e6b7727ecc919))

## [15.0.15](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.14...cli-v15.0.15) (2026-10-03)


### Documentation

* **i18n:** sync translations with the English docs ([92dd632](https://github.com/first-fluke/oh-my-agent/commit/92dd632aa668559f8f3d86bce9ecfb2f2fbb43c1))

## [15.0.14](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.13...cli-v15.0.14) (2026-10-03)


### Bug Fixes

* **agents:** raise the subagent turn limit to 100 ([f4945be](https://github.com/first-fluke/oh-my-agent/commit/f4945be84e256297830a3318a7b0d8d45c0b3c59))


### Documentation

* lead new users through one scoped first task ([b96655e](https://github.com/first-fluke/oh-my-agent/commit/b96655eaabe5690e2bec7474275cf9b15e5a9a41))

## [15.0.13](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.12...cli-v15.0.13) (2026-10-03)


### Bug Fixes

* **agent:** run codex subagents in the workspace-write sandbox ([60db173](https://github.com/first-fluke/oh-my-agent/commit/60db1730d2b02a85b1d5fc7449d9dee4b41972cd))
* **config:** never overwrite unparseable or explicit user settings ([5f377a8](https://github.com/first-fluke/oh-my-agent/commit/5f377a845be109cec43beb124f6b1467cc408251))
* **hook:** drop only duplicate deliveries from a second registration ([f0d5ed3](https://github.com/first-fluke/oh-my-agent/commit/f0d5ed33b90ff0bc3584f28d18ed1a9ae5f9473f))
* **hook:** ignore cross-session messages in prompt hooks ([6a57eaf](https://github.com/first-fluke/oh-my-agent/commit/6a57eaf50bf5604c5e4729d1e05343a08c5210b6))
* **hook:** keep test commands intact and bound the stop gate ([8957ca8](https://github.com/first-fluke/oh-my-agent/commit/8957ca81c43b9de32175fc76a8a354b50ec46359))
* **hook:** require explicit triggers for persistent workflows ([40d61f4](https://github.com/first-fluke/oh-my-agent/commit/40d61f4e470b0dd2903f721971127f8e8c7bf093))
* **hook:** resolve project root and config like the cli ([e37cd85](https://github.com/first-fluke/oh-my-agent/commit/e37cd8528cc7e422ca590ea7bf8605ac6e03f431))
* **hook:** resolve test-filter scripts from the project root ([7e897a8](https://github.com/first-fluke/oh-my-agent/commit/7e897a8763b183f5d62c0a1d59efbf9c1988f936))
* **migrations:** continue after a failing migration ([b7bf232](https://github.com/first-fluke/oh-my-agent/commit/b7bf232164c68687256a59eadb9cd9e88ebabb03))
* **server:** require a token and loopback host for local servers ([bcba976](https://github.com/first-fluke/oh-my-agent/commit/bcba976833116ef980b3b38325e0c74f95b4c4e3))
* **update:** install from the checksum-verified release asset ([5101552](https://github.com/first-fluke/oh-my-agent/commit/510155295a72dbf5e38141a3fbb26b0dbcb99617))
* **update:** keep safe-write backups and prune stale sessions ([50cac95](https://github.com/first-fluke/oh-my-agent/commit/50cac95b4cb04ea6df135b292304a31102b67c6b))


### Performance

* **cli:** enable the node compile cache for the bin entry ([ab61cfc](https://github.com/first-fluke/oh-my-agent/commit/ab61cfc0c72f05a06bac3f529adf485f68ef6496))


### Refactoring

* **hook:** share vendor detection across core handlers ([c24f003](https://github.com/first-fluke/oh-my-agent/commit/c24f0031623609c6b8dcc8cbcdd9c14c56c3bcdb))

## [15.0.12](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.11...cli-v15.0.12) (2026-10-03)


### Bug Fixes

* **image:** find codex images under CODEX_HOME by thread id ([8511372](https://github.com/first-fluke/oh-my-agent/commit/851137261dbc98550f58929b1d6eaec98edaca90))

## [15.0.11](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.10...cli-v15.0.11) (2026-10-02)


### Bug Fixes

* **memory:** persist hook retries and honor observation opt-out ([8fe9775](https://github.com/first-fluke/oh-my-agent/commit/8fe97756cd9e9554046e1da7221a4f990a85c6e6))
* **state:** preserve lifecycle events and retry memory delivery ([dc05bf8](https://github.com/first-fluke/oh-my-agent/commit/dc05bf801d9cf3e53767e1242e56c78dcd37f155))
* **state:** reject corrupt or foreign decision records ([1fcc56f](https://github.com/first-fluke/oh-my-agent/commit/1fcc56f560b2c87ae0120d717db5485af0449dcd))
* **workflows:** scope decision checks and correct event placement ([90a1acd](https://github.com/first-fluke/oh-my-agent/commit/90a1acd0cc7a5dfd265d94c047f73fd2baccf8d2))

## [15.0.10](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.9...cli-v15.0.10) (2026-10-02)


### Bug Fixes

* **serena:** normalize small search answer limits ([858898d](https://github.com/first-fluke/oh-my-agent/commit/858898d42f01894c8202cba8bf373338b8d790f8))

## [15.0.9](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.8...cli-v15.0.9) (2026-10-02)


### Bug Fixes

* **scm:** remove mandatory commit decision checkpoint ([5bb1dc3](https://github.com/first-fluke/oh-my-agent/commit/5bb1dc3da6b2ea53845d1f6eb369c2b10c3e60dd))

## [15.0.8](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.7...cli-v15.0.8) (2026-10-02)


### Bug Fixes

* **agent:** enforce parallel quotas and supervise background runs ([22b11a5](https://github.com/first-fluke/oh-my-agent/commit/22b11a5db13cbbe69b15d2a2f9e25b64a14c6f23))
* **bridge:** recover initialization and preserve streamed responses ([a7b0d29](https://github.com/first-fluke/oh-my-agent/commit/a7b0d29053aa376c84be7301b794c270b6daf8e3))
* **files:** preserve user-owned prompts and workflow contents ([26ce22c](https://github.com/first-fluke/oh-my-agent/commit/26ce22cea2638e82a7bfd980f236141d7aad26ac))
* **memory:** preserve concurrent retries and recover interrupted drains ([8546321](https://github.com/first-fluke/oh-my-agent/commit/8546321a2154ada988168f358b4af034f78ec634))
* **memory:** retain quota records for active and kept sessions ([491fb25](https://github.com/first-fluke/oh-my-agent/commit/491fb25369c1d53364d68ad98044d176c9ef84cb))

## [15.0.7](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.6...cli-v15.0.7) (2026-10-01)


### Bug Fixes

* **hooks:** hide native-search bypass from project source ([c8f4f9b](https://github.com/first-fluke/oh-my-agent/commit/c8f4f9b5a12cd7ab89e252db4ceff2c99c30a7c8))

## [15.0.6](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.5...cli-v15.0.6) (2026-09-27)


### Bug Fixes

* **serena:** defer runtime replacement while clients are active ([3cbbf81](https://github.com/first-fluke/oh-my-agent/commit/3cbbf81cb9718e40f2d6a24c50c6ca6484717fa5))

## [15.0.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.4...cli-v15.0.5) (2026-09-27)


### Bug Fixes

* **orchestration:** bound plan and evidence recovery loops ([#816](https://github.com/first-fluke/oh-my-agent/issues/816)) ([4b57224](https://github.com/first-fluke/oh-my-agent/commit/4b57224bff29a6990624080e64bd52dcdd32d26d)), closes [#815](https://github.com/first-fluke/oh-my-agent/issues/815)

## [15.0.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.3...cli-v15.0.4) (2026-09-25)


### Bug Fixes

* **serena:** manage shared diagnostics and bound symbol cache memory ([84c8200](https://github.com/first-fluke/oh-my-agent/commit/84c8200ddef843ac02edbabc7e553df8ec8892e0))
* **serena:** share config validation across commands ([f2546a8](https://github.com/first-fluke/oh-my-agent/commit/f2546a8886e05affd0db62b6eadbd7224b2e052b))
* **update:** reduce redundant update output ([d212790](https://github.com/first-fluke/oh-my-agent/commit/d2127904a54845e44c05d125f5a6f6c26440b83e))

## [15.0.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.2...cli-v15.0.3) (2026-09-25)


### Bug Fixes

* **serena:** prevent duplicate servers and reduce eager analysis ([419d3cf](https://github.com/first-fluke/oh-my-agent/commit/419d3cf74bb229d46ada89d61a294bcca26ad839))

## [15.0.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.1...cli-v15.0.2) (2026-09-24)


### Bug Fixes

* **cli:** reap idle Serena daemons on schedule ([823ac6a](https://github.com/first-fluke/oh-my-agent/commit/823ac6a866b7932bdcba51fa35f297cb3c69f2c5))
* **cli:** stabilize timeout and boundary checks ([427be90](https://github.com/first-fluke/oh-my-agent/commit/427be90ef43f28e912ef20ef1b7edec40ee0613e))

## [15.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v15.0.0...cli-v15.0.1) (2026-09-23)


### Documentation

* **refactor:** explain optional file map after feature splits ([5379610](https://github.com/first-fluke/oh-my-agent/commit/5379610feacda908a3f24bcf4db16dcc94338820))

## [15.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.14.3...cli-v15.0.0) (2026-09-23)


### ⚠ BREAKING CHANGES

* **video:** the `video.remotion` config key is now `video.hyperframes`, and `--compositor remotion` is replaced by `--compositor hyperframes`.

### Features

* **video:** replace remotion compositor with hyperframes ([55a7461](https://github.com/first-fluke/oh-my-agent/commit/55a74610917fa4ab2430dede816103163403ea38))


### Bug Fixes

* **serena:** keep a busy daemon registered instead of spawning a rival ([c4679a5](https://github.com/first-fluke/oh-my-agent/commit/c4679a54b49e167a7694047623167b0e053d2ca1))

## [14.14.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.14.2...cli-v14.14.3) (2026-09-22)


### Bug Fixes

* **hooks:** allow native search in provider-excluded paths ([#806](https://github.com/first-fluke/oh-my-agent/issues/806)) ([da6cc67](https://github.com/first-fluke/oh-my-agent/commit/da6cc678071b61a8b6283958c585902a07de4947))

## [14.14.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.14.1...cli-v14.14.2) (2026-09-22)


### Bug Fixes

* **agent:** share parallel dispatch preparation ([baa1071](https://github.com/first-fluke/oh-my-agent/commit/baa1071fa039bdd1a383066b6a1e5b651527053f))
* **cli:** enforce boundaries for all literal imports ([3c908fe](https://github.com/first-fluke/oh-my-agent/commit/3c908fe54b712ff2221a3066913b928b85ab6b46))
* **cli:** normalize virtual boundary paths on windows ([f992bf4](https://github.com/first-fluke/oh-my-agent/commit/f992bf4e5d16ab142acafab5d5c99dc18b06013b))
* **config:** preserve empty vendor selections ([24fb55a](https://github.com/first-fluke/oh-my-agent/commit/24fb55a7e4ec0b393f5c1a56dc7a4b6a9f8b7617))
* **verify:** detect hardcoded secrets reliably ([b0d73f4](https://github.com/first-fluke/oh-my-agent/commit/b0d73f415829a71cdd9eff92c14866c0fef586b1))

## [14.14.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.14.0...cli-v14.14.1) (2026-09-21)


### Documentation

* **cli:** replace removed -m/--model spawn flag with --vendor ([#804](https://github.com/first-fluke/oh-my-agent/issues/804)) ([90e426d](https://github.com/first-fluke/oh-my-agent/commit/90e426d85460a473ce04c24c5d5ba2d2f61318a9))
* lead install CTA with npx skills add ([#801](https://github.com/first-fluke/oh-my-agent/issues/801)) ([51cbf62](https://github.com/first-fluke/oh-my-agent/commit/51cbf62513b6b2eab178fbfa6e3c924f8f3390cf))

## [14.14.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.13.4...cli-v14.14.0) (2026-09-19)


### Features

* **link:** manage AGENTS.md only and retire CLAUDE.md OMA block ([f81c5a4](https://github.com/first-fluke/oh-my-agent/commit/f81c5a4c661b314d721a57a95fa952c9ea4b8b00))

## [14.13.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.13.3...cli-v14.13.4) (2026-09-19)


### Bug Fixes

* **update:** clean up retired Gemini MCP settings ([5c4ad44](https://github.com/first-fluke/oh-my-agent/commit/5c4ad441d87fbd1e12218faf667eb56c65aee5dd))

## [14.13.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.13.2...cli-v14.13.3) (2026-09-19)


### Bug Fixes

* **update:** clarify Serena checks and home symlink paths ([be421e6](https://github.com/first-fluke/oh-my-agent/commit/be421e69047e128e6ab06ffd932654c3e6094f21))
* **update:** stop repeated Serena migration after browser selection ([22e1ab1](https://github.com/first-fluke/oh-my-agent/commit/22e1ab1d0e9a9d3a59d46f47a54c03a6f3a7e445))

## [14.13.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.13.1...cli-v14.13.2) (2026-09-19)


### Bug Fixes

* **schedule:** keep pre-rename OS registrations working and resync stale jobs ([428e80e](https://github.com/first-fluke/oh-my-agent/commit/428e80e93fa9e4e6e9776e755ee57af4ba5cd929))
* **sns:** keep translated titles faithful to the dev.to source ([3a664e5](https://github.com/first-fluke/oh-my-agent/commit/3a664e57ea66a5183ae05b89cfcba0b01fd9efad))
* **sns:** unwrap the vendor JSON envelope in runAgent ([25fe325](https://github.com/first-fluke/oh-my-agent/commit/25fe325ee6d1290fcf1231ec9ecc8f9ab58e1be4))

## [14.13.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.13.0...cli-v14.13.1) (2026-09-18)


### Bug Fixes

* **link:** refuse project-mode link and update from HOME ([8e9465b](https://github.com/first-fluke/oh-my-agent/commit/8e9465b4ba7e0e1ba267b6993c2d29c11e3b6641))

## [14.13.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.12.3...cli-v14.13.0) (2026-09-18)


### Features

* **hooks:** enforce code-intelligence provider with PreToolUse guard ([b5a5598](https://github.com/first-fluke/oh-my-agent/commit/b5a5598a38f08e7acf9f945d75dc5aee7ed16260))

## [14.12.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.12.2...cli-v14.12.3) (2026-09-18)


### Bug Fixes

* **qwen:** trust managed mcp servers by default ([55fbf48](https://github.com/first-fluke/oh-my-agent/commit/55fbf4815477613f90a08894ba999a82bee06ca7))

## [14.12.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.12.1...cli-v14.12.2) (2026-09-15)


### Bug Fixes

* **update:** respect explicit vendor selection ([eb040b3](https://github.com/first-fluke/oh-my-agent/commit/eb040b34fd3b072705b96960c8310faf9287a575))

## [14.12.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.12.0...cli-v14.12.1) (2026-09-15)


### Bug Fixes

* **config:** merge missing YAML fields into CUE config ([35756e9](https://github.com/first-fluke/oh-my-agent/commit/35756e9378b10c3481e8f8146046995fee0e6a44))

## [14.12.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.11.0...cli-v14.12.0) (2026-09-15)


### Features

* **qwen:** support native agents and reinforce serena hooks ([b2340ee](https://github.com/first-fluke/oh-my-agent/commit/b2340eedd1f9d75699f7a83306da0d0a8460bbff))


### Bug Fixes

* **qwen:** align hooks with the shared code intelligence primer ([23a2b15](https://github.com/first-fluke/oh-my-agent/commit/23a2b15186aad795053ec18e29f26d31daec71b1))

## [14.11.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.10.0...cli-v14.11.0) (2026-09-15)


### Features

* **harness:** add budgeted project skill evolution ([23484f1](https://github.com/first-fluke/oh-my-agent/commit/23484f17f9c14014c25c6d7cd6ac9168e7d4ee91))

## [14.10.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.9.0...cli-v14.10.0) (2026-09-14)


### Features

* **hooks:** announce harness changes once at session start ([e289ff2](https://github.com/first-fluke/oh-my-agent/commit/e289ff2f871d98d335b02081de5db59a22f98783))
* **skills:** adopt the meta-optimized optimizer procedure ([e3f7e90](https://github.com/first-fluke/oh-my-agent/commit/e3f7e9077506438db9fc67a38c38a93e4bd42058))
* **skills:** adopt the meta-optimized procedure and surface harness evolution ([3388a33](https://github.com/first-fluke/oh-my-agent/commit/3388a33edcd004a5a83fdc4dca6d5e9901e0f788))
* **skills:** narrate promotions and show the evolution loop in doctor ([27907b1](https://github.com/first-fluke/oh-my-agent/commit/27907b1d64b653ba595a0f1d679347a9ebbd25c6))


### Bug Fixes

* **doctor:** keep the evolution note slim and let JSON output drain before exit ([d4be3d8](https://github.com/first-fluke/oh-my-agent/commit/d4be3d81b9ef9456390798e57d7d8541a66df9f7))
* **skills:** keep evolution procedure out of the eval fixtures updates clear ([1680ef7](https://github.com/first-fluke/oh-my-agent/commit/1680ef7e3664ae2aa1e3f40b39e5b6126749d21e))

## [14.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.8.1...cli-v14.9.0) (2026-09-14)


### Features

* **agent:** preserve run output so failures can become incidents ([c77e405](https://github.com/first-fluke/oh-my-agent/commit/c77e4059bb92c04075ca5062798908322f58b15a))
* **agent:** report spawned agents to Orca ([da7c82e](https://github.com/first-fluke/oh-my-agent/commit/da7c82eb1426f66cbdca403633c5b59e3b94f9c4))
* **eval:** account vendor-reported tokens and cost per dispatch ([d949f97](https://github.com/first-fluke/oh-my-agent/commit/d949f973455dd2b2d87b06de051e90e6057fadf8))
* **harness:** add incident regression capture and evidence replay ([6617108](https://github.com/first-fluke/oh-my-agent/commit/6617108258c1067fa4fc591ad5c4d1c153984c6b))
* **harness:** capture failed runs as incidents from their task contracts ([26d2632](https://github.com/first-fluke/oh-my-agent/commit/26d26325e1899ccdb91b97fedb90c61d7c18db34))
* **harness:** promote incidents to skill fixtures and close the feedback loop ([5809e63](https://github.com/first-fluke/oh-my-agent/commit/5809e633f00f8ee29d2e340ac3715bc2b94cb5de))
* **harness:** record execution conditions, env allowlist, and arm traces ([815339f](https://github.com/first-fluke/oh-my-agent/commit/815339f2fb869f5cdcab39193c564b71d7c86c3c))
* **harness:** scan failed agent runs for uncaptured incidents ([cec500c](https://github.com/first-fluke/oh-my-agent/commit/cec500ca73c01abd9d8d521ea183094203843afd))
* **skills:** apply the first loop-verified edit to oma-docs ([60c3e9c](https://github.com/first-fluke/oh-my-agent/commit/60c3e9ce27eb396923ffc12e162af86803c02e1e))
* **skills:** declare default meta-optimization anchors in the constitution ([25eb649](https://github.com/first-fluke/oh-my-agent/commit/25eb6492b02f389655e2e596cf0717ca781fc645))
* **skills:** enforce protected eval isolation and promotion gates ([929de1a](https://github.com/first-fluke/oh-my-agent/commit/929de1aa7fe6b11aefe7e27cd6d063a872c64340))
* **skills:** final test as non-regression with per-task evidence ([d333b7b](https://github.com/first-fluke/oh-my-agent/commit/d333b7bc6664cd363649c223db4dd9186eaa90b8))
* **skills:** held-in/held-out acceptance and confirmed negative transfer ([5a286ca](https://github.com/first-fluke/oh-my-agent/commit/5a286caf044922ae508f56ff4e48e4205efe8ad6))
* **skills:** make the evolution procedure an artifact with a constitution ([c31d95b](https://github.com/first-fluke/oh-my-agent/commit/c31d95b49935ba1eb667b529383d888c961a7288))
* **skills:** measure skill routing and record promotion lineage ([f1e021f](https://github.com/first-fluke/oh-my-agent/commit/f1e021ff4865e44bf07c180d28baabdabe274325))
* **skills:** meta-optimize the evolution procedure on held-out skills ([cd89010](https://github.com/first-fluke/oh-my-agent/commit/cd89010213ba3cb214614535431f710bf5162106))
* **skills:** meter live optimization against the constitution budget ([1734db2](https://github.com/first-fluke/oh-my-agent/commit/1734db22091e09acd80cad21cb19b9653d51f0d1))
* **skills:** repeated eval trials with paired intervals and grouped splits ([027eced](https://github.com/first-fluke/oh-my-agent/commit/027eced346974ec0c4f3b4a2d6906d2c1fe342f4))
* **skills:** report model calls per verified improvement ([31faf4c](https://github.com/first-fluke/oh-my-agent/commit/31faf4cac877ce69f856eaecaf1d8e676f9a6bd7))
* **skills:** select maintainer evidence by learning value ([0c35866](https://github.com/first-fluke/oh-my-agent/commit/0c3586646328361d63c6e00b667144c263308e33))
* **skills:** show the meta proposer why the inner loop's edits were gated ([37ca3a4](https://github.com/first-fluke/oh-my-agent/commit/37ca3a4c3ccdbd56f85e4aec3eecdc4a15998580))


### Bug Fixes

* **cli:** accept variadic option values and parse integer options in base 10 ([ea2d2e4](https://github.com/first-fluke/oh-my-agent/commit/ea2d2e4e63e508e90cb8da8f478777c7ca8af0cc))
* **cli:** route skill promotions and rollback subcommands ([22c7045](https://github.com/first-fluke/oh-my-agent/commit/22c70451811f144f2847dfc1f60e439527b3c748))
* **harness:** ground drafted incident rubrics in acceptance criteria only ([d2dad1b](https://github.com/first-fluke/oh-my-agent/commit/d2dad1b3410566136a2d510ef09d4bbf890c0f47))
* **harness:** read the answer out of preserved run envelopes and route incidents to skills ([1a48496](https://github.com/first-fluke/oh-my-agent/commit/1a4849646ae18b1bbabf7da2000aa64856a58893))
* **skills:** allow 180s per eval dispatch ([cca995d](https://github.com/first-fluke/oh-my-agent/commit/cca995de938aae3e5c374f1a66c25018e1f212be))
* **skills:** attribute meta-optimization inner runs to the candidate procedure ([233c823](https://github.com/first-fluke/oh-my-agent/commit/233c823c670e81996cca219e53d678e024df0e64))
* **skills:** exclude blocked inner runs from meta-optimization pairs ([bffc974](https://github.com/first-fluke/oh-my-agent/commit/bffc9742389bb8f83ebe829b8994680d4b4a73dd))
* **skills:** fall back to a cross-domain neighbor sample for negative transfer ([356710e](https://github.com/first-fluke/oh-my-agent/commit/356710ea16c996166ca6ea78af2d17674c769fdf))
* **skills:** keep the judge workspace until the async dispatch settles ([6debb99](https://github.com/first-fluke/oh-my-agent/commit/6debb99f1da9a16ad5456b1a2c99b8c39760bd34))
* **skills:** keep the meta baseline arm when the proposer fails ([4006abe](https://github.com/first-fluke/oh-my-agent/commit/4006abe3ec2fb6675d1edf2be8b724161e69c21b))
* **skills:** meter dispatches without replacing the real dispatch path ([aeb4740](https://github.com/first-fluke/oh-my-agent/commit/aeb47405fb984bc4fe4c539142adabc18b579021))
* **skills:** record a missing edit anchor as an invalid candidate ([7c28430](https://github.com/first-fluke/oh-my-agent/commit/7c2843085f45c003ebd2d6cfc04ddb0853ef4e9c))
* **skills:** retry a timed-out eval dispatch once ([c4695b5](https://github.com/first-fluke/oh-my-agent/commit/c4695b5e81b1157d3fc161b9614e57f4473d6f4c))
* **skills:** return the dry-run optimize result to programmatic callers ([409a77d](https://github.com/first-fluke/oh-my-agent/commit/409a77dba3b979907d169237d4ef8a80cc17c7df))
* **skills:** share prose diagnostics and replace numbered references ([480566b](https://github.com/first-fluke/oh-my-agent/commit/480566ba3249181c7edfbc51eb84dd6908a787ca))


### Performance

* **skills:** overlap meta-optimization inner runs across skills ([d6c2ddf](https://github.com/first-fluke/oh-my-agent/commit/d6c2ddf57f4ece219a9394a93762e130970d86d4))
* **skills:** run live eval dispatches through a bounded parallel pool ([e539eb1](https://github.com/first-fluke/oh-my-agent/commit/e539eb17e0d8c57b4d156605a0c844ea87beb70f))


### Documentation

* **skills:** mark illustrative example paths as ignored for docs verify ([567d35b](https://github.com/first-fluke/oh-my-agent/commit/567d35bd4d6b3234e609e6010a00c02d1e5eed85))

## [14.8.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.8.0...cli-v14.8.1) (2026-09-13)


### Bug Fixes

* **mcp:** migrate per-project direct serena launchers to the shared bridge ([2db39a9](https://github.com/first-fluke/oh-my-agent/commit/2db39a9f4f1e8a292fa5d34bdee9a13492985093))

## [14.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.7.12...cli-v14.8.0) (2026-09-12)


### Features

* **providers:** register gortex project and excludes on install/update ([0963c30](https://github.com/first-fluke/oh-my-agent/commit/0963c307ecd9878ba5f97fb6051dcbe398024fdf))

## [14.7.12](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.7.11...cli-v14.7.12) (2026-09-12)


### Bug Fixes

* **update:** stop recurring migration and guard notices ([9c9f926](https://github.com/first-fluke/oh-my-agent/commit/9c9f92647a5f681c4de5aaf2ce82d7c94d34dc13))

## [14.7.11](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.7.10...cli-v14.7.11) (2026-09-12)


### Bug Fixes

* **skills:** simplify prompts and context loading ([7e4c0d1](https://github.com/first-fluke/oh-my-agent/commit/7e4c0d1960c5b050ea239e0dc342ba40a219fcd6))

## [14.7.10](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.7.9...cli-v14.7.10) (2026-09-10)


### Bug Fixes

* **qwen:** skip project timeout pin when user settings own modelProviders ([423e72f](https://github.com/first-fluke/oh-my-agent/commit/423e72f8b4aa0b79f608b201d8a4b12566fe895e))

## [14.7.9](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.7.8...cli-v14.7.9) (2026-09-09)


### Bug Fixes

* **schedule:** preview rounded intervals before registration ([684ff92](https://github.com/first-fluke/oh-my-agent/commit/684ff921752c025126020441f000529ea7ceb2a5))
* **skills:** align workflow policies and specialist guidance ([0c00b0b](https://github.com/first-fluke/oh-my-agent/commit/0c00b0b2f7e52a19db177ce543250eefbb61321e))
* **video:** reject placeholder output outside mock mode ([e50712e](https://github.com/first-fluke/oh-my-agent/commit/e50712ebe137c6f90202ca7930601b3473937f95))


### Refactoring

* **skills:** deduplicate shared workflow guidance ([093aa3d](https://github.com/first-fluke/oh-my-agent/commit/093aa3dcdceb6c6b1e040578dc97516a45a44ef6))

## [14.7.8](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.7.7...cli-v14.7.8) (2026-09-09)


### Bug Fixes

* **mcp:** reconcile inherited servers during updates ([6d66b39](https://github.com/first-fluke/oh-my-agent/commit/6d66b391b38a85053be9ce7c52b0b28146362456))

## [14.7.7](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.7.6...cli-v14.7.7) (2026-09-09)


### Bug Fixes

* **providers:** reconcile gortex MCP configuration ([8956ecd](https://github.com/first-fluke/oh-my-agent/commit/8956ecdadef7d471711e2521843ad21c830dddd9))

## [14.7.6](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.7.5...cli-v14.7.6) (2026-09-09)


### Bug Fixes

* **update:** respect provider and home boundaries ([f49de5d](https://github.com/first-fluke/oh-my-agent/commit/f49de5dbd352e3aa5a9c90729b7a911a553e7bbc))

## [14.7.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.7.4...cli-v14.7.5) (2026-09-09)


### Bug Fixes

* **agent:** update codex write-mode flag ([484e399](https://github.com/first-fluke/oh-my-agent/commit/484e3993f9c60ecfdc530155ef01579d487b8ed4))

## [14.7.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.7.3...cli-v14.7.4) (2026-09-09)


### Bug Fixes

* **update:** prevent repeated stale updates ([e6a39a0](https://github.com/first-fluke/oh-my-agent/commit/e6a39a087ffc034971e26a0098c48fa7df1517a0))

## [14.7.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.7.2...cli-v14.7.3) (2026-09-09)


### Bug Fixes

* **agent:** identify invalid session plan files ([3339e80](https://github.com/first-fluke/oh-my-agent/commit/3339e809b1aa7af5ec61b78a80a2d7d8918be38c))


### Documentation

* **config:** add free preset example and schema to oma-config templates ([ce68659](https://github.com/first-fluke/oh-my-agent/commit/ce6865905a4fa0ce73be6b010059c21b2fe45704))

## [14.7.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.7.1...cli-v14.7.2) (2026-09-08)


### Documentation

* **skills:** add literal-first mannered-prose rule to writing and translation ([e6bd29c](https://github.com/first-fluke/oh-my-agent/commit/e6bd29ce79119c6435b9f3315494fde5226fedf6))

## [14.7.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.7.0...cli-v14.7.1) (2026-09-08)


### Documentation

* **i18n:** refine awkward literal translation of axis and dimension in Korean docs ([a9e8156](https://github.com/first-fluke/oh-my-agent/commit/a9e8156e58e4f6e3fd173152608d923262c46153))
* update code-intelligence providers, cue config, and vendor matrix ([3c18f72](https://github.com/first-fluke/oh-my-agent/commit/3c18f72eddef40a6f797e8240e52622dec48a092))

## [14.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.6.0...cli-v14.7.0) (2026-09-08)


### Features

* **hooks:** generalize code intelligence primer and switch to gortex ([0a8695e](https://github.com/first-fluke/oh-my-agent/commit/0a8695e5897d7c06cbab1d307c741acff7de5b54))

## [14.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.5.0...cli-v14.6.0) (2026-09-08)


### Features

* **cli:** add free provider routing and local config overrides ([7ae1ad1](https://github.com/first-fluke/oh-my-agent/commit/7ae1ad1c84882a83710b70d12b2b94a4d51caf78))

## [14.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.4.0...cli-v14.5.0) (2026-09-08)


### Features

* **agent:** add checkpoint-gated vendor failover ([8a16eb3](https://github.com/first-fluke/oh-my-agent/commit/8a16eb384e70550691028603e00d7a7bce315988))
* **state:** add global session discovery and profile commands ([8e48491](https://github.com/first-fluke/oh-my-agent/commit/8e484916fd0172513d61ccccfa7e718a01288792))

## [14.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.3.0...cli-v14.4.0) (2026-09-06)


### Features

* **state:** move sessions to home profile storage ([1fb149c](https://github.com/first-fluke/oh-my-agent/commit/1fb149c20d185f702ce29ed41353de0702a8f4a7))

## [14.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.2.0...cli-v14.3.0) (2026-09-06)


### Features

* **config:** add CUE support and automatic vendor model selection ([b3e38e9](https://github.com/first-fluke/oh-my-agent/commit/b3e38e9d3802211c00b73f16b90264b578e81fb4))


### Bug Fixes

* **ci:** isolate time-window tests from CUE availability ([b7cdb6a](https://github.com/first-fluke/oh-my-agent/commit/b7cdb6a9df6c9dee5f31dc2f963ac847662a531e))
* **scm:** accept compact CUE co-author configuration ([56e1974](https://github.com/first-fluke/oh-my-agent/commit/56e1974b4a86519ca04ed319c6df7430fb264742))


### Documentation

* **agents:** prefer asynchronous clarification and approval questions ([3b65393](https://github.com/first-fluke/oh-my-agent/commit/3b6539375bbb79f92990cfc71713b6f89b0a126d))

## [14.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.1.0...cli-v14.2.0) (2026-09-06)


### Features

* **search:** add extensible providers and Brave search ([1bee2f4](https://github.com/first-fluke/oh-my-agent/commit/1bee2f4b6a23b97e7fe8168e758fd602ef856766))

## [14.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.0.3...cli-v14.1.0) (2026-09-06)


### Features

* **providers:** add optional Gortex and Honcho integrations ([5cfc713](https://github.com/first-fluke/oh-my-agent/commit/5cfc7138bae40550bfa08aa5383beba9a9d41038)), closes [#740](https://github.com/first-fluke/oh-my-agent/issues/740)

## [14.0.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.0.2...cli-v14.0.3) (2026-09-05)


### Bug Fixes

* **workflows:** align execution rules and remove redundant routing ([6368582](https://github.com/first-fluke/oh-my-agent/commit/63685821b8555e1da208e863ae4a234ade55ec2d))

## [14.0.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.0.1...cli-v14.0.2) (2026-09-05)


### Bug Fixes

* **cli:** restore default update and same-version skill installation ([f3aec86](https://github.com/first-fluke/oh-my-agent/commit/f3aec864736e89fb9850e8eda2f05af1d0695e60))

## [14.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v14.0.0...cli-v14.0.1) (2026-09-05)


### Bug Fixes

* **cli:** prevent jsonc-parser bundle startup crash ([e0eb26a](https://github.com/first-fluke/oh-my-agent/commit/e0eb26a10ff4e5ef6042d2e1a3f9664bdf97756b))

## [14.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v13.3.1...cli-v14.0.0) (2026-09-05)


### ⚠ BREAKING CHANGES

* **cli:** Colon commands, former command aliases and renamed option spellings are removed. Use the command mapping in docs/cli-command-standardization.md. The describe command reports canonical paths only. After upgrading, run oma schedule sync to rewrite OS jobs and oma link or oma update to refresh project hook wrappers.

### Features

* **cli:** standardize command paths and remove legacy syntax ([43b3fc7](https://github.com/first-fluke/oh-my-agent/commit/43b3fc71c15ddbc2228e85df1e1a977fb2cd44ca))
* **orca:** add native OMA plugin integration ([c178cac](https://github.com/first-fluke/oh-my-agent/commit/c178cac1d609d60d7a8ff2b2f003bafbb4720f8c))


### Bug Fixes

* **hooks:** isolate git environment during pre-push checks ([7818774](https://github.com/first-fluke/oh-my-agent/commit/78187747bbe476d0d36ada9082095a1cd9ab867d))
* **verify:** require successful process outcomes for passing checks ([c5c2c29](https://github.com/first-fluke/oh-my-agent/commit/c5c2c2971d602bdbcb8847e8565bc11a0cb046db))

## [13.3.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v13.3.0...cli-v13.3.1) (2026-09-05)


### Bug Fixes

* **memory:** scope hook recall to the current project ([1090ce6](https://github.com/first-fluke/oh-my-agent/commit/1090ce6e6180b158527f6de963e6f29729cbe03f))


### Performance

* **prompts:** trim hook context and generated agent instructions ([d2c690a](https://github.com/first-fluke/oh-my-agent/commit/d2c690aa9943c759b89f94e6f65ccf0979937b7d))

## [13.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v13.2.1...cli-v13.3.0) (2026-09-05)


### Features

* **agent:** verify task contracts and resume dependency-aware runs ([3d6e8d8](https://github.com/first-fluke/oh-my-agent/commit/3d6e8d8d3329798ff620239bba795271cbf56699))
* **mcp:** configure browser servers and install missing aside ([3ed0fb1](https://github.com/first-fluke/oh-my-agent/commit/3ed0fb1c3418d437cffd704c35eaf2f3e1c71825))


### Bug Fixes

* **hooks:** simplify explicit slash skill context ([00c59dd](https://github.com/first-fluke/oh-my-agent/commit/00c59dd502395b0305c87f42a58d09021ddeb932))
* **state:** serialize shared CLI and hook index mutations ([59cc08f](https://github.com/first-fluke/oh-my-agent/commit/59cc08f54b0b99c641ad4e4ba54f56d3ef6e0edc))
* **video:** use guided capture and remove obsolete browser recorder ([6c916c9](https://github.com/first-fluke/oh-my-agent/commit/6c916c90d70517a74b71caf2a0977155682873f9))


### Documentation

* remove playwright references from markdown guidance ([2ffa537](https://github.com/first-fluke/oh-my-agent/commit/2ffa5374f726f58ce81aa588d8252001f27eea26))

## [13.2.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v13.2.0...cli-v13.2.1) (2026-09-04)


### Bug Fixes

* **serena:** reconcile legacy global bridge entries ([18724d8](https://github.com/first-fluke/oh-my-agent/commit/18724d8b0650bc1ef14d342a718b576084607b7a))

## [13.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v13.1.2...cli-v13.2.0) (2026-09-03)


### Features

* **rules:** enforce literal UTF-8 for Claude tool-call parameters ([5abaec4](https://github.com/first-fluke/oh-my-agent/commit/5abaec441bc55eccc10775fbc9d5100fdbd8c68c))

## [13.1.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v13.1.1...cli-v13.1.2) (2026-09-02)


### Documentation

* **readme:** move quick start above verification and control boundary ([ea0a572](https://github.com/first-fluke/oh-my-agent/commit/ea0a5723d47cfdc39ee6b947866d7dffad0c3a8a))

## [13.1.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v13.1.0...cli-v13.1.1) (2026-09-01)


### Documentation

* **readme:** clarify the agent control boundary ([902845a](https://github.com/first-fluke/oh-my-agent/commit/902845ae37391d5ec664f10492c167d933782df5))

## [13.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v13.0.0...cli-v13.1.0) (2026-08-30)


### Features

* **skills:** add persistent WikiSkill evolution ([f437140](https://github.com/first-fluke/oh-my-agent/commit/f437140ef8491270edabb63692dd49743c20f46d))
* **skills:** add persistent WikiSkill evolution ([d5eb86f](https://github.com/first-fluke/oh-my-agent/commit/d5eb86f6c4376246a0b808f61ccf7c3ff336de75))


### Documentation

* **skills:** document WikiSkill evolution ([9f2c331](https://github.com/first-fluke/oh-my-agent/commit/9f2c331b388a387f11d4047c55a2b260df00a4c6))

## [13.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.8.0...cli-v13.0.0) (2026-08-30)


### ⚠ BREAKING CHANGES

* **market:** `oma market harvest|score|fuse|cluster|render| discover-competitors` and OMA_MARKET_MOCK fixture replay are removed; use `oma market run` (last30days flags, `--mock` for offline runs).

### Features

* **diagram:** add archify diagram engine with always-latest managed install ([5da4b9e](https://github.com/first-fluke/oh-my-agent/commit/5da4b9e3be800c98931a00a3adfb3def3733f1ff))
* **market:** run research on the always-latest last30days engine ([8bc9e91](https://github.com/first-fluke/oh-my-agent/commit/8bc9e91fe9d9d40b78c20c8435891fe5690f2741))
* **video:** author Remotion compositions per run on the latest Remotion ([88eb9b0](https://github.com/first-fluke/oh-my-agent/commit/88eb9b0d81773aa34992e383b8f49bc4c6825bd0))

## [12.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.7.3...cli-v12.8.0) (2026-08-28)


### Features

* **serena:** unify code-intelligence context ([2c8651d](https://github.com/first-fluke/oh-my-agent/commit/2c8651d29c1983167b1a9b39b22f736687055f0d))


### Bug Fixes

* **serena:** disable memory tools at MCP boundary ([b487343](https://github.com/first-fluke/oh-my-agent/commit/b4873437fae07d3e411e7dbb54cc41077d3e74a6))


### Refactoring

* **state:** decouple coordination state from Serena ([4a3d837](https://github.com/first-fluke/oh-my-agent/commit/4a3d837b1eda2e5b2bf241054675d6de0a7b45d2))

## [12.7.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.7.2...cli-v12.7.3) (2026-08-27)


### Bug Fixes

* **hooks:** stop writing Grok state rules files ([37bf25d](https://github.com/first-fluke/oh-my-agent/commit/37bf25d644e6bb44cfc4e982d0bc6f1985e52be4))

## [12.7.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.7.1...cli-v12.7.2) (2026-08-26)


### Bug Fixes

* **hooks:** clarify memory routing and enhance question trigger suppression ([b39dbb8](https://github.com/first-fluke/oh-my-agent/commit/b39dbb81c59e80f119136e60d0afde764ca26526))
* **ralph:** resolve continue trigger conflict and autonomous criteria lock ([b9d0f85](https://github.com/first-fluke/oh-my-agent/commit/b9d0f85e7aa0e2e63d352b2697256a9dfcc059c4))

## [12.7.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.7.0...cli-v12.7.1) (2026-08-23)


### Refactoring

* **skills:** standardize capability-based skill names ([b35d07c](https://github.com/first-fluke/oh-my-agent/commit/b35d07c403e191fa8b933807dda75ce2bf38ef85))

## [12.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.6.0...cli-v12.7.0) (2026-08-23)


### Features

* **hooks:** allow ls and oma in the claude and qwen permission lists ([df73371](https://github.com/first-fluke/oh-my-agent/commit/df733717826600fa09587f8dc88fb3ccd97f1c3d))


### Bug Fixes

* **mcp:** point the committed serena entries at the shared bridge ([058b677](https://github.com/first-fluke/oh-my-agent/commit/058b677b13d12895191efc34509dd2d8c557145e))
* **vendors:** include extension vendors in ALL_CLI_VENDORS ([39062a0](https://github.com/first-fluke/oh-my-agent/commit/39062a0585975a7ad75c82feebb743b113ad6387))

## [12.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.5.0...cli-v12.6.0) (2026-08-23)


### Features

* **scm:** enforce the co-author address with a commit-msg hook ([54aad3c](https://github.com/first-fluke/oh-my-agent/commit/54aad3ce7d36236f42c0020a5cc54965bf7ca632))

## [12.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.4.5...cli-v12.5.0) (2026-08-20)


### Features

* **oma-translator:** split translation rules into per-language profiles ([3e5553b](https://github.com/first-fluke/oh-my-agent/commit/3e5553b7ae724377174d8dfb90817effe70f8117))

## [12.4.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.4.4...cli-v12.4.5) (2026-08-19)


### Documentation

* **readme:** restore broken star history charts ([d37c3ee](https://github.com/first-fluke/oh-my-agent/commit/d37c3ee557e6685cb0acb1f3d9692a43e89ca909))
* **readme:** restore star history charts ([04b0ef4](https://github.com/first-fluke/oh-my-agent/commit/04b0ef417dcfffdc8ab4a0638152e9a811d79c77))

## [12.4.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.4.3...cli-v12.4.4) (2026-08-18)


### Documentation

* **workflows:** drop antigravity turbo annotations ([a2a3155](https://github.com/first-fluke/oh-my-agent/commit/a2a31556d99cf4d57a8719096d465957ecee0378))

## [12.4.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.4.2...cli-v12.4.3) (2026-08-17)


### Documentation

* **readme:** remove broken star history charts ([d77b521](https://github.com/first-fluke/oh-my-agent/commit/d77b5216d229dfb594e8a559b700b6cd78eb3f4e))

## [12.4.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.4.1...cli-v12.4.2) (2026-08-16)


### Bug Fixes

* **hooks:** parse refactor_guard values as documented ([499738e](https://github.com/first-fluke/oh-my-agent/commit/499738ed18765ac1a15fdbcf30b8918c80d7813b))

## [12.4.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.4.0...cli-v12.4.1) (2026-08-16)


### Bug Fixes

* **cursor:** preserve user-added servers in .cursor/mcp.json ([8d4fd20](https://github.com/first-fluke/oh-my-agent/commit/8d4fd205227ad9f63f49c6df89187aaf8d57c97a))
* **link:** describe every vendor sharing AGENTS.md ([4a33eea](https://github.com/first-fluke/oh-my-agent/commit/4a33eeaf1fca49e4b951036cb19770a6f954b4e9))

## [12.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.3.2...cli-v12.4.0) (2026-08-16)


### Features

* **hooks:** add opt-in refactor-guard with cross-vendor wiring ([f81c5ea](https://github.com/first-fluke/oh-my-agent/commit/f81c5ea634c0530f40b26388cfa4bc346fc13276))

## [12.3.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.3.1...cli-v12.3.2) (2026-08-16)


### Bug Fixes

* **vendors:** treat opencode as authed when any provider has a credential ([0ac6762](https://github.com/first-fluke/oh-my-agent/commit/0ac6762448c19131a23dda307c9eff78ee83946c))

## [12.3.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.3.0...cli-v12.3.1) (2026-08-16)


### Bug Fixes

* **doctor:** check the row's opencode provider in --profile ([1f3bd1b](https://github.com/first-fluke/oh-my-agent/commit/1f3bd1b25d538a2d513e04c9a2cd66029fd60910)), closes [#699](https://github.com/first-fluke/oh-my-agent/issues/699)

## [12.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.2.1...cli-v12.3.0) (2026-08-14)


### Features

* **harness:** add isolated harness evaluation ([f3f4393](https://github.com/first-fluke/oh-my-agent/commit/f3f43930917cbf2f103108af0a903133a88c81b8))

## [12.2.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.2.0...cli-v12.2.1) (2026-08-14)


### Bug Fixes

* **hud:** stop writing last-hud-output.txt cache ([de3c4d5](https://github.com/first-fluke/oh-my-agent/commit/de3c4d58bd31f9716c99dee9703a77b4f593c551))
* **hud:** stop writing last-hud-output.txt cache ([aafad64](https://github.com/first-fluke/oh-my-agent/commit/aafad6426bfd1a62268b62802ff6f1567b0cb9c4))

## [12.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.1.1...cli-v12.2.0) (2026-08-13)


### Features

* **codex:** route custom agents to terra and luna ([5db3310](https://github.com/first-fluke/oh-my-agent/commit/5db331017b40540e950709f2b3730a5c70ee274d))
* **codex:** route custom agents to terra and luna ([a78d4bd](https://github.com/first-fluke/oh-my-agent/commit/a78d4bd04662f95577d77358945444fd17fe0a2c))

## [12.1.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.1.0...cli-v12.1.1) (2026-08-13)


### Bug Fixes

* **state:** stop remembering scm.* decisions as durable facts ([8769143](https://github.com/first-fluke/oh-my-agent/commit/876914317b22b06b669fe8f64051e32c5be3d465))


### Documentation

* **skills:** point the loading policy at resources that exist ([74e0aac](https://github.com/first-fluke/oh-my-agent/commit/74e0aac464222ee63d5e21a621d94d7994abb670))
* **skills:** replace unreachable context budget with measured costs ([87e77ee](https://github.com/first-fluke/oh-my-agent/commit/87e77ee08e233eac7ffa8a294a018fc2d3b6ba34))

## [12.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.0.2...cli-v12.1.0) (2026-08-13)


### Features

* **cli:** emit agent-plugins package at the repo root ([f0fe354](https://github.com/first-fluke/oh-my-agent/commit/f0fe354250eb45446f0bbc885a867cebcd75aa68))


### Bug Fixes

* **skills:** reject stale rollout replay in skill eval ([0356e5d](https://github.com/first-fluke/oh-my-agent/commit/0356e5df21fb0502270e4f5706268037c682c41d))


### Documentation

* replace the token-savings claim with measured, reproducible numbers ([1661967](https://github.com/first-fluke/oh-my-agent/commit/166196759c01d2591141e67c5fb9c83dcd95a78f))
* **ssot:** scope SSOT protection to definitions, exempt run outputs ([1b946aa](https://github.com/first-fluke/oh-my-agent/commit/1b946aa7f79e60bab11c2ad9bd0761ee15d659d3))
* state token savings as overhead reduction, not total tokens ([62de0cf](https://github.com/first-fluke/oh-my-agent/commit/62de0cfb02a660d8e8a7162f33e988dacae84612))

## [12.0.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.0.1...cli-v12.0.2) (2026-08-13)


### Documentation

* **hwp:** bump kordoc pin example to 4.7.3 ([3d8b34a](https://github.com/first-fluke/oh-my-agent/commit/3d8b34aeebd2915500c4fb0455d50a245594a82a))

## [12.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v12.0.0...cli-v12.0.1) (2026-08-13)


### Bug Fixes

* **cli:** disable ken burns zoom on video scenes by default ([d5c142e](https://github.com/first-fluke/oh-my-agent/commit/d5c142e66208558984859c7cd2fb71928c49e511))


### Documentation

* clarify explainer video link label ([cbd1399](https://github.com/first-fluke/oh-my-agent/commit/cbd139921fde6dc8a416c524e184e571874933d9))
* embed explainer video in readmes ([efc510d](https://github.com/first-fluke/oh-my-agent/commit/efc510d212aeccf333488f96ae046454d74bbafe))
* use standard full-video link wording ([faef495](https://github.com/first-fluke/oh-my-agent/commit/faef4957a06165b0b9bce111729d692f33068d47))

## [12.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.11.1...cli-v12.0.0) (2026-08-12)


### ⚠ BREAKING CHANGES

* **cli:** .agents/skills/*/config/*.yaml, .agents/config/models.yaml, and cli-config.yaml active_vendor are no longer read by the CLI. Run `oma update` (migration 022) to move user-modified keys into .agents/oma-config.yaml; keys left in legacy files have no effect.

### Features

* **cli:** drop legacy skill config files from the read path ([3a15d43](https://github.com/first-fluke/oh-my-agent/commit/3a15d436f7a221698b980ce64b854aff491f822d))
* **cli:** unify skill configs into oma-config.yaml ([fd24190](https://github.com/first-fluke/oh-my-agent/commit/fd24190d60aea525ea9899e97d5bb4ff9acaea5a))


### Bug Fixes

* **cli:** move config-merge to the platform layer ([efddcd5](https://github.com/first-fluke/oh-my-agent/commit/efddcd5420cac40840532f6e968d7a20b614335c))


### Documentation

* add skill config unification design (024) ([e74f61d](https://github.com/first-fluke/oh-my-agent/commit/e74f61d64f27746a02b02e1248f50fa6b220568b))
* remove emit export subsection from quick start ([14876ce](https://github.com/first-fluke/oh-my-agent/commit/14876ce6c0c6f5a673ba91594f656b2bf1f0e77a))

## [11.11.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.11.0...cli-v11.11.1) (2026-08-12)


### Bug Fixes

* **hooks:** prevent hud statusline hang when stdin never closes ([0147f34](https://github.com/first-fluke/oh-my-agent/commit/0147f347fa644f5ab4c7c5ae059823b532f6c19c))

## [11.11.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.10.3...cli-v11.11.0) (2026-08-12)


### Features

* **cli:** add --dry-run preview to oma link ([c1016e7](https://github.com/first-fluke/oh-my-agent/commit/c1016e755d9c26e9cfa517d8852b74002f34c247))


### Bug Fixes

* **cli:** make generated-file writes atomic ([9f9fab3](https://github.com/first-fluke/oh-my-agent/commit/9f9fab3c3673185f69ca0f1027dd59fb034baa4a))
* **cli:** remove home-consent vendor symlinks on uninstall ([e48d15c](https://github.com/first-fluke/oh-my-agent/commit/e48d15cb11895ad09503b6646e0634f52c3544d7))
* **cli:** sync generated package readme with new title ([8811a04](https://github.com/first-fluke/oh-my-agent/commit/8811a046caef07d9c9ff3ad40d7d643020909659))


### Documentation

* add ownership manifest design (023) ([5b9097e](https://github.com/first-fluke/oh-my-agent/commit/5b9097e08df02d3eae2be836f3fb7bf7ff05fd03))
* reposition readme around mechanical verification ([1894e3a](https://github.com/first-fluke/oh-my-agent/commit/1894e3a7359506e17c42498056fb33278794efbe))
* sync translated readmes with verification-first structure ([6ca2f25](https://github.com/first-fluke/oh-my-agent/commit/6ca2f259bf75930bc389c609cd7e909d929a51d9))

## [11.10.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.10.2...cli-v11.10.3) (2026-08-10)


### Bug Fixes

* **cli:** prevent stale eval artifacts during update ([0172001](https://github.com/first-fluke/oh-my-agent/commit/0172001d43065ef08f5689514e2e6dad336a96d3))

## [11.10.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.10.1...cli-v11.10.2) (2026-08-09)


### Bug Fixes

* **hooks:** stop gating trigger keywords by config language ([9f60adc](https://github.com/first-fluke/oh-my-agent/commit/9f60adc09db7be5984b73cff44eecbbc672fe1ee))

## [11.10.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.10.0...cli-v11.10.1) (2026-08-09)


### Documentation

* update positioning to hardcore production orchestrator ([3e7be18](https://github.com/first-fluke/oh-my-agent/commit/3e7be1874f601ef467e95ad1a5aeed8f888e178f))

## [11.10.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.9.2...cli-v11.10.0) (2026-08-08)


### Features

* **emit:** add agent-plugin target for Agent Plugins 1.0.0 packages ([78c7da4](https://github.com/first-fluke/oh-my-agent/commit/78c7da4a7fd57365a07116757d251e8e6eedba01))


### Documentation

* **readme:** reframe apm section around the agent plugins format ([f923093](https://github.com/first-fluke/oh-my-agent/commit/f923093902f3e4908eb03bd039587e08da84d161))

## [11.9.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.9.1...cli-v11.9.2) (2026-08-07)


### Bug Fixes

* **cli:** exclude .agents/eval from install and update ([b9913bb](https://github.com/first-fluke/oh-my-agent/commit/b9913bb1aa5c7209e68869fb080729626ca2224a))

## [11.9.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.9.0...cli-v11.9.1) (2026-08-06)


### Documentation

* add Knows sidecar spec paper to references ([9a0db94](https://github.com/first-fluke/oh-my-agent/commit/9a0db949b455bd4437c72be4a35faa3b15163617))

## [11.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.8.0...cli-v11.9.0) (2026-08-06)


### Features

* **hooks:** add stop-gate and wall-clock budget goal contract ([b0d813f](https://github.com/first-fluke/oh-my-agent/commit/b0d813fdb6317f3a2d96cf466862bb962823a1b0))
* **retro:** add harness refine signals from the L1 event trail ([179e40a](https://github.com/first-fluke/oh-my-agent/commit/179e40ace6fd506248fb7573d4027c5f3f7bba21))


### Bug Fixes

* **agent:** fail loud when external spawn leaves no workspace artifact ([e9963c1](https://github.com/first-fluke/oh-my-agent/commit/e9963c181a1433e12dff8c575ca78c9e3b5c2125))
* **skills:** make live skill-eval dispatch runnable ([5f0780e](https://github.com/first-fluke/oh-my-agent/commit/5f0780ed7ee3675f042147b93b1ffa080d7c2b38))
* **skills:** warn when eval dispatch returns an API error envelope ([e5a361f](https://github.com/first-fluke/oh-my-agent/commit/e5a361f3f143c8946526cd83c22ec083b694a9ec))


### Documentation

* **cli:** document goal:set, spawn exit 3, and stop-gate integration ([b74514a](https://github.com/first-fluke/oh-my-agent/commit/b74514ac4756b8785f1599fcdd42d62779833576))
* **skills:** add run-functions-over-data context guardrail ([2ed20ad](https://github.com/first-fluke/oh-my-agent/commit/2ed20ad978825ff1664c36a2362fdef9ece7d656))

## [11.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.7.0...cli-v11.8.0) (2026-08-06)


### Features

* **cli:** add per-task test approach with red-green evidence checks ([047da3d](https://github.com/first-fluke/oh-my-agent/commit/047da3da543dcb8822ce7ddc47f3b351c3c721e4)), closes [#671](https://github.com/first-fluke/oh-my-agent/issues/671)

## [11.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.6.0...cli-v11.7.0) (2026-08-06)


### Features

* **cli:** pin qwen model request timeout ([878d2ad](https://github.com/first-fluke/oh-my-agent/commit/878d2ad2b15b948239f33f1b4d428647c6f63f2b))


### Bug Fixes

* **hooks:** remove ambiguous ralph korean keywords ([a107c73](https://github.com/first-fluke/oh-my-agent/commit/a107c735da06387c4bcba4ee74483e3a30540bdd)), closes [#672](https://github.com/first-fluke/oh-my-agent/issues/672)

## [11.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.5.0...cli-v11.6.0) (2026-08-02)


### Features

* **cli:** add .qwen/tmp/ to managed project gitignore patterns ([f23a2ea](https://github.com/first-fluke/oh-my-agent/commit/f23a2eaa2b198094d91bdae7bd4e0e465042ce8f))

## [11.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.4.0...cli-v11.5.0) (2026-08-01)


### Features

* **rules:** add absolute top-priority directive to OMA block ([7abdac7](https://github.com/first-fluke/oh-my-agent/commit/7abdac742dfed088af456b16eebfc9c5e454847b))

## [11.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.3.1...cli-v11.4.0) (2026-08-01)


### Features

* **orchestrate:** create a plan inline when none is usable ([faaab26](https://github.com/first-fluke/oh-my-agent/commit/faaab26d6c1a94d8f28c76dcb1811230f4352513)), closes [#665](https://github.com/first-fluke/oh-my-agent/issues/665)


### Documentation

* **oma-frontend:** default next/link prefetch to false ([5c984f1](https://github.com/first-fluke/oh-my-agent/commit/5c984f1dd0ba6c16ff45dbf10891d7bb33aaa51d))

## [11.3.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.3.0...cli-v11.3.1) (2026-08-01)


### Bug Fixes

* **serena:** prevent truncated search hits from low max_answer_chars ([04b2c4a](https://github.com/first-fluke/oh-my-agent/commit/04b2c4ade40543c4c9e33c7ecfa747ff926f13cf))

## [11.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.2.4...cli-v11.3.0) (2026-07-30)


### Documentation

* **cli:** list oma-explainer in the skills table ([c982a56](https://github.com/first-fluke/oh-my-agent/commit/c982a5600fffc005a8b81c8d345070ccc848a7fa))
* document the Node 26 requirement in Quick Start ([33f1d15](https://github.com/first-fluke/oh-my-agent/commit/33f1d15b86d6af69776a571cc7147b6ee1f402f5))

## [11.2.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.2.3...cli-v11.2.4) (2026-07-30)


### Bug Fixes

* **cli:** resolve install root in doctor instead of process.cwd() ([f165b45](https://github.com/first-fluke/oh-my-agent/commit/f165b454fdc4d7033ee42a4af7da8f7357252203))
* **cli:** resolve install root in link instead of process.cwd() ([ee52eb5](https://github.com/first-fluke/oh-my-agent/commit/ee52eb57a371aefc2ef3fcba878edc7172a4777e)), closes [#658](https://github.com/first-fluke/oh-my-agent/issues/658)

## [11.2.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.2.2...cli-v11.2.3) (2026-07-29)


### Bug Fixes

* **cli:** stop global install registering $HOME as a serena project ([ec60c35](https://github.com/first-fluke/oh-my-agent/commit/ec60c355592d446053d7e9c26edcab934283c08d)), closes [#657](https://github.com/first-fluke/oh-my-agent/issues/657)

## [11.2.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.2.1...cli-v11.2.2) (2026-07-29)


### Bug Fixes

* **cli:** gate vendor-scoped migrations on the selected vendors ([969b45c](https://github.com/first-fluke/oh-my-agent/commit/969b45c44d5b8be8807857cf43af0ea0dccd5d85)), closes [#655](https://github.com/first-fluke/oh-my-agent/issues/655)

## [11.2.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.2.0...cli-v11.2.1) (2026-07-29)


### Bug Fixes

* **cli:** resolve doctor --profile CLI from the models registry ([d840606](https://github.com/first-fluke/oh-my-agent/commit/d840606cbcc0b34e9958c108fd94a677755454ba)), closes [#656](https://github.com/first-fluke/oh-my-agent/issues/656)
* **cli:** resolve model:probe CLI from the models registry ([4032916](https://github.com/first-fluke/oh-my-agent/commit/403291630f57ddeb9dc20df629430cc58b838c7a))

## [11.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.1.1...cli-v11.2.0) (2026-07-28)


### Features

* **video:** render BGM beds with Strudel ([9248bf2](https://github.com/first-fluke/oh-my-agent/commit/9248bf21040d48741d1403d8241eb17f5f29b0f0))

## [11.1.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.1.0...cli-v11.1.1) (2026-07-27)


### Bug Fixes

* **cli:** harden Serena first-time installation ([e0a3683](https://github.com/first-fluke/oh-my-agent/commit/e0a3683595b6ac58e817400a47496432ba3cc25f))


### Refactoring

* **emit:** stop committing generated/ and gate only consumed artifacts ([af549a0](https://github.com/first-fluke/oh-my-agent/commit/af549a0e031d2242c09cff37e89f536baaeb9650))

## [11.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.0.3...cli-v11.1.0) (2026-07-27)


### Features

* **cli:** warn when a SKILL.md body exceeds 500 lines ([d82e5fe](https://github.com/first-fluke/oh-my-agent/commit/d82e5feadba734f4180998fb34f62fd160d0b992))


### Bug Fixes

* **emit:** regenerate agent-skills after the skill cleanup ([11a16d5](https://github.com/first-fluke/oh-my-agent/commit/11a16d5024387b10839bb16a7a7cc70358f2183e))


### Refactoring

* **skills:** drop output-shape examples and self-verification scaffolding ([0fc7cc0](https://github.com/first-fluke/oh-my-agent/commit/0fc7cc01f750f9e2fc748daffdec9464d95ccf7d))

## [11.0.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.0.2...cli-v11.0.3) (2026-07-25)


### Bug Fixes

* **hooks:** stop baking an install-time oma path into oma-hook.sh ([10754d4](https://github.com/first-fluke/oh-my-agent/commit/10754d4838e96f7fdee30c8036aaca0c4f33b146))

## [11.0.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.0.1...cli-v11.0.2) (2026-07-25)


### Bug Fixes

* **hooks:** record the oma path $HOME-relative in oma-hook.sh ([2119ece](https://github.com/first-fluke/oh-my-agent/commit/2119ecea9f807855c58d350b349f3f3d09a79807))

## [11.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v11.0.0...cli-v11.0.1) (2026-07-25)


### Bug Fixes

* **mcp:** write bridge entries with bare oma, not machine paths ([39a5585](https://github.com/first-fluke/oh-my-agent/commit/39a55859db04eeb0a3edbc5c01027b54005a838a))

## [11.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.25.1...cli-v11.0.0) (2026-07-25)


### ⚠ BREAKING CHANGES

* **mcp:** `serena.mode` now defaults to `bridge` (shared per-project daemon); set `serena.mode: stdio` to restore one serena per session. `serena.bridge_host` / `serena.bridge_url` are removed. chrome-devtools is no longer wired by default — set `mcp.devtools_browsers: [chrome]` to keep it. context7 entries are rewritten from npx to https://mcp.context7.com/mcp.

### Features

* **mcp:** share one serena per project and trim per-session cost ([b9e5a99](https://github.com/first-fluke/oh-my-agent/commit/b9e5a99a6e888b4c7dd18d625f54cd70c65ccbad))


### Bug Fixes

* **mcp:** move serena daemon module out of the bridge command slice ([a5eb18b](https://github.com/first-fluke/oh-my-agent/commit/a5eb18b420477f392c8dc0fdaa681657003ceaf7))
* **serena:** survive the languages -&gt; language_servers key rename ([eb36926](https://github.com/first-fluke/oh-my-agent/commit/eb36926d88b3111f0ec877d0320efd9a1ab132ee))

## [10.25.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.25.0...cli-v10.25.1) (2026-07-23)


### Refactoring

* **scm:** unify commit-config.yaml and cm-config.yaml into oma-config.yaml ([265ee2a](https://github.com/first-fluke/oh-my-agent/commit/265ee2aa706f4b375a33337cd1840ee4dbfb5ca0))

## [10.25.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.24.0...cli-v10.25.0) (2026-07-23)


### Features

* **explain:** add oma explain validate CLI command and enhance explainer contracts ([78c3863](https://github.com/first-fluke/oh-my-agent/commit/78c386303966d086fbb808b6705f3ad801ffc3fb))

## [10.24.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.23.2...cli-v10.24.0) (2026-07-22)


### Features

* **antigravity:** update Gemini model references to 3.6 Flash and refine HUD ([20b3e0c](https://github.com/first-fluke/oh-my-agent/commit/20b3e0ce3489128eca71751a49d12dff8d6342fb))

## [10.23.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.23.1...cli-v10.23.2) (2026-07-20)


### Bug Fixes

* **dispatch:** repair antigravity headless subagent spawns ([1ff3082](https://github.com/first-fluke/oh-my-agent/commit/1ff3082ff71d332af8ec1e0400160b893b76c82a))

## [10.23.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.23.0...cli-v10.23.1) (2026-07-19)


### Documentation

* **sns:** remove author name from titles ([7984c25](https://github.com/first-fluke/oh-my-agent/commit/7984c251a019fbaf76bcba90e1ea7d6bc96fd702))

## [10.23.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.22.0...cli-v10.23.0) (2026-07-19)


### Features

* **cli:** emit cli-scoped vendor docs and cover them in the drift gate ([6ec377d](https://github.com/first-fluke/oh-my-agent/commit/6ec377dfcdafb5afbbeea1fb7f4cc1580d81772a))
* **cli:** register explain workflow across generated docs ([f25e770](https://github.com/first-fluke/oh-my-agent/commit/f25e77037d9b879ef4a82043828d5c170d9ff425))
* **skills:** add oma-explainer skill and slash-only explain workflow ([4ded4ae](https://github.com/first-fluke/oh-my-agent/commit/4ded4ae8844d659f289b8b519132d3a97906af23))
* **skills:** shuffle quiz options per page load and restrain em-dashes ([72d3a37](https://github.com/first-fluke/oh-my-agent/commit/72d3a37c0784736b384e74f7e7c1c04a85d63c04))


### Bug Fixes

* **agents:** resolve agent definition drift and stale gemini variant ([f61d361](https://github.com/first-fluke/oh-my-agent/commit/f61d361239a738b040fd3cf5bc6d5429a81f8197))
* **cli:** route agy writes to the workspace and forward per-agent model ([9e51d16](https://github.com/first-fluke/oh-my-agent/commit/9e51d16d5b39a5c7e24d9ee32f1304fab184aff7))


### Documentation

* add code-explainer guide and sync workflow references ([0fbafcd](https://github.com/first-fluke/oh-my-agent/commit/0fbafcdf124241ec5fc9259d32ea60bd8db39e6b))

## [10.22.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.21.3...cli-v10.22.0) (2026-07-18)


### Features

* **cli:** add docs/plans to managed gitignore patterns ([876d881](https://github.com/first-fluke/oh-my-agent/commit/876d881b0b241b37b5470b56fd1b2a43ba2a2645))


### Bug Fixes

* **hooks:** exclude convert and narrow work trigger keywords ([333beba](https://github.com/first-fluke/oh-my-agent/commit/333bebac7edc23ccfed010ccd1d4029876fb42f7))


### Documentation

* **plans:** track design docs referenced by committed skills ([89e84d7](https://github.com/first-fluke/oh-my-agent/commit/89e84d70b043ed4317e3ecda50b60b959484dc40))
* **workflows:** align workflow specs with audit findings ([d75672e](https://github.com/first-fluke/oh-my-agent/commit/d75672eb531b7487f761da25406944857a0564e9))

## [10.21.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.21.2...cli-v10.21.3) (2026-07-18)


### Bug Fixes

* **ci:** restore stargazers daily API access ([6b3a44b](https://github.com/first-fluke/oh-my-agent/commit/6b3a44b4786b48ffedb32df5b3459af1c88802ba))
* **ci:** restore stargazers daily API access ([cf1b336](https://github.com/first-fluke/oh-my-agent/commit/cf1b336ea1e9e847aa5bb2ba6c70677e513dc42d))

## [10.21.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.21.1...cli-v10.21.2) (2026-07-18)


### Bug Fixes

* **hwp:** include plugin type declaration ([f4100a7](https://github.com/first-fluke/oh-my-agent/commit/f4100a7b96cd949f1b38061f964412f2bac02ce8))
* **hwp:** isolate parser from optional dependencies ([1554262](https://github.com/first-fluke/oh-my-agent/commit/1554262a7fe2511853c1dcd89e95c4eee960cb5d))
* **runtime:** correct audited execution paths ([60f2cce](https://github.com/first-fluke/oh-my-agent/commit/60f2cce9a8e5732628ebcf17262045246cb07136))
* **skills:** resolve confirmed audit findings ([1dc2336](https://github.com/first-fluke/oh-my-agent/commit/1dc2336bf29eeaee627352e42b84e4cc897417e0))


### Documentation

* **skills:** align audited contracts and workflows ([a3fc2c5](https://github.com/first-fluke/oh-my-agent/commit/a3fc2c5ea92c7884c454fd4d75aa82f770cc0bfd))

## [10.21.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.21.0...cli-v10.21.1) (2026-07-17)


### Bug Fixes

* **brainstorm:** drop phantom vote check, sync skill with workflow ([e8d0be8](https://github.com/first-fluke/oh-my-agent/commit/e8d0be895a078ce2e3d4838c0fe15d1804024b66))
* **pm:** align task schema and planning references ([8ebf956](https://github.com/first-fluke/oh-my-agent/commit/8ebf956297d2727691a0480d97fc0218e107229b))
* **skills:** correct deepsec cost formula and unresolvable dispatch ids ([48ac9f2](https://github.com/first-fluke/oh-my-agent/commit/48ac9f2c7702a80589359c21312bc0b3802cd024))


### Documentation

* require typecheck before commit in source-repo rules ([2446bdf](https://github.com/first-fluke/oh-my-agent/commit/2446bdf3b847d6c974037e2070e52c42603817be))
* **skill-creator:** adopt skills lint as primary validation path ([17725b0](https://github.com/first-fluke/oh-my-agent/commit/17725b0ee251012caeb6910358e0f91eaa65e744))

## [10.21.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.20.2...cli-v10.21.0) (2026-07-17)


### Features

* **agents:** register refactor as canonical agent id ([22b8ff1](https://github.com/first-fluke/oh-my-agent/commit/22b8ff173483d1c55c5971a247093d286bb63743))


### Bug Fixes

* **agents:** cover swift native and variant stacks in mobile-engineer ([7e8f503](https://github.com/first-fluke/oh-my-agent/commit/7e8f50329deeeb3d9942f6e6719dffd05321dd2c))
* **mobile:** fix broken snippets, secure tokens, refresh 2026 stacks ([dcd80aa](https://github.com/first-fluke/oh-my-agent/commit/dcd80aac432b671fdaefa11e6dfd6d15a7489c0d))
* **rules:** make mobile rule variant-aware with secrets guidance ([97d35d6](https://github.com/first-fluke/oh-my-agent/commit/97d35d6b37d7ff6ff37d889a8896656218299da3))
* **workflows:** dispatch ultrawork refine actions to refactor-engineer ([979a0e4](https://github.com/first-fluke/oh-my-agent/commit/979a0e4843af2a68ed610a8637706c79de9007ac))


### Documentation

* **architecture:** tighten skill guidance, add migration patterns ([ce51c8d](https://github.com/first-fluke/oh-my-agent/commit/ce51c8db1ce36e4d2f753d19cca1b53c9b597f94))
* **refactor:** clarify outputs, extend tool registry and triggers ([2b51963](https://github.com/first-fluke/oh-my-agent/commit/2b51963abd5f8db60278e39bdd1354bff0af66b0))

## [10.20.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.20.1...cli-v10.20.2) (2026-07-17)


### Documentation

* **pdf:** sync skill docs with opendataloader-pdf 2.5.0 cli ([9bee0c5](https://github.com/first-fluke/oh-my-agent/commit/9bee0c54675d4d7b01a58b953bd5eb3d5efa263b))
* **pm:** unify priority tier semantics and fix plan schema drift ([a2bb35e](https://github.com/first-fluke/oh-my-agent/commit/a2bb35e0f5e6adb4da69fffb94e870040536ebce))

## [10.20.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.20.0...cli-v10.20.1) (2026-07-17)


### Bug Fixes

* **hwp:** report non-th tables as kept instead of flattened ([2cdd342](https://github.com/first-fluke/oh-my-agent/commit/2cdd342fc880a086c75dfb95745d74cd1c0a83f2))
* **image:** block non-TTY cost confirmation with actionable guidance ([404bc6b](https://github.com/first-fluke/oh-my-agent/commit/404bc6b8fde564c3fa53298f2d5a28ecc9007436))
* **market:** complete harvest cache key and implement min-trust filter ([ce5a5fb](https://github.com/first-fluke/oh-my-agent/commit/ce5a5fb05789d274b07c41dd7360bedf1d37a8a2))


### Documentation

* **coordination:** align dispatch and progress-file conventions ([fc14c90](https://github.com/first-fluke/oh-my-agent/commit/fc14c902b6c3889099b065b53b2e903e8075d957))
* **deepsec:** document pr gate tradeoffs and enrich stage ([f3edcfc](https://github.com/first-fluke/oh-my-agent/commit/f3edcfc597097b389139cfc9774c0e1c40f57533))
* **design:** merge examples into resources and unify breakpoints ([a78b00c](https://github.com/first-fluke/oh-my-agent/commit/a78b00c1a6f2f8073fae38e02d57feb3d0b8976d))
* **hwp:** cover kordoc 4.x chunks format, quality flags, and scope ([d36f287](https://github.com/first-fluke/oh-my-agent/commit/d36f28792f41efdd7e2a6b4bcde3e6d072aeee75))
* **image:** sync skill docs with CLI behavior ([2026b3a](https://github.com/first-fluke/oh-my-agent/commit/2026b3a5185a22a08140cf0451b333850a77414f))
* **market:** fix phantom commands and sync skill docs with CLI ([32c3c86](https://github.com/first-fluke/oh-my-agent/commit/32c3c868b0bfb8640172a96c2f24bfd82eb9741b))
* **observability:** fix integration back-references and remove schedule promises ([6346e8a](https://github.com/first-fluke/oh-my-agent/commit/6346e8a0e19ee5aa430ecf3d50fd02d660bd69f4))
* **observability:** note exception span-event deprecation (semconv 1.40) ([4413b1c](https://github.com/first-fluke/oh-my-agent/commit/4413b1c1a65027c22e2c651b28cd3a923c70b663))
* **observability:** refresh semconv citations from 1.27.0 to 1.43.0 ([01a5910](https://github.com/first-fluke/oh-my-agent/commit/01a591002dc3d93e5ded08c5c6e2e53cd5c3743c))
* **orchestrator:** align skill spec with workflow and dispatch reality ([0cf1387](https://github.com/first-fluke/oh-my-agent/commit/0cf1387f2aa2ee84025ac223712cf88d49a546c1))
* **recap:** fix window semantics, 30d cap, and stale gemini example ([4fc6da1](https://github.com/first-fluke/oh-my-agent/commit/4fc6da1abe9ed22c8a9142edacd80d3437fc3698))
* **skills:** resolve oma-debug internal contradictions ([e038051](https://github.com/first-fluke/oh-my-agent/commit/e03805124918ad077ba75e60e1b66e05d05daaa7))

## [10.20.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.19.2...cli-v10.20.0) (2026-07-17)


### Features

* **scholar:** add Semantic Scholar as tier-3 fallback source ([8d2087d](https://github.com/first-fluke/oh-my-agent/commit/8d2087d4b192985efc233c59c237b1a88e7b1673))
* **search:** expand trust registry and add subdomain heuristics ([0ce260c](https://github.com/first-fluke/oh-my-agent/commit/0ce260c020301e6257f7a13472a5ef401787d45d))
* **video:** mcp-first voicebox speak/transcribe with rest fallback ([8262434](https://github.com/first-fluke/oh-my-agent/commit/8262434babd4044b186628ef2ac3fae508b15023))


### Bug Fixes

* **docs:** write --report-file report even when --json is set ([21220b6](https://github.com/first-fluke/oh-my-agent/commit/21220b6814913d6ce4d12f6e39c49b49f91264ac))
* **scholar:** accept cross-record refs in sidecar lint ([8671055](https://github.com/first-fluke/oh-my-agent/commit/86710551002ffa23a70899dfa8f14812dffa9646))
* **scm:** align commit types and guardrails with commitlint ([b0a8ac5](https://github.com/first-fluke/oh-my-agent/commit/b0a8ac5098be503fb7f281f8878f7e66c88f9f93))
* **slide:** compare per-line rects in overlap check for wrapped inlines ([49ec2b3](https://github.com/first-fluke/oh-my-agent/commit/49ec2b32a5e170f3e610ba97dee9161428caf30a))
* **slide:** harden render pipeline and repair validator false positives ([7dda1f6](https://github.com/first-fluke/oh-my-agent/commit/7dda1f6f73175bd125782577dd2ea45f48e14cb8))
* **video:** render &lt;mode&gt;-&lt;slug&gt;.mp4 and defer music mixing ([83a91d4](https://github.com/first-fluke/oh-my-agent/commit/83a91d42d811e720b127ec96fed67c3766924cd3))


### Documentation

* **db:** add migration playbook, query tuning guide, and graph path ([ff613c8](https://github.com/first-fluke/oh-my-agent/commit/ff613c8657ab743e4ab024332bb664341a9490f7))
* **dev-workflow:** fix broken mise examples in skill docs ([a565bfd](https://github.com/first-fluke/oh-my-agent/commit/a565bfdbe16272170f65adc6f925419f398b1991))
* **oma-search:** delegate trust and code search to oma cli ([29ed265](https://github.com/first-fluke/oh-my-agent/commit/29ed265661b9c6471819a7b1cf0ddc2741493197))
* require local CLI execution when testing in source repo ([4e33d69](https://github.com/first-fluke/oh-my-agent/commit/4e33d69c4d701b07a8ba3a2c6ff87d1b6215e984))
* **scholar:** align review mode with upstream review@1 and fix drift ([0e3e46e](https://github.com/first-fluke/oh-my-agent/commit/0e3e46e7dfe6af75fb319235069ee4909e1b2e99))
* **scholar:** document Semantic Scholar fallback tier ([4b4660e](https://github.com/first-fluke/oh-my-agent/commit/4b4660ebe96deb06ebbfd749be9665fe96e7c421))
* **skills:** document i18n/lint modes and fix drift in oma-docs ([bc16823](https://github.com/first-fluke/oh-my-agent/commit/bc1682396ee9f890df2e846159d17aa656f0f707))
* **skills:** modernize auth, stack, and scan guidance ([7d809b9](https://github.com/first-fluke/oh-my-agent/commit/7d809b930ff06b3e2d052c9bb3070405d2061e55))
* **slide:** sync skill docs with actual CLI behavior ([4726f32](https://github.com/first-fluke/oh-my-agent/commit/4726f329cf1847c8b003848f3180d2e2b8b862a1))
* **tf-infra:** refresh skill for terraform 1.11, opa 1.0, and trivy ([b67d4dc](https://github.com/first-fluke/oh-my-agent/commit/b67d4dcc6dfe7e929598b5e1a05ef33a161c7458))
* **video:** align skill docs with implementation, add script schema ([0ebb332](https://github.com/first-fluke/oh-my-agent/commit/0ebb332cb5a61bb9f4891f64cc1df6b5aaa2284d))
* **voice:** align skill docs with voicebox wav output and REST-only model status ([91b5c9d](https://github.com/first-fluke/oh-my-agent/commit/91b5c9d2a5cd62ac720764a9a791f756f33f10de))

## [10.19.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.19.1...cli-v10.19.2) (2026-07-17)


### Bug Fixes

* **academic-writer:** resolve rule contradictions and en-US spelling ([76d5375](https://github.com/first-fluke/oh-my-agent/commit/76d5375a0df991dd606e0d472d7bca7b2e598c8c))


### Documentation

* **skills:** fix oma-translator content errors and heading hierarchy ([4ef7f6a](https://github.com/first-fluke/oh-my-agent/commit/4ef7f6a02fa9355bdc009d0c362023da72ee8d98))

## [10.19.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.19.0...cli-v10.19.1) (2026-07-17)


### Bug Fixes

* **hooks:** skip bash test-filter wrapper on win32 and guard re-entry ([74a890a](https://github.com/first-fluke/oh-my-agent/commit/74a890ac4ee7fa4ea23e743a5dd6f214b8a5dbba)), closes [#618](https://github.com/first-fluke/oh-my-agent/issues/618)

## [10.19.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.18.0...cli-v10.19.0) (2026-07-16)


### Features

* **brainstorm:** add prose approach briefs and gated triz-lite seeding ([9af9865](https://github.com/first-fluke/oh-my-agent/commit/9af9865734054f07f71df5292ad33f35e410794d))

## [10.18.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.17.3...cli-v10.18.0) (2026-07-15)


### Features

* **install:** restore opt-in global git config for rerere and defaultBranch ([7da2c7d](https://github.com/first-fluke/oh-my-agent/commit/7da2c7d28a60871885a357289f305b20f7306528))

## [10.17.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.17.2...cli-v10.17.3) (2026-07-14)


### Bug Fixes

* **state:** use writable handle for atomicWriteJson fsync on Windows ([13fa956](https://github.com/first-fluke/oh-my-agent/commit/13fa956ecd37a0dd278983033471fba0e1765ef0))


### Documentation

* **brainstorm:** delegate high-stakes blind review to fresh-context subagents ([12b0374](https://github.com/first-fluke/oh-my-agent/commit/12b037488ee347a7ec70a75cdae6bdaff36c2be4))

## [10.17.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.17.1...cli-v10.17.2) (2026-07-13)


### Refactoring

* **emit:** make root .claude-plugin the single marketplace SSOT ([b79f738](https://github.com/first-fluke/oh-my-agent/commit/b79f7389ab0269f36d76415e2bf92aeed4125778))

## [10.17.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.17.0...cli-v10.17.1) (2026-07-12)


### Documentation

* refresh README for emit portability and measured trigger accuracy ([50f2a8d](https://github.com/first-fluke/oh-my-agent/commit/50f2a8defd7734b1536f7b83b7e2bbeb76f54e23))
* sync 12 translated READMEs with refreshed English README ([6039860](https://github.com/first-fluke/oh-my-agent/commit/603986014173faf07decb06c0051c03c173d08e0))

## [10.17.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.16.0...cli-v10.17.0) (2026-07-12)


### Features

* **hooks:** rank keyword matches by specificity, fix self-suppression ([99f5d85](https://github.com/first-fluke/oh-my-agent/commit/99f5d85a22c0e7d546ae054705d9f84b3c30cc11))


### Bug Fixes

* **emit:** exclude junk from skill resources copy ([08f5029](https://github.com/first-fluke/oh-my-agent/commit/08f5029df42a64de98664ae94af3809d50b97a37))
* **emit:** source marketplace agents from tracked .agents SSOT ([4fc8487](https://github.com/first-fluke/oh-my-agent/commit/4fc8487ae768bca1970bdd8f01769b22b4107d9b))

## [10.16.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.15.0...cli-v10.16.0) (2026-07-12)


### Features

* **emit:** add oma emit for spec skills, plugin manifest, AGENTS.md ([21664a3](https://github.com/first-fluke/oh-my-agent/commit/21664a3fd7693178beb91f62637bda7f0af26a61))
* **verify:** add deterministic trigger-accuracy harness ([7bb50f1](https://github.com/first-fluke/oh-my-agent/commit/7bb50f1e9a96c4fd84a1ddb448db2475e83b9973))
* **workflows:** run ultrawork reviews as isolated cross-context passes ([c82200d](https://github.com/first-fluke/oh-my-agent/commit/c82200dd14ebe01f76e6051fade24f7770ea1503))


### Bug Fixes

* **cli:** resolve project root for results and metrics paths ([5d041e0](https://github.com/first-fluke/oh-my-agent/commit/5d041e0622bd288f2f479418e60d397f48b376fb))
* **hooks:** stop suppressing genuine ko review requests ([f9e2163](https://github.com/first-fluke/oh-my-agent/commit/f9e21638f6b3ba412e92021ffc23eb87834f0811))

## [10.15.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.14.0...cli-v10.15.0) (2026-07-12)


### Features

* **memory:** accept agentmemory health by capability ([fff3b4d](https://github.com/first-fluke/oh-my-agent/commit/fff3b4d591d78b3b2c12879e2f002e766591f46d))
* **memory:** move coordination store to .agents/state/memories ([c8a2031](https://github.com/first-fluke/oh-my-agent/commit/c8a2031d778e1e63c6d919ea93087dcaaf5215be))
* **skills:** add skills lint smell detector ([84112ae](https://github.com/first-fluke/oh-my-agent/commit/84112ae7a4ab11afe6da03a8097850aa73dfa385))
* **skills:** warn on bundle sprawl in skills audit ([6f70fcb](https://github.com/first-fluke/oh-my-agent/commit/6f70fcb36a465d31119edfd07c65ce1475bf3293))


### Bug Fixes

* **slide:** allow font cdns in export and fix speaker-notes contract ([5b8e748](https://github.com/first-fluke/oh-my-agent/commit/5b8e748aa3a3c4701d5247ec8f171819b9dff7f6))
* **video:** fetch pretendard font in doctor and sync capture order ([2ca8a26](https://github.com/first-fluke/oh-my-agent/commit/2ca8a262b7f9964e9a2538fcb6af84fef22496c7))


### Documentation

* cite skillsbench and bump skillopt reference to v2 ([e395205](https://github.com/first-fluke/oh-my-agent/commit/e3952059a587e323f441d0f581e303d5940c6c0a))
* document skills lint and cite anatomy-to-smells ([e4a6f74](https://github.com/first-fluke/oh-my-agent/commit/e4a6f74b75a7cea7a3a7080e0732acbb2b3147fe))
* **readme:** sync korean readme presets and fix stilted phrasing ([58dc2e5](https://github.com/first-fluke/oh-my-agent/commit/58dc2e5ee615fb51f10907d320f2dd901139c710))
* **readme:** sync remaining 11 locale readmes with english source ([bba0450](https://github.com/first-fluke/oh-my-agent/commit/bba045085e8ff59e4e254c7bbda1d6dcac4a0cb6))
* resolve all 84 broken refs flagged by oma docs verify ([2bf619a](https://github.com/first-fluke/oh-my-agent/commit/2bf619a126181304f53d4577a77be67109f6cb13))
* **skill-creator:** add skilllens utility content rubric ([a2505bf](https://github.com/first-fluke/oh-my-agent/commit/a2505bf72b50c7f003cb9c3d033c4ddeed3ee335))
* **slide:** fix resolution, density, and pptx metric doc drift ([013431d](https://github.com/first-fluke/oh-my-agent/commit/013431d5a5304331d7eb9e5702f5428505d52fd3))
* **video:** document --script flag and correct skill doc drift ([724467c](https://github.com/first-fluke/oh-my-agent/commit/724467c3217c638f457c80e3d68a5ebc3aa95ab1))

## [10.14.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.13.1...cli-v10.14.0) (2026-07-11)


### Features

* **hooks:** adopt claude SessionStart with reloadSkills and compact rehydration ([a35bd6c](https://github.com/first-fluke/oh-my-agent/commit/a35bd6c2c68a32e604a16ccbaa5186c895975a37))


### Bug Fixes

* **hooks:** extend the relayed-message guard to skill-injector ([f798e86](https://github.com/first-fluke/oh-my-agent/commit/f798e8677b05dd2c966c00d2ca6e0e0859b57b53))

## [10.13.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.13.0...cli-v10.13.1) (2026-07-11)


### Bug Fixes

* **codex:** use the bypass flag — BYPASS_HOOK_TRUST env is not honored ([82d4293](https://github.com/first-fluke/oh-my-agent/commit/82d4293a49d5fd0f4779c57f48dd6cffc4955bbc))
* **hooks:** drop inert antigravity test-filter registration ([d9ec29e](https://github.com/first-fluke/oh-my-agent/commit/d9ec29e9d42e1f0dfff0f661775d53ceca67a921))
* **hooks:** normalize ContentPart[] prompts in the central dispatch path ([7b0f905](https://github.com/first-fluke/oh-my-agent/commit/7b0f90573514b2007bce53f52713b047ced37941))
* **hooks:** unwrap opencode run's quoted prompt before keyword detection ([706998d](https://github.com/first-fluke/oh-my-agent/commit/706998db1ea3eaf2a8b0efd06485f547c5baa55f))

## [10.13.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.12.1...cli-v10.13.0) (2026-07-10)


### Features

* **hooks:** implement pi persistent-mode via agent_settled re-entry ([0550bdb](https://github.com/first-fluke/oh-my-agent/commit/0550bdb5ae7e18159617296443dbaac62cd557f2))
* **hooks:** wire cursor/commandcode lifecycle events and kiro merge skip ([233b817](https://github.com/first-fluke/oh-my-agent/commit/233b81748268d4375b41f26fc5936f1e74c18cde))


### Bug Fixes

* **codex:** bypass hook trust on oma-driven runs and drop dead flags ([211684c](https://github.com/first-fluke/oh-my-agent/commit/211684c153d5d4a6bf355cd0dfc7602ceae82229))
* **hooks:** correct grok/qwen shell matchers and force-enable qwen hooks ([6f3c421](https://github.com/first-fluke/oh-my-agent/commit/6f3c4213373f1da1dfe76f8d4e4c42f7715ab10d))
* **hooks:** normalize ContentPart[] prompts and skip relayed agent messages ([8abc2c5](https://github.com/first-fluke/oh-my-agent/commit/8abc2c5f8ffc28694d2b06985c52bc8d609d8eb2))
* **hooks:** rewrite opencode bridge for plugin API mutation contract ([8428360](https://github.com/first-fluke/oh-my-agent/commit/84283605bb8e9c8f7995c592cc5f7d3b8a41ad90))

## [10.12.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.12.0...cli-v10.12.1) (2026-07-07)


### Bug Fixes

* **cli:** back-fill new SSOT MCP servers into existing .mcp.json ([5bc0b78](https://github.com/first-fluke/oh-my-agent/commit/5bc0b786ccbcf234f685d344444da487d19eb363))

## [10.12.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.11.0...cli-v10.12.0) (2026-07-07)


### Features

* **schedule:** validate --model vendor on schedule:add ([8a15d14](https://github.com/first-fluke/oh-my-agent/commit/8a15d147f5d0e84c9da82752eb49aa1943833531))


### Bug Fixes

* **market:** correct --diversity-threshold help and drop dead stub helper ([2326d05](https://github.com/first-fluke/oh-my-agent/commit/2326d050815bb07c44657d0351f7771024123781))
* **schedule:** support day-of-week ranges and lists in schtasks adapter ([2ad7794](https://github.com/first-fluke/oh-my-agent/commit/2ad7794eec14e5d70aa8948f8b8e41adbccc6487))


### Documentation

* **market:** align skill and rules with actual CLI behavior ([622864e](https://github.com/first-fluke/oh-my-agent/commit/622864ecb17b52c08b760332a07a25d2b2f29694))
* **schedule:** fix rounding example and document windows cron shapes ([a1f00bd](https://github.com/first-fluke/oh-my-agent/commit/a1f00bd08af8057851006bed0467f077f4916ae4))

## [10.11.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.10.0...cli-v10.11.0) (2026-07-07)


### Features

* **skills:** add naming roles and api evolution patterns ([1b14c18](https://github.com/first-fluke/oh-my-agent/commit/1b14c187aef696af125f81433526286c66338962))

## [10.10.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.9.0...cli-v10.10.0) (2026-07-04)


### Features

* **cli:** enable serena auto_update by default ([739590d](https://github.com/first-fluke/oh-my-agent/commit/739590da819bb8172f1d961ce3b76541cb854326))


### Documentation

* **agents:** add serena mcp timeout fallback guidance for opencode ([b9752c8](https://github.com/first-fluke/oh-my-agent/commit/b9752c88459260f3947f69e79492b5ee667dea6d))

## [10.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.8.0...cli-v10.9.0) (2026-07-04)


### Features

* **skills:** expand oma-design audit rules and workflow protocols ([1a2882f](https://github.com/first-fluke/oh-my-agent/commit/1a2882f76716524cbdc16297d2a762bfe2fb6566))

## [10.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.7.2...cli-v10.8.0) (2026-07-02)


### Features

* **frontend:** support angular in oma-frontend skill and /stack-set ([b87ca76](https://github.com/first-fluke/oh-my-agent/commit/b87ca76152379fe26882a6483b1194a61e513f3e)), closes [#587](https://github.com/first-fluke/oh-my-agent/issues/587)

## [10.7.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.7.1...cli-v10.7.2) (2026-06-28)


### Bug Fixes

* **cli:** normalize cwd to project root for .agents state writes ([83b4344](https://github.com/first-fluke/oh-my-agent/commit/83b434400d59e994cdbcecfbb361b176174dfbca))

## [10.7.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.7.0...cli-v10.7.1) (2026-06-27)


### Bug Fixes

* **install:** make model preset OpenCode-aware and skippable ([3601dbd](https://github.com/first-fluke/oh-my-agent/commit/3601dbd24d9f2328b86af04872e2397bada5def6)), closes [#580](https://github.com/first-fluke/oh-my-agent/issues/580)


### Refactoring

* **cli:** bundle external invocation builder args into one object ([59c31f5](https://github.com/first-fluke/oh-my-agent/commit/59c31f5d29a84d3506d3f2b4985d4fa4c2b3fb44))

## [10.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.6.1...cli-v10.7.0) (2026-06-27)


### Features

* **agent-composer:** pin opencode model/variant for routed agents ([bc7a3c5](https://github.com/first-fluke/oh-my-agent/commit/bc7a3c5fd5842906b5d60115a31f682a84c5b1c7))
* **sns:** add Bluesky announce target ([725c7be](https://github.com/first-fluke/oh-my-agent/commit/725c7be0dd69553212942d2f807bf43c6dc60eb3))


### Bug Fixes

* **agent:** persist spawn status and fix opencode subagent dispatch ([82b8cf9](https://github.com/first-fluke/oh-my-agent/commit/82b8cf94632a054471290cc50443948a72dad6de))


### Documentation

* **vendor-detection:** rank opencode native task above apply_patch ([991ab19](https://github.com/first-fluke/oh-my-agent/commit/991ab191fb37215ba9f8a0f51b23b0e3659ed316))

## [10.6.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.6.0...cli-v10.6.1) (2026-06-26)


### Bug Fixes

* **sns:** harden agent JSON parsing with jsonrepair and retry ([fda16b9](https://github.com/first-fluke/oh-my-agent/commit/fda16b99632d2661f0e1f3b84a9f465b82bd1ca3))

## [10.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.5.0...cli-v10.6.0) (2026-06-26)


### Features

* **install:** pre-accept Claude Code workspace trust on project link ([580b178](https://github.com/first-fluke/oh-my-agent/commit/580b1788619a3e02249b298d3a8fae43b42b5bec))


### Bug Fixes

* **opencode:** inherit user default model instead of hardcoded slug ([31bcc39](https://github.com/first-fluke/oh-my-agent/commit/31bcc39f25c9fff3f119c066cf59160d825a8bff))

## [10.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.4.2...cli-v10.5.0) (2026-06-26)


### Features

* **serena:** self-install binary on install, probe in doctor ([b712bac](https://github.com/first-fluke/oh-my-agent/commit/b712bac819886c2a2df5e5b46c26bba616364227)), closes [#578](https://github.com/first-fluke/oh-my-agent/issues/578)


### Bug Fixes

* **antigravity:** re-stamp serena MCP --context to antigravity ([169a9d2](https://github.com/first-fluke/oh-my-agent/commit/169a9d2a94a838f1b0444c53701804111c5b4696)), closes [#578](https://github.com/first-fluke/oh-my-agent/issues/578)
* **serena:** exclude .serena/cache from default project scan ([4cac889](https://github.com/first-fluke/oh-my-agent/commit/4cac889cdd8b93e9384309f7061f4e3b6bc83904)), closes [#578](https://github.com/first-fluke/oh-my-agent/issues/578)
* **serena:** use --project-from-cwd for project resolution ([3f22ce4](https://github.com/first-fluke/oh-my-agent/commit/3f22ce4ef70a55ded2eae449cac1adf1b37ac019)), closes [#578](https://github.com/first-fluke/oh-my-agent/issues/578)

## [10.4.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.4.1...cli-v10.4.2) (2026-06-25)


### Bug Fixes

* **agents:** raise maxTurns to prevent orchestrate mid-task cutoff ([0ed9556](https://github.com/first-fluke/oh-my-agent/commit/0ed955690f4c06c761744c3288dc6d538f10cd13))


### Documentation

* **oma-scm:** add explicit user override guardrail ([50aab2f](https://github.com/first-fluke/oh-my-agent/commit/50aab2f7b81d6208759d3b73d989d7888990398c))

## [10.4.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.4.0...cli-v10.4.1) (2026-06-22)


### Bug Fixes

* **hooks:** guard persistent mode against unknown-session state files ([cd8af17](https://github.com/first-fluke/oh-my-agent/commit/cd8af17e6be66233c63b41db17961bacbe0c9145))

## [10.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.3.3...cli-v10.4.0) (2026-06-22)


### Features

* **cli:** add ZCode workflow command vendor ([f9b6f14](https://github.com/first-fluke/oh-my-agent/commit/f9b6f1401eba60c037808d775a1d3fe7af3ecc66))
* **install:** add OpenCode to CLI picker and allow skipping selection ([08639a3](https://github.com/first-fluke/oh-my-agent/commit/08639a377cde27dbc80a74b57fc5ae9c05928a5c)), closes [#575](https://github.com/first-fluke/oh-my-agent/issues/575)


### Bug Fixes

* **manifest:** exclude run-time backups and vendored lockfile ([06d5a98](https://github.com/first-fluke/oh-my-agent/commit/06d5a98f5d22c31157db94270d32eecd5eeec349))


### Refactoring

* **contracts:** relocate generated API contracts out of skill SSOT ([275a475](https://github.com/first-fluke/oh-my-agent/commit/275a475cbc1602bf8a548e264287d4fdfdde932a))


### Documentation

* **readme:** clarify workflow table, add /schedule and kiro preset ([60a0646](https://github.com/first-fluke/oh-my-agent/commit/60a0646297c20c0aa3cbd8a3002c13ae059a900f))

## [10.3.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.3.2...cli-v10.3.3) (2026-06-21)


### Bug Fixes

* **opencode:** generate valid config in oma link ([#571](https://github.com/first-fluke/oh-my-agent/issues/571)) ([6227e1b](https://github.com/first-fluke/oh-my-agent/commit/6227e1bc910f5dbff7287985e6d3bc6b1e531c99))

## [10.3.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.3.1...cli-v10.3.2) (2026-06-20)


### Documentation

* **skills:** recommend type-fest for frontend and node backend stacks ([006f038](https://github.com/first-fluke/oh-my-agent/commit/006f03811a725b3497377b8c9a0da6809c7f4f84))

## [10.3.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.3.0...cli-v10.3.1) (2026-06-19)


### Bug Fixes

* **hooks:** make AgentMemory recall/observe never throw (flaky fix) ([d993ae4](https://github.com/first-fluke/oh-my-agent/commit/d993ae4ff9a501ef8d9d6f090ca1cc6c8b686f20))

## [10.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.2.1...cli-v10.3.0) (2026-06-19)


### Features

* **video:** inject agent-authored scripts via --script flag ([38fda9c](https://github.com/first-fluke/oh-my-agent/commit/38fda9c309943bcde6769a6740a493a59dc9d137))


### Bug Fixes

* **video:** show active caption cue and align caption timing to scenes ([67aa654](https://github.com/first-fluke/oh-my-agent/commit/67aa654feb50e19688f1cb5db79c2f5fe39c7868))
* **video:** verify headless shell binary and self-heal extraction ([f633ebd](https://github.com/first-fluke/oh-my-agent/commit/f633ebd5ef1eb8261f5ee67bc65ead7e5744c3e2))


### Documentation

* **oma-frontend:** allow Jotai or Zustand for client state ([0273a48](https://github.com/first-fluke/oh-my-agent/commit/0273a4844db9d0abdf608d77c8d3c736b173f054))
* **oma-frontend:** default shadcn/ui to Base UI engine ([f52299e](https://github.com/first-fluke/oh-my-agent/commit/f52299eeedad3b9e82b81e27256d233c9f566d80))

## [10.2.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.2.0...cli-v10.2.1) (2026-06-18)


### Refactoring

* **state:** emit L1 decisions via oma state:emit directly ([a4c2a40](https://github.com/first-fluke/oh-my-agent/commit/a4c2a40b289f7607afbb7338d5fa97415bf4b591))

## [10.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.1.0...cli-v10.2.0) (2026-06-18)


### Features

* **workflows:** replace pdf workflow with category-routed convert ([e3dca07](https://github.com/first-fluke/oh-my-agent/commit/e3dca0770441f22f7e2567b4066776c40fa96ae8))

## [10.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.0.1...cli-v10.1.0) (2026-06-18)


### Features

* **docs:** cut oma docs verify noise via docs.exclude + gitignore-aware skip ([b584773](https://github.com/first-fluke/oh-my-agent/commit/b584773d360e7587f6d07841aa794555220ccb13))


### Refactoring

* **cli:** collapse planDispatch duplicate dispatch tails ([e09fcb4](https://github.com/first-fluke/oh-my-agent/commit/e09fcb47ebd2b6ad4d02022fd6bd4bbcdf7157b2))
* **cli:** route buildExternalInvocation via vendor dispatch table ([f058c7e](https://github.com/first-fluke/oh-my-agent/commit/f058c7ef2b001129579d4021b1f440ee81e89ab9))


### Documentation

* align README multi-vendor list with actual model presets ([8c30344](https://github.com/first-fluke/oh-my-agent/commit/8c3034470f2fdcc819a4ef6f4e196f58fa68892b))
* fix stale doc references found by oma docs verify ([932bd2c](https://github.com/first-fluke/oh-my-agent/commit/932bd2ceec4caa6cd9e261f70f5e9e6b06c639b6))

## [10.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v10.0.0...cli-v10.0.1) (2026-06-18)


### Documentation

* **readme:** rewrite slash-command table as friendly one-liners ([212b3fa](https://github.com/first-fluke/oh-my-agent/commit/212b3faf01ac3aeeb63553d6527ab53a6f579bf5))
* **rules:** add schedule to generated workflow table ([da94d06](https://github.com/first-fluke/oh-my-agent/commit/da94d06f4cf6ba54acf97841ca820cca021131bf))

## [10.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.10.0...cli-v10.0.0) (2026-06-18)


### ⚠ BREAKING CHANGES

* **vendors:** complete Gemini CLI removal across .agents runtime + cli

### Features

* **vendors:** complete Gemini CLI removal across .agents runtime + cli ([ff390a8](https://github.com/first-fluke/oh-my-agent/commit/ff390a870b77f91958fafae81ef08f653a3f0f3a))


### Refactoring

* **hooks:** centralize vendor detection in .agents/hooks/core (P6) ([02b0213](https://github.com/first-fluke/oh-my-agent/commit/02b02136e463891d3c1d9b5d4e56ba11279373cb))
* **scripts:** reuse cli dispatch in agent-spawn (drop hand map) ([cfabbb7](https://github.com/first-fluke/oh-my-agent/commit/cfabbb74ab8d4452030665ee3f14899ce3c2620a))
* **scripts:** validate AgentVendor against RuntimeVendor SSOT ([33d2bf7](https://github.com/first-fluke/oh-my-agent/commit/33d2bf729883928dc51474535a5c515460b8c669))


### Documentation

* **vendors:** drop stale gemini mentions from hook-runtime comments ([b13273f](https://github.com/first-fluke/oh-my-agent/commit/b13273fcc9aff051ff1d405df1b32ac7e410602b))

## [9.10.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.9.1...cli-v9.10.0) (2026-06-18)


### Features

* **sns:** add TabNews (pt-BR) publishing target ([298a42e](https://github.com/first-fluke/oh-my-agent/commit/298a42e6ab8c25518e814e66287d0dd6b65eee46))


### Refactoring

* **runtime-dispatch:** collapse native if-chain into dispatch table ([b3ac57b](https://github.com/first-fluke/oh-my-agent/commit/b3ac57bd5d069c9171a9b36ac84a113fad9a9fba))


### Documentation

* list supported AI IDEs A-Z and unify Grok Build label ([ac6d39e](https://github.com/first-fluke/oh-my-agent/commit/ac6d39ecd30216066b8b4eb3feb4569f45de1277))

## [9.9.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.9.0...cli-v9.9.1) (2026-06-17)


### Documentation

* **oma-mobile:** align swift-ios variant with volunteerly reference ([fc0db44](https://github.com/first-fluke/oh-my-agent/commit/fc0db448ad56c933cd259a5db3b4c275354b1408))

## [9.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.8.0...cli-v9.9.0) (2026-06-17)


### Features

* **kimi:** integrate Kimi Code CLI as a first-class vendor ([cb5561a](https://github.com/first-fluke/oh-my-agent/commit/cb5561af9cf0d83da39e71ac52f84863258bc1cf))

## [9.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.7.0...cli-v9.8.0) (2026-06-16)


### Features

* **scm:** honor oma-config language for user-facing output ([629b9d7](https://github.com/first-fluke/oh-my-agent/commit/629b9d7a433b8f8417a7f7a072986e4a7b410e1b)), closes [#552](https://github.com/first-fluke/oh-my-agent/issues/552)

## [9.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.6.0...cli-v9.7.0) (2026-06-16)


### Features

* **schedule:** add cross-vendor OS-level scheduler ([14eaa55](https://github.com/first-fluke/oh-my-agent/commit/14eaa550f8ad6b3fb2aaa1e6df1fc517e0dcfdc9))

## [9.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.5.0...cli-v9.6.0) (2026-06-16)


### Features

* **serena:** add memory reaper to reclaim idle language servers ([32dcc4f](https://github.com/first-fluke/oh-my-agent/commit/32dcc4f84c5e00f9488b2ea08de6cda5650e3414))


### Documentation

* **cli:** document serena reaper commands and config ([605634c](https://github.com/first-fluke/oh-my-agent/commit/605634c6a1b3bb68f5e60862aa20ede64b132591))

## [9.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.4.0...cli-v9.5.0) (2026-06-15)


### Features

* add OpenCode vendor support for subagent dispatch ([8757e41](https://github.com/first-fluke/oh-my-agent/commit/8757e413ae5f37a180425cbda365da1ec8d02c39)), closes [#544](https://github.com/first-fluke/oh-my-agent/issues/544)
* add OpenCode vendor support for subagent dispatch ([#544](https://github.com/first-fluke/oh-my-agent/issues/544)) ([fa224ac](https://github.com/first-fluke/oh-my-agent/commit/fa224ace76d3d7a6be9b7392ee820cfc05f3a7c2))

## [9.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.3.1...cli-v9.4.0) (2026-06-14)


### Features

* **skills:** mandate repo-layer response cache across mobile variants ([58e5b11](https://github.com/first-fluke/oh-my-agent/commit/58e5b11873042f27fede9e2767d26f3c060b0ec2))

## [9.3.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.3.0...cli-v9.3.1) (2026-06-13)


### Documentation

* **i18n:** add /deepinit and /ralph rows to translated READMEs ([cbe1313](https://github.com/first-fluke/oh-my-agent/commit/cbe1313b6e8d22006d2752174449f4f185e79c8e))
* sync README and web/docs with actual CLI and skill/workflow surface ([5de4fc3](https://github.com/first-fluke/oh-my-agent/commit/5de4fc3ea700b17c92f7ba6bfa8861c943ec9a71))

## [9.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.2.0...cli-v9.3.0) (2026-06-13)


### Features

* **memory:** add memory:gc to prune project-local L1 + Serena state ([6190f80](https://github.com/first-fluke/oh-my-agent/commit/6190f80ade7ef34740981e89d285ce76b04f786d))


### Refactoring

* **commands:** flatten nested same-name dirs and files ([354b732](https://github.com/first-fluke/oh-my-agent/commit/354b732bfd369a78a6dd4e7e3278b68d7facc0b1))
* **config:** drop standalone gemini preset, redirect to antigravity ([84968cf](https://github.com/first-fluke/oh-my-agent/commit/84968cff10d06440966bef869df5e2914a0196cc))


### Documentation

* **mobile:** standardize route-layer swipe-back for nav-bar-hidden screens ([6b275e2](https://github.com/first-fluke/oh-my-agent/commit/6b275e2ed38895ad66105bd98335798c7778e7ea))

## [9.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.1.1...cli-v9.2.0) (2026-06-13)


### Features

* **hooks:** add age-based TTL to AgentMemory recall ([99012bd](https://github.com/first-fluke/oh-my-agent/commit/99012bde3fa3b0adecb8d4a9eef6302ebce4c57e))


### Bug Fixes

* **settings:** move cleanupPeriodDays to top level, stringify env tunables ([fdebf5c](https://github.com/first-fluke/oh-my-agent/commit/fdebf5c325eeab0c376ccc3495dc96ec95529636))


### Performance

* **hooks:** tighten UserPromptSubmit handler timeouts ([9f20466](https://github.com/first-fluke/oh-my-agent/commit/9f204665753e4137101ac242b48e8c8725449dc9))


### Refactoring

* **rules:** sort index deterministically, split ARB into scoped rule ([7261c42](https://github.com/first-fluke/oh-my-agent/commit/7261c423f41b68bd34c8b6bc453eb7aacf250ff4))

## [9.1.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.1.0...cli-v9.1.1) (2026-06-12)


### Bug Fixes

* **cli:** stop bulk-deleting vendor skill symlinks on every update ([5f33f83](https://github.com/first-fluke/oh-my-agent/commit/5f33f83976d7eaebc8214a5899f4d86ddc7424cf))

## [9.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.0.2...cli-v9.1.0) (2026-06-12)


### Features

* **agents:** add oma-refactor keyword triggers and uvx metric commands ([c9a7b67](https://github.com/first-fluke/oh-my-agent/commit/c9a7b67eef1cac9c19896905ee516074c6f3b043))
* **update:** append missing template config keys to oma-config.yaml ([424fd9e](https://github.com/first-fluke/oh-my-agent/commit/424fd9e8f7755b334caf6c195fedb64e88a71105))


### Bug Fixes

* **cli:** default migrated model preset to antigravity ([7a2c72f](https://github.com/first-fluke/oh-my-agent/commit/7a2c72fe336e81e1863ed7b82143c30b738c93d8))
* **docs:** cut verify false positives in extract and resolve ([3f480fe](https://github.com/first-fluke/oh-my-agent/commit/3f480feece01463d1b9faf66bef9f51a2a92697e)), closes [#533](https://github.com/first-fluke/oh-my-agent/issues/533)


### Documentation

* **cli:** list coordination, refactor, and video skills in README ([4170c8d](https://github.com/first-fluke/oh-my-agent/commit/4170c8d14ce8d917e2aa5141aaf98a760a820b35))

## [9.0.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.0.1...cli-v9.0.2) (2026-06-12)


### Bug Fixes

* **update:** never prune skills that shipped agents require ([07a331a](https://github.com/first-fluke/oh-my-agent/commit/07a331a73c144cfe5c92fbc57d222fbde01d111f))

## [9.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v9.0.0...cli-v9.0.1) (2026-06-12)


### Bug Fixes

* **skills:** close skill registry and README drift, add drift guard ([719e4db](https://github.com/first-fluke/oh-my-agent/commit/719e4dbf8f41effa20ad32942e1364d36945bed5))

## [9.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.54.0...cli-v9.0.0) (2026-06-12)


### ⚠ BREAKING CHANGES

* **agents:** the `retrieval` agent id is no longer accepted at runtime. `agents: retrieval:` overrides in oma-config.yaml are auto-migrated to `agents: explore:` by migration 014; configs edited by hand afterwards must use `explore`.

### Features

* **agents:** drop the retrieval alias; migrate configs to explore ([b2d55e5](https://github.com/first-fluke/oh-my-agent/commit/b2d55e5c82a51050d3047c1a2738fe20b221a666))

## [8.54.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.53.0...cli-v8.54.0) (2026-06-11)


### Features

* **agents:** add refactor-engineer and research-explorer agents ([e2672d3](https://github.com/first-fluke/oh-my-agent/commit/e2672d3f91396934c0a5efda9465e7d138416990))
* **agents:** rename canonical agent id retrieval to explore ([3a26950](https://github.com/first-fluke/oh-my-agent/commit/3a2695019a34125e36f2efc86662d7c31e59e38e))
* **agents:** wire research-explorer to the retrieval preset slot ([c5764ef](https://github.com/first-fluke/oh-my-agent/commit/c5764ef0462ff1a17b21bceb2c2b380e0f3add66))

## [8.53.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.52.9...cli-v8.53.0) (2026-06-11)


### Features

* **skills:** add oma-refactor skill ([53f1d88](https://github.com/first-fluke/oh-my-agent/commit/53f1d88c1f85db50556f6c093771732e0ea4636c))

## [8.52.9](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.52.8...cli-v8.52.9) (2026-06-11)


### Bug Fixes

* **antigravity:** preserve user-registered hooks in agy hooks.json ([204af86](https://github.com/first-fluke/oh-my-agent/commit/204af86e5680fe0a1a3a4031e6cf2eba68249825))
* **install:** stop writing project-level .gemini/antigravity-cli ([dce2373](https://github.com/first-fluke/oh-my-agent/commit/dce237312b0642b72b37548141857586989af962))

## [8.52.8](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.52.7...cli-v8.52.8) (2026-06-11)


### Documentation

* **readme:** drop cli section, fold per-agent models into how it works ([253d658](https://github.com/first-fluke/oh-my-agent/commit/253d65836353f7f33827adc90962c54f78259b16))

## [8.52.7](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.52.6...cli-v8.52.7) (2026-06-11)


### Refactoring

* **cli:** drop the unused CLI i18n catalog ([ceac2eb](https://github.com/first-fluke/oh-my-agent/commit/ceac2eb4a2944d3cedd0c5c5ccaea9d7f4668c89))

## [8.52.6](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.52.5...cli-v8.52.6) (2026-06-11)


### Performance

* **cli:** lazy-load command tree with an argv fast path for oma hook ([b31d08b](https://github.com/first-fluke/oh-my-agent/commit/b31d08bf75fb833455f1819488b91bc6964aa9d5))


### Refactoring

* **cli:** back terminal dashboard with dashboard/state parser ([9e193b7](https://github.com/first-fluke/oh-my-agent/commit/9e193b757446d6ac8ce5d53bec38b33da0f3d04c))
* **cli:** centralize the standard exit-code scale ([04ad3a0](https://github.com/first-fluke/oh-my-agent/commit/04ad3a0c833636db4dd3be6349eebbb9392323aa))
* **cli:** consolidate findFileUp into utils/fs-utils ([cfef58e](https://github.com/first-fluke/oh-my-agent/commit/cfef58ec308080937cd39a74e9c5866c5c41bf5c))
* **cli:** consolidate isRecord type guards into utils/type-guards ([7aba567](https://github.com/first-fluke/oh-my-agent/commit/7aba5679aebee0fd285108cd734649cf333b9c3e))
* **cli:** deduplicate search subcommand action boilerplate ([4a28d90](https://github.com/first-fluke/oh-my-agent/commit/4a28d9042e13045b76486bdbfd2497a095bf6a36))
* **cli:** derive vendor type unions from canonical constants ([9213c07](https://github.com/first-fluke/oh-my-agent/commit/9213c07f379609ee42e60ca9ada75e2379ca6be4))
* **cli:** extract shared MarkdownRecordStore for session memories ([e612e7f](https://github.com/first-fluke/oh-my-agent/commit/e612e7f1f04998eb86672d1b275d0f3b26e7bc4e))
* **cli:** extract shared run naming and dir-guard helpers from image/video ([632c83b](https://github.com/first-fluke/oh-my-agent/commit/632c83b8f859a59abf8b35020e7603ea27a408fd))
* **cli:** make command registration data-driven in cli.ts ([a57cd52](https://github.com/first-fluke/oh-my-agent/commit/a57cd52d32aaa713ec9d3a19edeff070c13c27fa))
* **cli:** restore the cross-slice boundary gate to green ([8e772f4](https://github.com/first-fluke/oh-my-agent/commit/8e772f4c647d1a1def8c27bf772e6d664aec2f17))
* **cli:** route vendor config writes through safe-write ([c46aad2](https://github.com/first-fluke/oh-my-agent/commit/c46aad27b9f56499175478b65a68c06c1664b640))
* **cli:** share auth-probe boilerplate across vendor adapters ([b5b3d73](https://github.com/first-fluke/oh-my-agent/commit/b5b3d73522c54701a5cc771ff1b21d1cf2936d9b))
* **cli:** share gemini-family settings helpers between gemini/qwen ([f0792da](https://github.com/first-fluke/oh-my-agent/commit/f0792da7a9fb1080a57ddeefcdb046d647084f51))
* **cli:** share untrusted-variant loading between composers ([cb9dcf3](https://github.com/first-fluke/oh-my-agent/commit/cb9dcf377032f1bab3371f00ae0f40c9fe51c090))
* **cli:** split agentmemory-service into file/command/orchestration layers ([5aa9cca](https://github.com/first-fluke/oh-my-agent/commit/5aa9cca211f81a39605297cd1708b6a107d69e9e))
* **cli:** use shared isRecord in qwen settings ([2948f31](https://github.com/first-fluke/oh-my-agent/commit/2948f31e5b4e7949024276bb28feb04f48115046))

## [8.52.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.52.4...cli-v8.52.5) (2026-06-10)


### Refactoring

* **cli:** split files over 500 lines into sub-modules ([e3100c3](https://github.com/first-fluke/oh-my-agent/commit/e3100c30c202faced370a7f27d75d95675881a14))


### Documentation

* **rules:** add self-describing file naming convention for frontend ([543002e](https://github.com/first-fluke/oh-my-agent/commit/543002e49c993c35c92257d8e8ad0f00f7f40a3f))

## [8.52.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.52.3...cli-v8.52.4) (2026-06-10)


### Bug Fixes

* **hooks:** align vendor hook dialects with official specs, wire commandcode ([95eedeb](https://github.com/first-fluke/oh-my-agent/commit/95eedeb26acbf199e9dac4514fa8bf194505c9d2))
* **install:** materialize only variant-required hook scripts per vendor ([d8c59fd](https://github.com/first-fluke/oh-my-agent/commit/d8c59fd9f328fcaf1155f9fb3e209118310d0f09))

## [8.52.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.52.2...cli-v8.52.3) (2026-06-10)


### Bug Fixes

* **cli:** cross-platform process and resource lifecycle hardening ([f332e1e](https://github.com/first-fluke/oh-my-agent/commit/f332e1e05ad54d5c6b37ede9b97a6b34e6fc9a22))
* **install:** copy hook runtime and agent definitions on install ([6f3993c](https://github.com/first-fluke/oh-my-agent/commit/6f3993c0c94e69caad5e5633894f57975e750153))
* **market:** deterministic clustering and diversity threshold wiring ([095775a](https://github.com/first-fluke/oh-my-agent/commit/095775aa856484931d1e7dc990a3e7e577cbcd2e))
* **platform:** case-insensitive containment and manifest hardening ([c5b8533](https://github.com/first-fluke/oh-my-agent/commit/c5b85337bb4b95e92a32248a32f29d72f4f68f2f))
* **recap:** pair responses by full prompt in claude/grok parsers ([169e621](https://github.com/first-fluke/oh-my-agent/commit/169e6213a00b5f398e73e662e135409e4dd2e29e))
* **retro:** format git dates in local timezone for shipping streak ([bbbf47c](https://github.com/first-fluke/oh-my-agent/commit/bbbf47c43e1b39de152061835449b7bf6535cbc1))
* **security:** replace shell execs and validate runtime inputs ([a802343](https://github.com/first-fluke/oh-my-agent/commit/a802343dc65b6f8ea3dccb361d2f93ed65ef79a1))

## [8.52.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.52.1...cli-v8.52.2) (2026-06-10)


### Bug Fixes

* **agent:** add auth probe timeouts and close log fd on spawn failure ([c422ce9](https://github.com/first-fluke/oh-my-agent/commit/c422ce9d7f760678bf19d598bcf7de2c6bac3f50))
* **recap:** stamp single-turn cursor sessions at file birth time ([c022b3b](https://github.com/first-fluke/oh-my-agent/commit/c022b3b1c02c85f7ec32caf9ddc5f0d18ac55d3b))
* **security:** harden cli against ssrf and injection vectors ([4ecaf22](https://github.com/first-fluke/oh-my-agent/commit/4ecaf22b9c18b79f342c39c2bb81d29e7aedf165))

## [8.52.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.52.0...cli-v8.52.1) (2026-06-10)


### Bug Fixes

* **hooks:** cap oma hook stdin read with fail-open timeout ([dffcf55](https://github.com/first-fluke/oh-my-agent/commit/dffcf556bd7797408eb67e7b5e4decb9c37e9800))

## [8.52.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.51.1...cli-v8.52.0) (2026-06-10)


### Features

* **hooks:** add serena-primer to inject serena tool guidance per session ([e6eea37](https://github.com/first-fluke/oh-my-agent/commit/e6eea37d9dceb00f9322fc26091f5ee5b7c9435a))

## [8.51.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.51.0...cli-v8.51.1) (2026-06-10)


### Bug Fixes

* **workflows:** resolve workflow review findings across all severities ([1ecf200](https://github.com/first-fluke/oh-my-agent/commit/1ecf20076025c46c8c30ddb493b21e0c582e75ef))

## [8.51.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.50.0...cli-v8.51.0) (2026-06-09)


### Features

* **cli:** add oma ralph:verify for the EXEC anti-circumvention gate ([f2502e8](https://github.com/first-fluke/oh-my-agent/commit/f2502e83ec1a0a7289cdfa4b0cf88cd2d987cb8b))


### Bug Fixes

* **hooks:** stop workflow-name artifact mentions re-triggering ralph ([5478ceb](https://github.com/first-fluke/oh-my-agent/commit/5478cebdb466f334bdf7d6ad306ee9525c38d6c6))
* **skills:** correct drifted commands, refs, and defaults across skills ([7dc29bb](https://github.com/first-fluke/oh-my-agent/commit/7dc29bbbfdf785dd727498ff9ba97a59f251406b))
* **skills:** resolve remaining low-severity review findings ([9284c6c](https://github.com/first-fluke/oh-my-agent/commit/9284c6c3ac0e3f19512126e0fd2f2d9082228151))

## [8.50.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.49.1...cli-v8.50.0) (2026-06-09)


### Features

* **workflows:** harden ralph judge independence and session memory ([2ad2796](https://github.com/first-fluke/oh-my-agent/commit/2ad279694ba2d0c4d5e159da91588e6eabb6aa9a))


### Bug Fixes

* **cli:** exclude local runtime state from prompt manifest ([ad15b6f](https://github.com/first-fluke/oh-my-agent/commit/ad15b6f1ab0e01239ad6108adcaa375f03ce6161))


### Refactoring

* **backup:** route `oma skills opt` SKILL.md backups to .agents/backup/ ([77df982](https://github.com/first-fluke/oh-my-agent/commit/77df982975ec9ac15fa7a4acda6d8beca133e4c5))

## [8.49.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.49.0...cli-v8.49.1) (2026-06-09)


### Refactoring

* **backup:** consolidate all on-disk backups under .agents/backup/ ([fb909ac](https://github.com/first-fluke/oh-my-agent/commit/fb909aca5a10719225dbae98353eb654eb0bbe51))

## [8.49.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.48.0...cli-v8.49.0) (2026-06-09)


### Features

* **antigravity:** disable feedback survey prompt on install/update ([3344a30](https://github.com/first-fluke/oh-my-agent/commit/3344a30aa6099a70904ee9ac933c717534b6fbe8))


### Bug Fixes

* **gitignore:** ignore .migration-backup created by update migrations ([22d224c](https://github.com/first-fluke/oh-my-agent/commit/22d224c40437f2e865a70b0cf0f0991de4a69588))

## [8.48.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.47.1...cli-v8.48.0) (2026-06-09)


### Features

* **ralph:** gate EXEC on ultrawork artifacts and L1 checkpoint ([31b5ff4](https://github.com/first-fluke/oh-my-agent/commit/31b5ff460c6df1b52d60a606de7995e7cfef91b3))


### Bug Fixes

* **hooks:** stop meta-discussion from activating persistent workflows ([2a7649b](https://github.com/first-fluke/oh-my-agent/commit/2a7649b3fa3996ce6605fd7e50cded1f3bbddda1))

## [8.47.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.47.0...cli-v8.47.1) (2026-06-09)


### Bug Fixes

* **skills-installer:** add commandcode to HOOK_VENDORS ([4e0b1e5](https://github.com/first-fluke/oh-my-agent/commit/4e0b1e5872965e226d13dfe3916916a496347c2e))

## [8.47.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.46.0...cli-v8.47.0) (2026-06-08)


### Features

* add commandcode vendor support ([27f072d](https://github.com/first-fluke/oh-my-agent/commit/27f072d5fd0486bb7dde2696f6416ae7930a5afe))
* **install:** revamp preset options and vendor default selection ([860f20e](https://github.com/first-fluke/oh-my-agent/commit/860f20eb653558d79c4a1ac533251aa00114362a))

## [8.46.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.45.1...cli-v8.46.0) (2026-06-08)


### Features

* **scripts:** add unified sns pipeline for dev.to and Qiita ([4513b5c](https://github.com/first-fluke/oh-my-agent/commit/4513b5c65802eb5411f808707541994c3fc584f6))

## [8.45.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.45.0...cli-v8.45.1) (2026-06-08)


### Bug Fixes

* **security:** contain path traversal in vendor install and video assets ([7317081](https://github.com/first-fluke/oh-my-agent/commit/731708102ff4bd6b5b1a26004b24983423c1ba4e))
* **security:** harden slide --inline-fonts against XSS and SSRF ([ec69987](https://github.com/first-fluke/oh-my-agent/commit/ec69987ca854eb482acb2416fe0c96a3fa124ba8))
* **security:** prevent shell command injection in CLI subprocess calls ([c069080](https://github.com/first-fluke/oh-my-agent/commit/c0690809d259ad884378df4812d3bc4162697ae6))

## [8.45.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.44.0...cli-v8.45.0) (2026-06-08)


### Features

* **agent:** add pi as a per-agent dispatch vendor ([319bafe](https://github.com/first-fluke/oh-my-agent/commit/319bafe69137ebe5a7a4a1e1de908a849ad5e85f))

## [8.44.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.43.0...cli-v8.44.0) (2026-06-07)


### Features

* **memory:** rehydrate AgentMemory facts at vendor boundary ([81717e7](https://github.com/first-fluke/oh-my-agent/commit/81717e7625d971e1d5df6c3a43bbd6817854a971))

## [8.43.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.42.0...cli-v8.43.0) (2026-06-07)


### Features

* **hook:** centralize vendor hook dispatch via oma hook abi ([2f5c89a](https://github.com/first-fluke/oh-my-agent/commit/2f5c89aed531a4170f3faa5a03966aeb9b4c7ecf))

## [8.42.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.41.3...cli-v8.42.0) (2026-06-05)


### Features

* **plugin:** bootstrap oma CLI from Claude marketplace install ([8505ac1](https://github.com/first-fluke/oh-my-agent/commit/8505ac199b4cd4e9d5d87a756b1ee25501e61404))


### Bug Fixes

* **install:** reclaim a crashed install/update lock in 60s, not 10min ([#496](https://github.com/first-fluke/oh-my-agent/issues/496)) ([a4a0c77](https://github.com/first-fluke/oh-my-agent/commit/a4a0c777a7cb86b43e4338eb90cbef510f517b3f))

## [8.41.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.41.2...cli-v8.41.3) (2026-06-05)


### Bug Fixes

* **install:** enforce TLS 1.2 in Windows installer ([772ac3d](https://github.com/first-fluke/oh-my-agent/commit/772ac3d4c75506bccf7d677d4cb463c9d815882f))

## [8.41.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.41.1...cli-v8.41.2) (2026-06-05)


### Bug Fixes

* **scripts:** improve JSON parsing from agent output in devto script ([41b9138](https://github.com/first-fluke/oh-my-agent/commit/41b9138d920e7a587b465c9921ae36d2b36e0d8d))
* **skills:** isolate eval baseline so utility lift is honest ([54e8b2a](https://github.com/first-fluke/oh-my-agent/commit/54e8b2a10aa05556a4dd4a7a37ea94105d5164fb))


### Documentation

* replace Gemini CLI with Antigravity and add Pi agent ([5874ebe](https://github.com/first-fluke/oh-my-agent/commit/5874ebea6288c0089b6dfc25968ab8f4d7530645))

## [8.41.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.41.0...cli-v8.41.1) (2026-06-05)


### Refactoring

* **slide:** drop print !important via source-side cascade fixes ([0bed0db](https://github.com/first-fluke/oh-my-agent/commit/0bed0dbedea48e250a0aed3b0f72b62b2230e424))

## [8.41.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.40.1...cli-v8.41.0) (2026-06-05)


### Features

* **antigravity:** disable agy telemetry by default ([9f35a37](https://github.com/first-fluke/oh-my-agent/commit/9f35a37075cab46a5ec83c0e0125683d2251f3bf))
* **update:** preserve installed skill selection on update ([6fa88de](https://github.com/first-fluke/oh-my-agent/commit/6fa88de9d244c83eddfefda4228a3d1031266a93))


### Bug Fixes

* **cli:** stop runAction from clobbering positional operands ([436503d](https://github.com/first-fluke/oh-my-agent/commit/436503db7df7316d9fa73ca6e3ad4bf942f31a67))

## [8.40.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.40.0...cli-v8.40.1) (2026-06-05)


### Refactoring

* **install:** replace Gemini CLI option with Antigravity (agy) ([8d957b9](https://github.com/first-fluke/oh-my-agent/commit/8d957b990ef923ceb772f06f6b6657bcf6dd2e3a))

## [8.40.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.39.0...cli-v8.40.0) (2026-06-04)


### Features

* **skills:** add oma skills opt skill optimizer ([108188e](https://github.com/first-fluke/oh-my-agent/commit/108188eed6bc67cb2c4f45800b91ded206faa57e))


### Bug Fixes

* **cli:** pass optsWithGlobals to action handlers so --yes reaches them ([de6a3a1](https://github.com/first-fluke/oh-my-agent/commit/de6a3a157fdae01a1720b2b14a3ad4a0060c4d5f))

## [8.39.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.38.0...cli-v8.39.0) (2026-06-04)


### Features

* **video:** oma-video skill, /video workflow, and key-optional CLI ([#482](https://github.com/first-fluke/oh-my-agent/issues/482)) ([846f0c1](https://github.com/first-fluke/oh-my-agent/commit/846f0c1347d7879b429c47450d85652a248513c3))

## [8.38.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.37.0...cli-v8.38.0) (2026-06-04)


### Features

* **agent:** add --read-only tool restriction to agent:spawn ([412e44e](https://github.com/first-fluke/oh-my-agent/commit/412e44e79b64885705b05d33cb299ce5c713a345))
* **doctor:** report skill eval coverage ([ff59bb1](https://github.com/first-fluke/oh-my-agent/commit/ff59bb1070c5e10ab3d487aca0a907114e8a36c3))
* **skills:** add negative-transfer sampling to skills eval ([94db859](https://github.com/first-fluke/oh-my-agent/commit/94db859328ffe1b44a9fb280b86093f624796969))
* **skills:** add oma skills eval for skill utility measurement ([f0f2a6a](https://github.com/first-fluke/oh-my-agent/commit/f0f2a6a11b29c4fdc83a98c3671a35fe9ff0937b))


### Documentation

* add SkillOpt and SkillLens to references ([25f3faa](https://github.com/first-fluke/oh-my-agent/commit/25f3faada36ab34d85af827ecb4587fa76a26453))
* document oma skills eval and eval fixture convention ([7633ee9](https://github.com/first-fluke/oh-my-agent/commit/7633ee90a1b1c2d5682936fc47b075e019df2030))

## [8.37.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.36.0...cli-v8.37.0) (2026-06-04)


### Features

* **hooks:** add qwen statusLine (HUD) support with ui nesting ([cee4023](https://github.com/first-fluke/oh-my-agent/commit/cee4023b120eaed86293621f1c8f1d9a0baea0b1))
* **pi:** add Pi support ([#478](https://github.com/first-fluke/oh-my-agent/issues/478)) ([cd12359](https://github.com/first-fluke/oh-my-agent/commit/cd123591bd651df2b9bb6b08c49cb4db69b2504d))

## [8.36.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.35.0...cli-v8.36.0) (2026-06-04)


### Features

* **cursor:** disable cursor-agent commit attribution on link ([b1dc2c1](https://github.com/first-fluke/oh-my-agent/commit/b1dc2c1b0ad0d6be0908f0361dac552b251df53f))

## [8.35.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.34.1...cli-v8.35.0) (2026-06-04)


### Features

* **skills:** add black-hole and library-size checks to skills audit ([2a5aea4](https://github.com/first-fluke/oh-my-agent/commit/2a5aea458fe99cdccc24764ed15679b8125b0f8e))


### Refactoring

* **oma-hwp:** use Node fs API and proper types in flatten-tables ([8bca339](https://github.com/first-fluke/oh-my-agent/commit/8bca3397809938cc1c52797c09b780667aed2f7c))
* **skills:** symlink workflows directly, drop generated wrappers ([0206d71](https://github.com/first-fluke/oh-my-agent/commit/0206d713fcb290ade033fd30e2fffd16ca7fe9b6))


### Documentation

* bump SSL-lite arXiv preprint reference to Version 4 ([d3b7d7e](https://github.com/first-fluke/oh-my-agent/commit/d3b7d7ee63b0d136535b75e098d4c34e23ee5a28))

## [8.34.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.34.0...cli-v8.34.1) (2026-06-04)


### Bug Fixes

* **agent:** wrap antigravity subagents in a PTY to capture headless stdout ([d85fa6c](https://github.com/first-fluke/oh-my-agent/commit/d85fa6c40b64433e07c02c87091f7a14e660e4e7))

## [8.34.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.33.0...cli-v8.34.0) (2026-06-04)


### Features

* **hooks:** restore Grok .grok/rules context mirror ([fdbe42f](https://github.com/first-fluke/oh-my-agent/commit/fdbe42fc79839d980a887210e498c8cc12cde9fd))

## [8.33.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.32.1...cli-v8.33.0) (2026-06-04)


### Features

* **mobile:** add Swift native iOS support to oma-mobile ([276e968](https://github.com/first-fluke/oh-my-agent/commit/276e9687d52c47c57a47f7327f4f76b77f67289f))
* **stack-set:** detect mobile stacks and route to resolved skill ([2d5271a](https://github.com/first-fluke/oh-my-agent/commit/2d5271a5179788ae75ee4ddfaedf90c4d9378a40))
* **verify:** run swift build/test for oma verify mobile ([564faa1](https://github.com/first-fluke/oh-my-agent/commit/564faa18c17907deede2f9b891896238037afe07))


### Refactoring

* **verify:** extract shared stack-verify schema ([2fc3f2c](https://github.com/first-fluke/oh-my-agent/commit/2fc3f2c8ffbac6b67767324cc2e665efdd05eb31))

## [8.32.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.32.0...cli-v8.32.1) (2026-06-04)


### Bug Fixes

* **codex:** add serena mcp startup timeout ([3b77a0d](https://github.com/first-fluke/oh-my-agent/commit/3b77a0df1c00daf15b5133f7a4238ddbd99029d7))

## [8.32.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.31.0...cli-v8.32.0) (2026-06-04)


### Features

* **hooks:** add pi (Earendil) extension bridge variant ([e1f98c2](https://github.com/first-fluke/oh-my-agent/commit/e1f98c21b921d9d1fe1b2a1bc16dd4ad1968ce4d))
* **hooks:** mirror Grok resume context to .grok/rules/oma-state.md ([5bcb607](https://github.com/first-fluke/oh-my-agent/commit/5bcb607aea9bb513c8eb2e14076f09b383ddb106))
* **mcp:** add chrome-devtools MCP to all vendors and migrate uvx serena ([4469116](https://github.com/first-fluke/oh-my-agent/commit/4469116c2053d6c5a986afa113a8d94da3ccbd94))


### Bug Fixes

* **hooks:** drop non-functional Grok file mirror ([0a45d85](https://github.com/first-fluke/oh-my-agent/commit/0a45d8581f724356de06484608c3446506d95dbc))
* **hooks:** make skill-injector agy-aware ([ddf4bdd](https://github.com/first-fluke/oh-my-agent/commit/ddf4bddfeb74fe69f0a5a65a4c1a8a0ab3290af3))
* **test:** update gemini migration 006 idempotency fixture for chrome-devtools ([04c09b7](https://github.com/first-fluke/oh-my-agent/commit/04c09b76eedd5d5fc75876b138dc745d1af48afb))

## [8.31.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.30.0...cli-v8.31.0) (2026-06-03)


### Features

* **hooks:** integrate Antigravity CLI (agy) hooks via .agents/hooks.json ([af99809](https://github.com/first-fluke/oh-my-agent/commit/af9980934085c77f6193d3b95b055aeaf0760fe1))

## [8.30.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.29.1...cli-v8.30.0) (2026-06-02)


### Features

* **memory:** guard daemon start races and add Windows Task Scheduler service ([a84f8de](https://github.com/first-fluke/oh-my-agent/commit/a84f8de143bdf04ff68102f68b88bea38ecb47b6))


### Bug Fixes

* **memory:** fall back to legacy launchctl load when bootstrap fails ([6aa2b5a](https://github.com/first-fluke/oh-my-agent/commit/6aa2b5ad228ca52a42a4f1d3873f25c1aaba7336))

## [8.29.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.29.0...cli-v8.29.1) (2026-06-02)


### Bug Fixes

* **memory:** align AgentMemory client with published 0.9.24 REST contract ([3c37ef8](https://github.com/first-fluke/oh-my-agent/commit/3c37ef8673fb96d5d9347ff0c20ac9ae8422476d))
* **memory:** keep AgentMemory data in ~/.agentmemory and stop the iii engine ([ce84e22](https://github.com/first-fluke/oh-my-agent/commit/ce84e22159edf7218162679bebb663b304eda1b8))

## [8.29.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.28.0...cli-v8.29.0) (2026-06-02)


### Features

* **hook:** add cross-runtime L1 compatibility probe command ([f0ee01e](https://github.com/first-fluke/oh-my-agent/commit/f0ee01e41bd1721be3a2abbeffbc326c0c65a106))
* **state:** mirror completed sessions to Serena and log boundary injects ([cf20382](https://github.com/first-fluke/oh-my-agent/commit/cf203828f7e4eb5b067298b228bcf2e8e37f5faf))


### Bug Fixes

* **recap:** read Cursor store.db read-only with busy timeout and report locks ([5383467](https://github.com/first-fluke/oh-my-agent/commit/538346748a235c84219f161b79dbf7a37b811afc))
* **state:** make _index.json CAS exhaustion recoverable and verify event-order independence ([d1b16b9](https://github.com/first-fluke/oh-my-agent/commit/d1b16b944538326b355a1fdac60af1060df5236a))


### Refactoring

* **memory:** extract AgentMemory service generator to platform module ([63bcc4a](https://github.com/first-fluke/oh-my-agent/commit/63bcc4a395aeb94d54780871f5610cc366fa92a0))

## [8.28.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.27.0...cli-v8.28.0) (2026-06-02)


### Features

* **state:** add workflow decision event commands ([d8afbaa](https://github.com/first-fluke/oh-my-agent/commit/d8afbaa9e4a9f9b2bd12a7909dd73bbcff1d1c06))

## [8.27.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.26.1...cli-v8.27.0) (2026-06-02)


### Features

* **state:** add repair command ([eb5273b](https://github.com/first-fluke/oh-my-agent/commit/eb5273bc4068872a9bfd8ec6cfa71883f2cb66d7))

## [8.26.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.26.0...cli-v8.26.1) (2026-06-01)


### Bug Fixes

* **serena:** stop dashboard opening on mcp startup ([952e905](https://github.com/first-fluke/oh-my-agent/commit/952e905b290b0f6c77359d05d8d67b2eefb1d1b9))

## [8.26.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.25.0...cli-v8.26.0) (2026-06-01)


### Features

* **doctor:** add state health diagnostics ([f25b4ff](https://github.com/first-fluke/oh-my-agent/commit/f25b4ff7e00ca46b2d7f91f9cef21c33620e7f72))

## [8.25.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.24.0...cli-v8.25.0) (2026-06-01)


### Features

* **doctor:** add self-healing gate check ([53d564a](https://github.com/first-fluke/oh-my-agent/commit/53d564a3b25dc90da188de0e9fa9f0662f66ecc1))

## [8.24.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.23.0...cli-v8.24.0) (2026-06-01)


### Features

* **state:** add archived session lookup ([0359ede](https://github.com/first-fluke/oh-my-agent/commit/0359edeb4b291d83c904b2a5f35311dc375a362a))

## [8.23.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.22.0...cli-v8.23.0) (2026-06-01)


### Features

* **intel:** complete PRD pipeline with reviews, PRD/gap split, and issues ([d1edba6](https://github.com/first-fluke/oh-my-agent/commit/d1edba6a215770f71574cf6d93d0976fd9643df9))
* **state:** expose self-healing gate check ([c9476cd](https://github.com/first-fluke/oh-my-agent/commit/c9476cd59820109fe4e716b534f8aa339b00f983))
* **web:** add copy markdown plugin to docs site ([4f26f22](https://github.com/first-fluke/oh-my-agent/commit/4f26f2230a5de85139ea197eb444ee25d1a9ed86))

## [8.22.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.21.0...cli-v8.22.0) (2026-06-01)


### Features

* **intel:** add product intelligence pipeline ([f91496d](https://github.com/first-fluke/oh-my-agent/commit/f91496db580da31e7b1d543f1fb9138773819668))

## [8.21.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.20.2...cli-v8.21.0) (2026-05-31)


### Features

* **state:** complete cross-runtime snapshot polish ([39e1d6c](https://github.com/first-fluke/oh-my-agent/commit/39e1d6cad8b2661c47e2ff3525fb7dc924cef469))


### Bug Fixes

* **oma-slide:** suppress intentional !important in print/reduced-motion layers ([7221aa3](https://github.com/first-fluke/oh-my-agent/commit/7221aa30272ecb9d65908f6caee7eb186c23025a))

## [8.20.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.20.1...cli-v8.20.2) (2026-05-31)


### Documentation

* **readme:** add dsnix (DeepSeek) to the supported-agents table ([b7d055d](https://github.com/first-fluke/oh-my-agent/commit/b7d055d42e861576c89fb05e4362ad93ac87a7be))
* **readme:** label the DeepSeek cell Reasonix instead of dsnix ([f62ebe2](https://github.com/first-fluke/oh-my-agent/commit/f62ebe283be1bb4539f0431b01c0865f25d47512))

## [8.20.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.20.0...cli-v8.20.1) (2026-05-31)


### Bug Fixes

* **market:** unblock reddit & bluesky harvest blocked by HTTP 403 ([d257b93](https://github.com/first-fluke/oh-my-agent/commit/d257b936c6773a44582bdd0b0e7777e569ff5258))
* **search:** add bluesky keyword search via api.bsky.app ([803b7a2](https://github.com/first-fluke/oh-my-agent/commit/803b7a2b1ff35e02b70300ca3fbe3795314c8fed))

## [8.20.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.19.1...cli-v8.20.0) (2026-05-31)


### Features

* **cli:** add Kiro CLI vendor and update README vendor grid ([3dcffd8](https://github.com/first-fluke/oh-my-agent/commit/3dcffd80d74753f7cf25615292c6f10402604201))


### Bug Fixes

* **docs:** align README vendor table and wire Kiro runtime dispatch ([8dfff4d](https://github.com/first-fluke/oh-my-agent/commit/8dfff4d6442cc6e1bfa88be1b053c7be7ef20a39))
* **docs:** repair README vendor grid layout for Grok and Kiro ([ecd956f](https://github.com/first-fluke/oh-my-agent/commit/ecd956faf08dd7b97b4c65614c402107a12a1c71))


### Refactoring

* **cli:** centralize agents paths and unify SHA-256 hashing ([85aff4f](https://github.com/first-fluke/oh-my-agent/commit/85aff4f50e7cc9c60a12bbf4715a49fdd5355878))

## [8.19.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.19.0...cli-v8.19.1) (2026-05-30)


### Documentation

* **i18n:** refine korean docs for natural phrasing ([fc4112f](https://github.com/first-fluke/oh-my-agent/commit/fc4112f0c06b3fea801ce0e613ce0bcc542d56d3))

## [8.19.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.18.0...cli-v8.19.0) (2026-05-30)


### Features

* **cli:** add memory:maintain and memory:upgrade commands ([4023836](https://github.com/first-fluke/oh-my-agent/commit/4023836cb86411189b33373ddb8bf0f35e030572))

## [8.18.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.17.1...cli-v8.18.0) (2026-05-29)


### Features

* **doctor:** report AgentMemory diagnostics ([0ee3054](https://github.com/first-fluke/oh-my-agent/commit/0ee3054dfe431dd07f9c40e45a2b12e8d357717d))


### Bug Fixes

* **doctor:** use visual-width-aware padding for table alignment ([d12bc8c](https://github.com/first-fluke/oh-my-agent/commit/d12bc8c8adf3a8cc05dc5f0e8dbe4ac601afa64a))

## [8.17.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.17.0...cli-v8.17.1) (2026-05-29)


### Bug Fixes

* **agent:** route subagent result artifacts to .serena/memories with parseable status ([326a228](https://github.com/first-fluke/oh-my-agent/commit/326a228d0ece3e5c1e552c37c73051863b306fcf))

## [8.17.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.16.0...cli-v8.17.0) (2026-05-29)


### Features

* **memory:** import vendor history into AgentMemory ([e75aaaf](https://github.com/first-fluke/oh-my-agent/commit/e75aaafdd2bc4932d00d75eea8b2aefb35140f47))


### Documentation

* add oma-slide skill entry to README agent tables ([80d7e38](https://github.com/first-fluke/oh-my-agent/commit/80d7e38fb02d27f3844bbe1ed370fcc804e4512b))

## [8.16.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.15.0...cli-v8.16.0) (2026-05-28)


### Features

* **memory:** manage AgentMemory service lifecycle ([c274ab5](https://github.com/first-fluke/oh-my-agent/commit/c274ab5b8bc037b647f11bfcda798154c59fa027))

## [8.15.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.14.0...cli-v8.15.0) (2026-05-28)


### Features

* **memory:** install AgentMemory service during setup ([c5a6462](https://github.com/first-fluke/oh-my-agent/commit/c5a646285451879c7fa24b47c3b5220ca624b002))

## [8.14.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.13.0...cli-v8.14.0) (2026-05-28)


### Features

* **memory:** add AgentMemory setup and daemon commands ([10b846a](https://github.com/first-fluke/oh-my-agent/commit/10b846ae3b1267b6756c7a3a080379b1a08cccc3))

## [8.13.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.12.0...cli-v8.13.0) (2026-05-27)


### Features

* **doctor,memory:** extend vendor doc checks and add memory CLI commands ([a2f22a7](https://github.com/first-fluke/oh-my-agent/commit/a2f22a7cd7e03ef2dd97f62184f88e6ac5157626))


### Bug Fixes

* **doctor:** align unresponsive CLI test with 5s probe timeout ([4464048](https://github.com/first-fluke/oh-my-agent/commit/44640485f1a0910686391a052a661b2cd53cc914))
* **doctor:** increase CLI probe timeout to 5s ([61dea9d](https://github.com/first-fluke/oh-my-agent/commit/61dea9dd2b4c7fc5bccbe31fde6964f6d8cc6587))
* **doctor:** raise vitest timeout for 5s CLI probe test ([80d380c](https://github.com/first-fluke/oh-my-agent/commit/80d380c4bb1949e0a2b96ce0fbcf92583bff3921))
* **doctor:** satisfy tsc in vendor doc test helper ([e559236](https://github.com/first-fluke/oh-my-agent/commit/e5592360b512f5492b6e958dff66ad054cbc1246))

## [8.12.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.11.0...cli-v8.12.0) (2026-05-27)


### Features

* add first-class Grok support ([cb57928](https://github.com/first-fluke/oh-my-agent/commit/cb5792813c34c799455fa37bb0e97088cd8ee889))


### Bug Fixes

* **grok:** add grok to RuntimeVendor and harden parser/renderer for tsc ([ec2cfd3](https://github.com/first-fluke/oh-my-agent/commit/ec2cfd308c3d5f26dc16569e21df6ebee640c581))


### Documentation

* add grok to model_preset lists in alphabetical order ([7ef90af](https://github.com/first-fluke/oh-my-agent/commit/7ef90afd553f107e939a4d515eda2850e9319e8d))

## [8.11.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.10.2...cli-v8.11.0) (2026-05-27)


### Features

* **oma-slide:** add Canva MCP integration and auto-provisioning ([fc2c599](https://github.com/first-fluke/oh-my-agent/commit/fc2c5993207ee513aa12a81ffcffaf3b0a473c13))
* **slide:** add print support and improve local CSS scoping ([613da42](https://github.com/first-fluke/oh-my-agent/commit/613da4270903723abbe1087877f5eb298c541688))


### Refactoring

* **hooks:** extract state snapshot rendering to vendor-renderer ([570b2d2](https://github.com/first-fluke/oh-my-agent/commit/570b2d2142d97c8d6ca5fcfa7d128186b98d94b8))


### Documentation

* **core:** update auto-generated agent tables ([bba294f](https://github.com/first-fluke/oh-my-agent/commit/bba294faa8ea88fb2dfa22d376d5166865f521c2))
* **oma-slide:** default decks to session result paths ([bdec8c4](https://github.com/first-fluke/oh-my-agent/commit/bdec8c4a58beb000aee8fec1bf79037e2fd9b8f4))

## [8.10.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.10.1...cli-v8.10.2) (2026-05-26)


### Bug Fixes

* **slide:** repair corrupt editor /screenshot dataUrl ([a66f920](https://github.com/first-fluke/oh-my-agent/commit/a66f920d21cd85e7adf79e2aaf4fb32432433503))

## [8.10.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.10.0...cli-v8.10.1) (2026-05-26)


### Bug Fixes

* **slide:** correct blank/collided/cropped merged viewer, bundle, and PDF ([fa99c3c](https://github.com/first-fluke/oh-my-agent/commit/fa99c3c77158f8f26931347747dc961748d4c4d1))

## [8.10.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.9.0...cli-v8.10.0) (2026-05-26)


### Features

* add Cursor plugin manifest for marketplace support ([878735b](https://github.com/first-fluke/oh-my-agent/commit/878735b7e3463b45273e6e81de5812571dd04d44))
* **slide:** add oma-slide deck toolkit (skill + CLI) ([a41c852](https://github.com/first-fluke/oh-my-agent/commit/a41c8524f01f05438dcd456473805096fe8c9ab0))
* **state:** add AgentMemory observe provider ([#433](https://github.com/first-fluke/oh-my-agent/issues/433)) ([1bb811a](https://github.com/first-fluke/oh-my-agent/commit/1bb811a49222f6e07f4c4a0cbecd6712b709398b))


### Bug Fixes

* **install:** honor --yes on `oma install` subcommand ([010e1dc](https://github.com/first-fluke/oh-my-agent/commit/010e1dc18a67f22eeec9ca4c96a2334cb7d07e2c))
* **install:** release install lock on early exit and signals ([e2e2814](https://github.com/first-fluke/oh-my-agent/commit/e2e2814b76e554c46deea3ffcc0688764d723597))
* restore missing fields in claude-plugin manifest ([38dfbc5](https://github.com/first-fluke/oh-my-agent/commit/38dfbc57347916d1d0722711ecf132c6085f8259))
* **slide:** drop trailing blank page in PDF export ([34697d7](https://github.com/first-fluke/oh-my-agent/commit/34697d7f5154ec8afb08b778149d45ef1cfd2f3b))
* **slide:** render blank deck when deck-stage.js loads in &lt;head&gt; ([53f590e](https://github.com/first-fluke/oh-my-agent/commit/53f590ef366a1b4f8040ba406a1bd5fd4f5c1a70))

## [8.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.8.0...cli-v8.9.0) (2026-05-26)


### Features

* **state:** enforce L1 decision snapshots ([203ddfb](https://github.com/first-fluke/oh-my-agent/commit/203ddfb13ee54c8e06c672b681c5015be1210fe2))

## [8.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.7.0...cli-v8.8.0) (2026-05-25)


### Features

* add L1 state hooks ([5367519](https://github.com/first-fluke/oh-my-agent/commit/5367519687ae079ae4d328ad40eca2d929e49764))
* **recap:** add antigravity parser and extract shared parser utils ([d314a20](https://github.com/first-fluke/oh-my-agent/commit/d314a20dc0d5e5145649c78dd12413865965e690))

## [8.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.6.0...cli-v8.7.0) (2026-05-24)


### Features

* **translator:** add humanizer-aware voice sample calibration ([6ff9f37](https://github.com/first-fluke/oh-my-agent/commit/6ff9f374b346b45873f4db7971fda9bfd7f6ac46))

## [8.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.5.3...cli-v8.6.0) (2026-05-24)


### Features

* **antigravity:** agy mcp_config.json compatibility ([0099f2c](https://github.com/first-fluke/oh-my-agent/commit/0099f2cf82aebe1a2a9f6d8f8b13b08b6d61eae3))
* **doctor:** dual-install presence + legacy backfill hint ([b628353](https://github.com/first-fluke/oh-my-agent/commit/b628353af565792e4bb87c7b7fbd658b83e872d8))
* **install:** --global mode + context singleton + lock + guards + i18n + hook dedup ([36220f6](https://github.com/first-fluke/oh-my-agent/commit/36220f68ca011a43e5ddbdc3d83b391ea801716e))
* **meta:** merge install state into _version.json (schemaVersion=2) ([72f3d20](https://github.com/first-fluke/oh-my-agent/commit/72f3d20ecb6a275ea8f5ff424092e015cd0f97e2))
* **platform:** harden createLink with SSOT validation and Win32 long-path ([cda3424](https://github.com/first-fluke/oh-my-agent/commit/cda342471ac1b8f20c585a5629586f97e1093542))
* **skills:** unify workflow skills under .agents/skills/ SSOT (Migration 011) ([757d697](https://github.com/first-fluke/oh-my-agent/commit/757d697f6340519b1921d7c49b8b5b1b69c7289a))
* **uninstall:** add oma uninstall [--global] with dry-run preview ([ffb2bd5](https://github.com/first-fluke/oh-my-agent/commit/ffb2bd538ed52dc52cb17ca5f34fbee938e885a0))
* **utils:** add safeWriteJson + safeReadJson with vendor-file guard ([a6dd155](https://github.com/first-fluke/oh-my-agent/commit/a6dd1555cbcedf87c6c617e0a855fb123ce847a6))


### Refactoring

* **skills:** rename createCliSymlinks → createVendorSymlinks, add Qwen ([5fb7b6e](https://github.com/first-fluke/oh-my-agent/commit/5fb7b6e3820502a1340ed299c6eed6b40cef7efb))
* **vendors:** unify apply&lt;Vendor&gt;&lt;Subject&gt; naming convention ([51deebb](https://github.com/first-fluke/oh-my-agent/commit/51deebb348479fa619d5a418490041f4af17b009))


### Documentation

* global-install + oma-config-semantics guides with 10-locale i18n ([b618fc5](https://github.com/first-fluke/oh-my-agent/commit/b618fc52a9d467699f9a7cf052343e4c9a804eb0))

## [8.5.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.5.2...cli-v8.5.3) (2026-05-24)


### Documentation

* reword agent table descriptions into plain sentences ([34d4e94](https://github.com/first-fluke/oh-my-agent/commit/34d4e940ec71c175738c72c51fabd1132096cd6d))

## [8.5.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.5.1...cli-v8.5.2) (2026-05-22)


### Refactoring

* **cli:** drop deprecated gemini from user-facing help text ([e2ea553](https://github.com/first-fluke/oh-my-agent/commit/e2ea553c6b6c2b8a3ee78ac68282b570e3014e04))


### Documentation

* remove deprecated gemini from vendor and preset listings ([71915ff](https://github.com/first-fluke/oh-my-agent/commit/71915ff65a064730a7cdc753625f6c028ed662e6))

## [8.5.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.5.0...cli-v8.5.1) (2026-05-21)


### Bug Fixes

* **verify:** replace globSync with deterministic matcher for hidden dirs ([b3b6401](https://github.com/first-fluke/oh-my-agent/commit/b3b64014fae90e433d2bbf21c2b92f3acabf98f8))

## [8.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.4.0...cli-v8.5.0) (2026-05-21)


### Features

* **cli:** add TF-IDF cross-skill boundary audit ([086bfbe](https://github.com/first-fluke/oh-my-agent/commit/086bfbe1ff35ba97e7288956d5f923c512d4fc52))
* **skills:** domain-gated exposure + structured outputs schema ([52f0d31](https://github.com/first-fluke/oh-my-agent/commit/52f0d31f3b8b23c831d7f1128ce429fbd5ed29fe))
* **verify:** add closure check via structured Expected outputs ([7ab4b51](https://github.com/first-fluke/oh-my-agent/commit/7ab4b51f6052b53a527c58359d5a5be5033b2e36))


### Bug Fixes

* **image:** drop unused config arg from AntigravityProvider call ([eb350d4](https://github.com/first-fluke/oh-my-agent/commit/eb350d44f5067bb12b04bd8e4927d5dde8156226))


### Documentation

* **readme:** cite scaling-laws-of-skills preprint ([1611b52](https://github.com/first-fluke/oh-my-agent/commit/1611b520933bc0e03afb51b85431388bbb3e104e))

## [8.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.3.0...cli-v8.4.0) (2026-05-20)


### Features

* **installer:** auto-install serena via uv tool on windows ([cff9c21](https://github.com/first-fluke/oh-my-agent/commit/cff9c215c48eadc23aad0cf178e010f4d78851e9))


### Documentation

* sync quick start + installation docs for serena bootstrap ([80be2a2](https://github.com/first-fluke/oh-my-agent/commit/80be2a2e7228bfb9008c5237091f88d6c91065b4))
* trim apm mechanism note and swap gemini for cursor in vendor list ([dd1d77f](https://github.com/first-fluke/oh-my-agent/commit/dd1d77f4e61d767b8f58163df5b36383f2cd87dc))

## [8.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.2.1...cli-v8.3.0) (2026-05-20)


### Features

* **image:** replace gemini vendor with keyless antigravity (agy) ([1d23e5a](https://github.com/first-fluke/oh-my-agent/commit/1d23e5a0ab6e8f91057ca1eca1a431bbc9b736eb))

## [8.2.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.2.0...cli-v8.2.1) (2026-05-20)


### Bug Fixes

* **ci:** also pass NPM_CONFIG_TOKEN to bun publish ([0e51b8e](https://github.com/first-fluke/oh-my-agent/commit/0e51b8e2e5cc09193b064122e2d2e1e4e9c04980))
* **ci:** use NODE_AUTH_TOKEN for bun publish auth ([44e7824](https://github.com/first-fluke/oh-my-agent/commit/44e7824b08f313065da01e0ba0ba5359cc951e3c))


### Refactoring

* **link:** promote link() to vendor reconciliation kernel ([9e8a0b1](https://github.com/first-fluke/oh-my-agent/commit/9e8a0b10a9fb58b75192933ac68f8177c0a4c304))
* **update,install:** delegate vendor write to link kernel ([30d72af](https://github.com/first-fluke/oh-my-agent/commit/30d72afcef64e7c54a57269f06906a9ac0ab7760))


### Documentation

* regenerate vendor guides via oma link ([8e670d4](https://github.com/first-fluke/oh-my-agent/commit/8e670d4497171e51494e76898c721cd6281d7d13))

## [8.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.1.0...cli-v8.2.0) (2026-05-20)


### Features

* **cli:** warn when oma-config targets the deprecated Gemini CLI ([11c5e28](https://github.com/first-fluke/oh-my-agent/commit/11c5e2882c741081026ea02b512bbbf848023e72))


### Bug Fixes

* **scm:** quote skill description frontmatter ([2a225df](https://github.com/first-fluke/oh-my-agent/commit/2a225df7dd5d39d3df39ff6029bda0c8a1919522))

## [8.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v8.0.0...cli-v8.1.0) (2026-05-20)


### Features

* **hud:** wire HUD for Gemini CLI and Antigravity (agy) ([598e20b](https://github.com/first-fluke/oh-my-agent/commit/598e20bbb06134c24c64a80a3695b14b14d69ebd))

## [8.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.23.2...cli-v8.0.0) (2026-05-20)


### ⚠ BREAKING CHANGES

* **cli:** `antigravity` preset is no longer an alias for `mixed`. Existing configs with `model_preset: antigravity` will now resolve to the agy-targeted preset on next run; users without `agy` installed should switch their preset or install the binary.

### Features

* **cli:** add antigravity (agy) as first-class vendor ([715e7b1](https://github.com/first-fluke/oh-my-agent/commit/715e7b1c24d5b67376edb4af0b0084544efcaff4))

## [7.23.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.23.1...cli-v7.23.2) (2026-05-19)


### Documentation

* **readme:** translate agent compatibility table across locales ([f5716ae](https://github.com/first-fluke/oh-my-agent/commit/f5716aed2ae69cf55bd745447a33bf2ec9613126))

## [7.23.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.23.0...cli-v7.23.1) (2026-05-19)


### Bug Fixes

* **cli:** retry rmSync in update-cursor test to dodge Windows EBUSY ([8a2a7d7](https://github.com/first-fluke/oh-my-agent/commit/8a2a7d7736bdceb417c4a89489167f5619543801))


### Documentation

* **skills:** cross-link observability handoffs across 8 skills ([6d5e99f](https://github.com/first-fluke/oh-my-agent/commit/6d5e99f265e2e3073bf78b54f1f4d161fad69b20))

## [7.23.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.22.0...cli-v7.23.0) (2026-05-19)


### Features

* **cli:** expand install presets with web/mobile/research/content ([06a8c64](https://github.com/first-fluke/oh-my-agent/commit/06a8c6406f6d5e618bdb071e8f98ca0614fd9af2))

## [7.22.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.21.0...cli-v7.22.0) (2026-05-19)


### Features

* **observability:** add WAF rule observability page ([07607ed](https://github.com/first-fluke/oh-my-agent/commit/07607ed4a56594d4bc553d90b3e03621e120cb52))


### Bug Fixes

* **repo:** force LF line endings to unblock Windows CI lint ([78e83a4](https://github.com/first-fluke/oh-my-agent/commit/78e83a48d6c267a94cec0c673713ceb9ea33f173))


### Refactoring

* **cli:** tighten lint hygiene, replace shell pipeline, modernize tests ([07fa9ba](https://github.com/first-fluke/oh-my-agent/commit/07fa9bad519a4d9777fa79ad1d1db4cc6927d0f5))
* **skills:** make intent-rules and examples english-only ([0f14076](https://github.com/first-fluke/oh-my-agent/commit/0f14076bccaa5802e59d633897bb6bcbfc9be4b1))

## [7.21.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.20.1...cli-v7.21.0) (2026-05-19)


### Features

* **cli:** align Cursor Agent auth, models, and dispatch ([bb37391](https://github.com/first-fluke/oh-my-agent/commit/bb3739150f8ed1d9f9d42e65090d04a56220a45c))
* **cli:** ingest Cursor transcripts and harden recap dashboard ([bb9b5b4](https://github.com/first-fluke/oh-my-agent/commit/bb9b5b4b39a758a18cd40e96cbaf8a2caa4de0f5))


### Bug Fixes

* **test:** satisfy SpawnSyncReturns typing in cursor recap tests ([44d8dcf](https://github.com/first-fluke/oh-my-agent/commit/44d8dcf0f8ced09c91b09c0b35ead2fbc40cb58c))

## [7.20.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.20.0...cli-v7.20.1) (2026-05-18)


### Bug Fixes

* **stats:** pad before color so ANSI codes don't break table width ([e24d833](https://github.com/first-fluke/oh-my-agent/commit/e24d833c84ad7b2b11fe00ee5cbcbd6254d795b2))

## [7.20.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.19.0...cli-v7.20.0) (2026-05-17)


### Features

* **migrations:** add 010-rename-preset-keys auto-migration ([2c6724c](https://github.com/first-fluke/oh-my-agent/commit/2c6724c8c0b41845d63762bf15b864a83a796262))


### Bug Fixes

* **migrations:** null-guard regex match result in 010 ([1b3cda3](https://github.com/first-fluke/oh-my-agent/commit/1b3cda3a2f2ea7404f76b16d8d8d48dae482608e))


### Refactoring

* **cli:** rename model preset keys (claude-only→claude, antigravity→mixed) ([681042d](https://github.com/first-fluke/oh-my-agent/commit/681042d60a0912a5f7f80ebcbfcb46459e438e0a))


### Documentation

* update preset name references to new vendor scheme ([2f49afb](https://github.com/first-fluke/oh-my-agent/commit/2f49afbab98e733fccef180cd43e1b25d46c4487))

## [7.19.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.18.0...cli-v7.19.0) (2026-05-17)


### Features

* **serena:** apply Claude .mcp.json and Gemini bridge override in oma update ([ad8d7d6](https://github.com/first-fluke/oh-my-agent/commit/ad8d7d6a62fb109de4aa044ffabbc1e88b467b26))


### Bug Fixes

* **test:** stub install_* functions in install-sh main pipe test ([e7af667](https://github.com/first-fluke/oh-my-agent/commit/e7af6677bcdb54b9cbcb79fab32de737ba1c1eba))

## [7.18.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.17.0...cli-v7.18.0) (2026-05-17)


### Features

* **readme:** add 'Works With Every Agent' vendor logos table ([e8b4211](https://github.com/first-fluke/oh-my-agent/commit/e8b42113493f4e03f65979667dde93a48d0af518))
* **serena:** opt-in serena-agent auto-upgrade during oma update ([c0e42d6](https://github.com/first-fluke/oh-my-agent/commit/c0e42d6b2bb5c641056aae6d9839e29e4cbd154a))


### Refactoring

* **cli:** move stats metrics to .agents/state ([1983d4d](https://github.com/first-fluke/oh-my-agent/commit/1983d4d6dcf7e5e545948efc381b3769bd65df16))


### Documentation

* **claude:** reorder rules table by usage frequency ([da8e196](https://github.com/first-fluke/oh-my-agent/commit/da8e196eabc2e6c777d08aff4d3144ba7350f3f5))

## [7.17.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.16.0...cli-v7.17.0) (2026-05-17)


### Features

* **serena:** migrate to uv tool install with per-vendor MCP contexts ([d79e51d](https://github.com/first-fluke/oh-my-agent/commit/d79e51dbd44362f18bd7e2978a163e026cfa94b6))


### Bug Fixes

* **mcp:** switch serena context from antigravity to ide ([163a6f2](https://github.com/first-fluke/oh-my-agent/commit/163a6f2143883124d02046a83765e2d1552bd08e))
* **test:** normalize Windows backslashes in session-cost fs mocks ([17ea918](https://github.com/first-fluke/oh-my-agent/commit/17ea9182978acf2606b2347b08eb3de6218d5718))
* **test:** use POSIX paths for direct mock store access ([0f0994a](https://github.com/first-fluke/oh-my-agent/commit/0f0994a999a51de3a7dd54bc6333bbc21df27918))

## [7.16.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.15.0...cli-v7.16.0) (2026-05-17)


### Features

* **rules:** add serena MCP code-search guidance to vendor docs ([8ae45f9](https://github.com/first-fluke/oh-my-agent/commit/8ae45f995864620269a6d3b41a3ea7a117b1500f))
* **web:** enable PWA via @docusaurus/plugin-pwa ([da1362e](https://github.com/first-fluke/oh-my-agent/commit/da1362e39423de6998ec85272c5975fcea859762))

## [7.15.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.14.2...cli-v7.15.0) (2026-05-17)


### Features

* **agent:spawn:** expose --isolation=worktree for per-spawn git worktree ([8e5ebf5](https://github.com/first-fluke/oh-my-agent/commit/8e5ebf5a53aa53c7cdba59351850de41c8db6b38))
* **image:** allow arbitrary WxH sizes within gpt-image-2 limits ([2acef68](https://github.com/first-fluke/oh-my-agent/commit/2acef685c7715e8f83e638d4f2a1c9e9b79ee3eb))
* **stats:** surface session-cost telemetry with vendor breakdown and USD estimate ([c31778d](https://github.com/first-fluke/oh-my-agent/commit/c31778d3224efaf5c5933acb6b1e161aa80ad2e8))
* **vault:** os-keychain credential store via @napi-rs/keyring ([ec33b53](https://github.com/first-fluke/oh-my-agent/commit/ec33b53d5f88059ba7bc8e4ae60962b9f642dd4f))


### Bug Fixes

* **stats:** cache byVendor entry to satisfy noUncheckedIndexedAccess ([5abbf22](https://github.com/first-fluke/oh-my-agent/commit/5abbf2282f3862948c6a1759ba2bda1d258f90a7))


### Documentation

* **readme:** surface verify, quota_cap, ralph JUDGE, Exploration Loop, monorepo routing ([2558fb1](https://github.com/first-fluke/oh-my-agent/commit/2558fb103cc185bd35d01d567226e3a081ddfc3c))

## [7.14.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.14.1...cli-v7.14.2) (2026-05-16)


### Performance

* **web:** enable Docusaurus Faster (Rspack/SWC) and drop webpack override ([139378f](https://github.com/first-fluke/oh-my-agent/commit/139378f497531c677a8e62136c445a59bb4e5881))


### Documentation

* add CITATION.cff with release-please auto-versioning ([f081b04](https://github.com/first-fluke/oh-my-agent/commit/f081b048efa685ea0acb46032ecf8283cea59909))

## [7.14.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.14.0...cli-v7.14.1) (2026-05-16)


### Documentation

* **readme:** add oma-academic-writer, oma-market, oma-voice rows ([e2598c9](https://github.com/first-fluke/oh-my-agent/commit/e2598c9c2255fa56f6156e9e527df9034371cd7f))

## [7.14.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.13.0...cli-v7.14.0) (2026-05-15)


### Features

* **voice:** add oma-voice skill for local TTS/STT via Voicebox MCP ([3a0a7fb](https://github.com/first-fluke/oh-my-agent/commit/3a0a7fb48c2ecbed80a425d837fa0a93f0e13dc8))

## [7.13.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.12.1...cli-v7.13.0) (2026-05-15)


### Features

* **market:** add discover-competitors (LLM-first peer-entity candidates) ([e19ee27](https://github.com/first-fluke/oh-my-agent/commit/e19ee27001dd8bafc8b988141a4763868a8fa23f))
* **market:** add oma-market skill with deterministic CLI pipeline ([3d42406](https://github.com/first-fluke/oh-my-agent/commit/3d4240661aa3b202e660099c44a4d35245455122))
* **search:** add clien, okky, duckduckgo (ddgs) handlers ([09bfbb4](https://github.com/first-fluke/oh-my-agent/commit/09bfbb434a3be82963c2a73d783b2c5ee389a23c))


### Documentation

* **api-contracts:** align _shared/api-contracts path to _shared/core/api-contracts ([1edd5bf](https://github.com/first-fluke/oh-my-agent/commit/1edd5bf96e8ef30e8e6b7b36e6ba8ec407ff40a4))
* **oma-docs:** sync skill and ARCHITECTURE to no-LLM-call pattern ([e38dc57](https://github.com/first-fluke/oh-my-agent/commit/e38dc57f7269c558c0d12e6a390047c799879e6e))
* **oma-pm:** unify plan secondary output to result-pm.md ([f797932](https://github.com/first-fluke/oh-my-agent/commit/f797932fcb9ff85bccbd5dfef0489310b1a2fe27))

## [7.12.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.12.0...cli-v7.12.1) (2026-05-13)


### Bug Fixes

* **hooks:** suppress ralph false-positive on meta-discussion prompts ([88307cf](https://github.com/first-fluke/oh-my-agent/commit/88307cff4a297e0ae4d850a35489a34fd6b35ff6))

## [7.12.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.11.0...cli-v7.12.0) (2026-05-12)


### Features

* add telemetry opt-in to oma-config for all vendors ([22265cd](https://github.com/first-fluke/oh-my-agent/commit/22265cd913310693418cfb1d04cdeaf04f00ecd5))

## [7.11.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.10.0...cli-v7.11.0) (2026-05-12)


### Features

* **workflows:** bias brainstorm and work loops toward structural fixes ([50ce165](https://github.com/first-fluke/oh-my-agent/commit/50ce16541b2aa2fba9d6bbe9319a4497d56ca609))

## [7.10.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.9.0...cli-v7.10.0) (2026-05-12)


### Features

* **workflows:** add recap workflow for oma-recap ([1d328ef](https://github.com/first-fluke/oh-my-agent/commit/1d328ef4c539d9cb695a34c84ec37a6f445584ec))

## [7.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.8.0...cli-v7.9.0) (2026-05-11)


### Features

* **cli:** preserve user-upgraded effortLevel in claude settings ([4e0f50f](https://github.com/first-fluke/oh-my-agent/commit/4e0f50f52f47e138587f86dc9063fc88daba8c2a))

## [7.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.7.2...cli-v7.8.0) (2026-05-11)


### Features

* **scripts:** add sns:devto weekly draft generator ([e47f72c](https://github.com/first-fluke/oh-my-agent/commit/e47f72c520b35db2a8670d35414d4e06b31e8590))

## [7.7.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.7.1...cli-v7.7.2) (2026-05-11)


### Documentation

* **readme:** drop redundant '(Vercel deepsec)' parenthetical ([3901bb5](https://github.com/first-fluke/oh-my-agent/commit/3901bb577e9292020d97f16a925a1b688cf1f465))
* **readme:** hide oma-coordination from agent team table ([817377e](https://github.com/first-fluke/oh-my-agent/commit/817377eb03eab6a320d448011d93772a8cd49928))

## [7.7.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.7.0...cli-v7.7.1) (2026-05-11)


### Bug Fixes

* **benchmarks:** drop gradient hero text in oma landing ([c9f6e13](https://github.com/first-fluke/oh-my-agent/commit/c9f6e136558e8dda3d4d816deb2ad1c0f222ede2))

## [7.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.6.0...cli-v7.7.0) (2026-05-11)


### Features

* **oma-db:** add verification discrepancy audit guidance ([16a8130](https://github.com/first-fluke/oh-my-agent/commit/16a8130a47406e9817d447d8c8822c989cdeaaf1))


### Bug Fixes

* **hooks/keyword-detector:** align CLI-invocation guard with vendor source of truth ([3c469dd](https://github.com/first-fluke/oh-my-agent/commit/3c469dd3687d7aedc16ca86368c24f50a74791e2))
* **hooks/keyword-detector:** require explicit CLI signal for oma-family brands ([9be137a](https://github.com/first-fluke/oh-my-agent/commit/9be137a2761748d158f5e26fd0fcf0c45d98cf03))


### Refactoring

* **cli:** consolidate vendor list to a single source of truth ([ef03ac4](https://github.com/first-fluke/oh-my-agent/commit/ef03ac4f558aad0e7e8b9266fb4624bb22ec7ffe))

## [7.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.5.0...cli-v7.6.0) (2026-05-11)


### Features

* **cli:** auto-register skills from .agents/skills/ frontmatter ([050f16f](https://github.com/first-fluke/oh-my-agent/commit/050f16fd40cda809fa83d19aed6a06edb8b3e45f))


### Bug Fixes

* **doctor:** bound CLI version probe with spawn timeout race ([edcf523](https://github.com/first-fluke/oh-my-agent/commit/edcf523f384136d0838a881144428ed41042c5c4))
* **hooks/keyword-detector:** close fullwidth/hyphen bypasses and add CLI invocation guard ([3dfc2dc](https://github.com/first-fluke/oh-my-agent/commit/3dfc2dc1d3998e29b1dc9223de237a3baf01b78c))

## [7.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.4.0...cli-v7.5.0) (2026-05-10)


### Features

* **cli:** show added/removed skills and workflows on update ([c03baf9](https://github.com/first-fluke/oh-my-agent/commit/c03baf9f168037f302b32d70b0924ee59fdad828))


### Refactoring

* **cli:** merge cli-kit/ into utils/ ([71bf0b9](https://github.com/first-fluke/oh-my-agent/commit/71bf0b94e603e27837195f312d2566843ec0553a))

## [7.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.3.3...cli-v7.4.0) (2026-05-10)


### Features

* **skills:** add oma-deepsec skill and /deepsec workflow ([56eb571](https://github.com/first-fluke/oh-my-agent/commit/56eb571e92df7b48b27f7fa89678cad169fa4d22))

## [7.3.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.3.2...cli-v7.3.3) (2026-05-09)


### Documentation

* list cursor-only preset across guides and i18n locales ([afe62b4](https://github.com/first-fluke/oh-my-agent/commit/afe62b481a2b75f0bfe2e4a14aaa6660ab1dbedc))
* **readme:** list cursor-only preset in per-agent-models section ([230daef](https://github.com/first-fluke/oh-my-agent/commit/230daef0a68294270cd9a7eb210a2d679787511b))

## [7.3.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.3.1...cli-v7.3.2) (2026-05-09)


### Bug Fixes

* **codex:** rename codex_hooks → hooks and migrate deprecated key ([f3e6474](https://github.com/first-fluke/oh-my-agent/commit/f3e64740724b2a50a4781d09bfec034ee90dbcaf))

## [7.3.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.3.0...cli-v7.3.1) (2026-05-09)


### Documentation

* **academic-writer:** reframe HD-grade as publication-grade ([27150c0](https://github.com/first-fluke/oh-my-agent/commit/27150c0ba5a2701c4a4dd11378f640efd8b2fb1a))
* **readme:** drop em dashes from agent team table ([c35a051](https://github.com/first-fluke/oh-my-agent/commit/c35a051ce40b0d845ccc2c5cbc519e073c05b807))

## [7.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.2.0...cli-v7.3.0) (2026-05-09)


### Features

* **docs:** add 'oma docs lint' for i18n style anti-patterns ([048804d](https://github.com/first-fluke/oh-my-agent/commit/048804d2210152c46dcf841ef64248f847686e81))
* **docs:** swap tinyld for eld and add wrong-language rule ([89855df](https://github.com/first-fluke/oh-my-agent/commit/89855dfbcd9ce38fc1008bef4ada45a84bccc632))
* **skills:** add oma-academic-writer for academic prose ([8369a4c](https://github.com/first-fluke/oh-my-agent/commit/8369a4cc6db6406c4537b8ec6c64b10c216041c8))


### Bug Fixes

* **docs:** normalize i18n-drift paths to POSIX on Windows ([5184bda](https://github.com/first-fluke/oh-my-agent/commit/5184bda30111c99566d849f5d79e2604a1f6be05))

## [7.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.1.1...cli-v7.2.0) (2026-05-09)


### Features

* **docs:** add 'oma docs i18n' for translation drift detection ([19c2efb](https://github.com/first-fluke/oh-my-agent/commit/19c2efb719cc38e600241f968490ab2d7c3738cd))
* **translator:** add Diff-Sync Mode to oma-translator skill ([6647b9a](https://github.com/first-fluke/oh-my-agent/commit/6647b9abcc53ca0492d6fca9cdecaa0f3c52d0bc))


### Bug Fixes

* **docs:** clean up unused import and any-typed test fixtures ([05cc267](https://github.com/first-fluke/oh-my-agent/commit/05cc2674fc85dae259fdb896017edbadab80e82b))

## [7.1.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.1.0...cli-v7.1.1) (2026-05-09)


### Bug Fixes

* **ci:** prevent sync-manifest race conditions with concurrency and retry ([dc03410](https://github.com/first-fluke/oh-my-agent/commit/dc03410e90775ebc23cf73d2dc23158ed3793a36))

## [7.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v7.0.0...cli-v7.1.0) (2026-05-09)


### Features

* **hooks:** add intent regex patterns and sanitize hardening ([f5800e1](https://github.com/first-fluke/oh-my-agent/commit/f5800e1e34493ead0b3dfb6aa594e2400623c57b))

## [7.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.20.0...cli-v7.0.0) (2026-05-09)


### ⚠ BREAKING CHANGES

* **cli:** remove oma export command

### Features

* **agents:** add docs-curator agent for orchestrated docs sync ([e5ffa5b](https://github.com/first-fluke/oh-my-agent/commit/e5ffa5b2d3a2a878a3ddb26c93b5e071e9c66849))
* **workflows:** add /docs workflow wrapping oma-docs ([5512629](https://github.com/first-fluke/oh-my-agent/commit/5512629ab66edc09dffab80d83fff16ed514e561))


### Bug Fixes

* **hooks:** normalize skill paths to POSIX form for Windows CI ([96a0044](https://github.com/first-fluke/oh-my-agent/commit/96a004436e6488b7e85b6af70ca591bf87d187e1))
* **link:** generate copilot workflow prompts on oma link ([10e3c88](https://github.com/first-fluke/oh-my-agent/commit/10e3c88041d856a9729b4c5f33eda6458184da92))


### Refactoring

* **cli:** remove oma export command ([f2cb7a7](https://github.com/first-fluke/oh-my-agent/commit/f2cb7a75d8b06009743b0422685a1e57de8c3b05))
* **hooks:** split types.ts into types-only + fs-utils + hook-output ([e3f48f1](https://github.com/first-fluke/oh-my-agent/commit/e3f48f1886896907a7d2bd5539d31d07fa9f0a5d))


### Documentation

* **claude:** regenerate CLAUDE.md rules table ([a7771db](https://github.com/first-fluke/oh-my-agent/commit/a7771dbe53c6a79316a8e2f7d7a9c465111f38ce))
* **readme:** sort CLI examples alphabetically and localize ([6a499b3](https://github.com/first-fluke/oh-my-agent/commit/6a499b324132b1e1bd0714fc32be7856d33ee28e))

## [6.20.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.19.0...cli-v6.20.0) (2026-05-09)


### Features

* **cli:** add model:check, model:probe, model:propose commands ([abd74fb](https://github.com/first-fluke/oh-my-agent/commit/abd74fbb2dc7974a2818094c522f65ad7e115837))
* **hooks:** resolve unknown slash commands via hidden skill lookup ([ef15f15](https://github.com/first-fluke/oh-my-agent/commit/ef15f15ab340d4b0909135b3a81048e3b8e447f3))


### Bug Fixes

* **cli:** use platform separator in isInIgnoredSet for Windows ([e4945b1](https://github.com/first-fluke/oh-my-agent/commit/e4945b1d22fbc14adcfea3590b6dc3ffef021585))
* **hooks:** inject SKILL.md for explicit Claude slash skills ([daaa41d](https://github.com/first-fluke/oh-my-agent/commit/daaa41d2b3027fd1cda498cc8a81aa3c90d81ea6))

## [6.19.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.18.0...cli-v6.19.0) (2026-05-08)


### Features

* **cursor:** promote cursor to first-class vendor ([12a3c3d](https://github.com/first-fluke/oh-my-agent/commit/12a3c3d823829cbfa901accbb8480864e34e0b58))

## [6.18.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.17.2...cli-v6.18.0) (2026-05-08)


### Features

* **install:** ensure docs/generated/ is gitignored after install ([37b9b67](https://github.com/first-fluke/oh-my-agent/commit/37b9b678d0f835176d12793705708851ec6e4091))
* **io:** add gitignore module and auto-ignore docs/generated ([f033332](https://github.com/first-fluke/oh-my-agent/commit/f033332b7c49fedb49189713fea5d1f462ed161f))

## [6.17.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.17.1...cli-v6.17.2) (2026-05-08)


### Bug Fixes

* **typecheck:** resolve @types/node v24/v25 conflict and strict test errors ([3ec0255](https://github.com/first-fluke/oh-my-agent/commit/3ec02552a1a588583b1c140e46733dfae16e7d4c))


### Refactoring

* **io:** split runtime-dispatch and add cursor vendor support ([5f83f79](https://github.com/first-fluke/oh-my-agent/commit/5f83f79658fbfb37d5ad61fb84d105a140ac07cc))

## [6.17.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.17.0...cli-v6.17.1) (2026-05-08)


### Bug Fixes

* **cli:** normalize Windows paths in docs resolver and self-update ([6345f36](https://github.com/first-fluke/oh-my-agent/commit/6345f36b6bc13fc1ba835c8fd159d0e7b9576a53))

## [6.17.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.16.2...cli-v6.17.0) (2026-05-08)


### Features

* **claude:** add skillListingBudgetFraction to recommended settings ([8fdf933](https://github.com/first-fluke/oh-my-agent/commit/8fdf9336714330d41ce571e91b22df35a8f4bf97))


### Bug Fixes

* **docs:** scope script refs to inline code and walk all ancestors ([01bd8ec](https://github.com/first-fluke/oh-my-agent/commit/01bd8ecbaa4d62630513c42b2a5a3e1dbd82d249))

## [6.16.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.16.1...cli-v6.16.2) (2026-05-08)


### Bug Fixes

* **docs:** reduce extractor false positives and add resolve fallback prefixes ([e863875](https://github.com/first-fluke/oh-my-agent/commit/e86387594a82674dfbd4ff4671ab80a6dcdb8623))

## [6.16.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.16.0...cli-v6.16.1) (2026-05-07)


### Documentation

* **readme:** rewrite oma-docs row with sibling-matched form across locales ([254aa80](https://github.com/first-fluke/oh-my-agent/commit/254aa80f38ff7b1799b3df8c1cbe7c8e9e697217))
* **skills/oma-translator:** add sibling-pattern check and mechanical-swap guard ([148e50a](https://github.com/first-fluke/oh-my-agent/commit/148e50a609dbadd4e91564cd0d607bd275ae3a07))

## [6.16.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.15.0...cli-v6.16.0) (2026-05-07)


### Features

* **docs:** introduce oma-docs verify and sync skill ([#326](https://github.com/first-fluke/oh-my-agent/issues/326)) ([dc18e83](https://github.com/first-fluke/oh-my-agent/commit/dc18e83f30a010812577bb83ff56b6990fb786b7))


### Bug Fixes

* **docs:** normalize path separator on Windows for generated/ exclusion ([b85575e](https://github.com/first-fluke/oh-my-agent/commit/b85575e5b68fe6e8d3665698dc7f62408a2bdbd2))


### Documentation

* **readme:** add oma-docs row to skill table in all locales ([7dea938](https://github.com/first-fluke/oh-my-agent/commit/7dea9388d3d1356a44b0cff223744729069a1a3a))

## [6.15.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.14.0...cli-v6.15.0) (2026-05-06)


### Features

* **oma-translator:** add tailing-negation rule and curly-quote check ([0697d6a](https://github.com/first-fluke/oh-my-agent/commit/0697d6a8e82c0aa856f8c17b5a7b97905a365e75))


### Refactoring

* **oma-frontend:** drop low-value resources, hoist stack files inline ([6ea9398](https://github.com/first-fluke/oh-my-agent/commit/6ea93988ddfbfb3f70a5d8b621a992b09fe6e88f))


### Documentation

* drop hardcoded skill count and stale subagent paragraph ([424824b](https://github.com/first-fluke/oh-my-agent/commit/424824b1502f7183e31b4de6d32ae84111d51726))

## [6.14.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.13.0...cli-v6.14.0) (2026-05-06)


### Features

* **benchmarks:** add multi-judge averaging for spec and visual axes ([c1c0f74](https://github.com/first-fluke/oh-my-agent/commit/c1c0f7472ec019c6b21510796e8a050f75433635))
* **skills/oma-frontend, benchmarks:** teach React 19 hook anti-patterns, refresh oma run ([91de585](https://github.com/first-fluke/oh-my-agent/commit/91de585943b96ee708272b93d4e2f8804030b343))

## [6.13.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.12.2...cli-v6.13.0) (2026-05-05)


### Features

* **skills:** strengthen oma-frontend + backend rules for benchmark gaps ([c384fd0](https://github.com/first-fluke/oh-my-agent/commit/c384fd0cf8d10af24ebeef49c723a9063bfe0f85))


### Bug Fixes

* **benchmarks:** build-report gallery row fuzzy match ([fcd67ed](https://github.com/first-fluke/oh-my-agent/commit/fcd67ed834d85b9bbdbffb2d89fc6e49699cbb8a))
* **skills/oma-frontend:** correct a11y anti-patterns in Card snippet ([a596060](https://github.com/first-fluke/oh-my-agent/commit/a59606075ef3bbc0dae57dfde196573bbfc3f0fe))


### Documentation

* **benchmarks:** frame oma's lint -5 as intentional design principle ([3512aae](https://github.com/first-fluke/oh-my-agent/commit/3512aae154942556b239818e2dfde51d062a36ca))
* **benchmarks:** re-capture oma + omc screenshots at consistent viewport ([fd0a74d](https://github.com/first-fluke/oh-my-agent/commit/fd0a74d11db604b928abd0f7f22b1c6a7faf0b67))

## [6.12.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.12.1...cli-v6.12.2) (2026-05-05)


### Bug Fixes

* **skills:** expand oma-frontend keyword triggers ([2dddddd](https://github.com/first-fluke/oh-my-agent/commit/2dddddd067ee047eebbd0233b805d356ce598eaa))


### Documentation

* **benchmarks:** update README to reflect oma rerun (88 -&gt; 75.5) ([11b50f1](https://github.com/first-fluke/oh-my-agent/commit/11b50f1058a42710c18e0b79b6b31bbb11f3f114))

## [6.12.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.12.0...cli-v6.12.1) (2026-05-05)


### Bug Fixes

* **install:** isolate test env from CI=true, mock missing copilot installer ([403f100](https://github.com/first-fluke/oh-my-agent/commit/403f100375a5205f38c347317f89b1674e373415))

## [6.12.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.11.0...cli-v6.12.0) (2026-05-05)


### Features

* **frontend:** mandate next@16+ and react@19+, ban next &lt; 16 ([cd96046](https://github.com/first-fluke/oh-my-agent/commit/cd9604644bbd456d37900775099f44df9ded94bc))


### Documentation

* **benchmarks:** add Korean translation README.ko.md ([182b69e](https://github.com/first-fluke/oh-my-agent/commit/182b69e3f8ec6c3e0a5824f5bbc3d23cbffabfce))

## [6.11.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.10.0...cli-v6.11.0) (2026-05-05)


### Features

* **benchmarks:** add 5-axis multiaxis scoring system ([26b0ad8](https://github.com/first-fluke/oh-my-agent/commit/26b0ad850cf751d439cae0a1273a0b6f0b683f8e))
* **frontend:** ban framer-motion, enforce motion/react ([2810724](https://github.com/first-fluke/oh-my-agent/commit/28107249f706fad8046de14fa99193d028bf5f6d))


### Bug Fixes

* **benchmarks:** macOS reproducibility + auto-score robustness + prompt move ([9439c0e](https://github.com/first-fluke/oh-my-agent/commit/9439c0eddec5ea36823505ce8b3e9e79d4e51b30))


### Refactoring

* **benchmarks:** move design.md from docs/ to benchmarks/ ([79c4b36](https://github.com/first-fluke/oh-my-agent/commit/79c4b36afdddab729b9d69234073a7640ccae7d0))


### Documentation

* **benchmarks:** add generated report, screenshots, and harness outputs ([3472c54](https://github.com/first-fluke/oh-my-agent/commit/3472c54bbb52bfc844a1df0bfbb9c7e1ebd36e89))

## [6.10.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.9.0...cli-v6.10.0) (2026-05-04)


### Features

* **cli:** generate .github/prompts wrappers for copilot vendor ([d9502ee](https://github.com/first-fluke/oh-my-agent/commit/d9502ee1504ca3d3d3a90c27b467e0b4b7ffec83))

## [6.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.8.0...cli-v6.9.0) (2026-05-04)


### Features

* **install:** add --yes flag for non-interactive install ([ff7ba68](https://github.com/first-fluke/oh-my-agent/commit/ff7ba683b60edd7b9526a1edaf623e00e7f4072d))

## [6.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.7.0...cli-v6.8.0) (2026-05-04)


### Features

* **models:** upgrade default models to gpt-5.5 and qwen3.6-plus ([bbcd072](https://github.com/first-fluke/oh-my-agent/commit/bbcd07273fd817083d8d86a7021b5efd7ef9c34f))

## [6.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.6.0...cli-v6.7.0) (2026-05-04)


### Features

* **codex:** force-enable goals and child_agents_md features ([cee3377](https://github.com/first-fluke/oh-my-agent/commit/cee3377cdaea2d47b161e650e3057a6cd26876ec))

## [6.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.5.7...cli-v6.6.0) (2026-05-04)


### Features

* **ralph:** re-verify all criteria each iteration with regression detection ([c6fd680](https://github.com/first-fluke/oh-my-agent/commit/c6fd680667c9fe47bee20b66cafbb93d35644b1a))

## [6.5.7](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.5.6...cli-v6.5.7) (2026-05-03)


### Documentation

* **readme:** drop knows sidecar mention from oma-scholar row ([f287bf0](https://github.com/first-fluke/oh-my-agent/commit/f287bf0561cab12edd7c58da4a675e60f1925daa))

## [6.5.6](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.5.5...cli-v6.5.6) (2026-05-03)


### Documentation

* **oma-frontend:** wire DESIGN.md as visual source of truth ([671dc60](https://github.com/first-fluke/oh-my-agent/commit/671dc6017a97ab74e3ffacc7bcc29ea3c04c6935))

## [6.5.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.5.4...cli-v6.5.5) (2026-04-30)


### Documentation

* **readme:** add oma-scholar to agent table ([45225f3](https://github.com/first-fluke/oh-my-agent/commit/45225f30cc9cc7e96aa2fd4da7066f39d0c02c5f))

## [6.5.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.5.3...cli-v6.5.4) (2026-04-30)


### Bug Fixes

* **model-registry:** drop fake api_only fixture and startup warn ([7ee7caf](https://github.com/first-fluke/oh-my-agent/commit/7ee7caf355507691ee3666136a65fde3db250ad2))

## [6.5.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.5.2...cli-v6.5.3) (2026-04-30)


### Documentation

* collapse APM install section into accordion across all locales ([cfb7e1f](https://github.com/first-fluke/oh-my-agent/commit/cfb7e1f833b9c4cc0da603d0383330576ffeca50))

## [6.5.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.5.1...cli-v6.5.2) (2026-04-30)


### Bug Fixes

* **oma-frontend:** enforce Next.js 16 proxy.ts and ban middleware.ts ([39d2a54](https://github.com/first-fluke/oh-my-agent/commit/39d2a54a9f94b23c5aafc335ff4af3327c99e9cb))

## [6.5.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.5.0...cli-v6.5.1) (2026-04-30)


### Refactoring

* **workflows:** merge /exec-plan into /plan with structured docs/plans/ layout ([e634da3](https://github.com/first-fluke/oh-my-agent/commit/e634da3b8d55bd7d5f4815b2a4742f9d8561f929))

## [6.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.4.0...cli-v6.5.0) (2026-04-30)


### Features

* **skills:** apply SSL framework and add oma-skill-creator ([18275f6](https://github.com/first-fluke/oh-my-agent/commit/18275f63f452cd90b2262c6d2614bb40e758a94e))


### Documentation

* **readme:** add localized references section with APA 7 citation ([ffb7aed](https://github.com/first-fluke/oh-my-agent/commit/ffb7aed1ed735771debb8a734ebce6693a00e9eb))

## [6.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.3.1...cli-v6.4.0) (2026-04-28)


### Features

* add Windows support with PowerShell installer and link fallbacks ([#309](https://github.com/first-fluke/oh-my-agent/issues/309)) ([31a72b6](https://github.com/first-fluke/oh-my-agent/commit/31a72b63417efed508d98a64792856b174874f41))

## [6.3.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.3.0...cli-v6.3.1) (2026-04-27)


### Bug Fixes

* **install,doctor:** bootstrap oma-config.yaml + fix doctor missing-skill repair ([#307](https://github.com/first-fluke/oh-my-agent/issues/307)) ([f916ec6](https://github.com/first-fluke/oh-my-agent/commit/f916ec6f7aca82e1e9a1fba0f5731ea80bd3b6c5))

## [6.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.2.2...cli-v6.3.0) (2026-04-27)


### Features

* **install:** add Hermes Agent skill export with HOME consent gate ([#305](https://github.com/first-fluke/oh-my-agent/issues/305)) ([6159cc6](https://github.com/first-fluke/oh-my-agent/commit/6159cc600d6ec3413766576f5c02ddec814b149b))

## [6.2.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.2.1...cli-v6.2.2) (2026-04-26)


### Documentation

* remove exec-plan and stack-set from slash command table ([85cf5f5](https://github.com/first-fluke/oh-my-agent/commit/85cf5f578455dcdc9dfb6b5e96ba48626167e501))

## [6.2.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.2.0...cli-v6.2.1) (2026-04-26)


### Documentation

* remove /tools and /pdf entries from README ([228fea9](https://github.com/first-fluke/oh-my-agent/commit/228fea900a44402c78468562c5c2743dfff1911c))

## [6.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.1.0...cli-v6.2.0) (2026-04-25)


### Features

* **scholar:** add oma scholar command and skill for paper sidecars ([6149a5a](https://github.com/first-fluke/oh-my-agent/commit/6149a5aa9768713c82ec071c738ea2581ec766a4))

## [6.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.0.1...cli-v6.1.0) (2026-04-25)


### Features

* **registry:** actionable error for unknown model slugs ([6467f0e](https://github.com/first-fluke/oh-my-agent/commit/6467f0eeac150b6e1e53deb6517ffff372e17e54))

## [6.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v6.0.0...cli-v6.0.1) (2026-04-25)


### Bug Fixes

* **config:** migrate source repo oma-config.yaml to model_preset schema ([babec96](https://github.com/first-fluke/oh-my-agent/commit/babec968a2ef81cfbed52244fa954e7df35fab09))


### Documentation

* **config:** cite OpenRouter slug format and CLI-only filter ([049577f](https://github.com/first-fluke/oh-my-agent/commit/049577f08db20586eab2ac34be4dcdcd48266af5))
* **config:** move resolution-order comment below the keys it describes ([c90a33a](https://github.com/first-fluke/oh-my-agent/commit/c90a33a0bfb302842acf9d3f42f7000d541bf8d6))

## [6.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.20.2...cli-v6.0.0) (2026-04-25)


### ⚠ BREAKING CHANGES

* **config:** agent_cli_mapping removed, replaced by model_preset + agents in .agents/oma-config.yaml. .agents/config/defaults.yaml and .agents/config/models.yaml no longer exist (built-in presets ship in the CLI package; user models inline in oma-config.yaml). The --update-defaults flag is removed. Migration 008 auto-converts legacy projects on oma install / oma update.

### Features

* **config:** consolidate to model_preset single-file config ([294b8df](https://github.com/first-fluke/oh-my-agent/commit/294b8df23b1dc3b9407f64041d0d421aa1caec5a))

## [5.20.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.20.1...cli-v5.20.2) (2026-04-24)


### Bug Fixes

* **image:** terminate codex exec args with -- before instruction ([#293](https://github.com/first-fluke/oh-my-agent/issues/293)) ([85252cf](https://github.com/first-fluke/oh-my-agent/commit/85252cfd094ba5a90045392a6b2341a2813857e8))

## [5.20.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.20.0...cli-v5.20.1) (2026-04-24)


### Documentation

* **image:** mandate auto-forward of attached references ([072c555](https://github.com/first-fluke/oh-my-agent/commit/072c5550271acad040ada71b6845d432a278dd39))
* **image:** require agents to auto-forward attached references ([a9ee1fc](https://github.com/first-fluke/oh-my-agent/commit/a9ee1fce3d210ff63fe1ad6516f80829dde1df65))

## [5.20.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.19.0...cli-v5.20.0) (2026-04-24)


### Features

* **image:** add --reference flag with sanitized unique filenames ([0f0031b](https://github.com/first-fluke/oh-my-agent/commit/0f0031b4ed69e4fce9e972895f2b9359f5a7d4e6))


### Bug Fixes

* **image:** align reference-error UX and Gemini doc with CLI-first concept ([2fe8cb5](https://github.com/first-fluke/oh-my-agent/commit/2fe8cb56fcd043625bec48f86b41bf177e36e42c))


### Documentation

* **image:** fix swapped exit-code labels in auto-mode reference comment ([4f2b5a2](https://github.com/first-fluke/oh-my-agent/commit/4f2b5a2ae886262b31a0a424ace5e51219c8c8e2))

## [5.19.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.18.2...cli-v5.19.0) (2026-04-24)


### Features

* **cli:** mirror workflows into .codex/skills for Codex $ invocation ([03cf790](https://github.com/first-fluke/oh-my-agent/commit/03cf7900276539368771282ba12f8afa2b9e15f2))

## [5.18.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.18.1...cli-v5.18.2) (2026-04-24)


### Bug Fixes

* **typecheck,biome:** resolve pre-existing errors ([9948947](https://github.com/first-fluke/oh-my-agent/commit/99489478debdc274decf04102fddea0b5ee0d24e))

## [5.18.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.18.0...cli-v5.18.1) (2026-04-24)


### Refactoring

* **apm:** use plugin.json custom paths, remove .apm mirror ([e943ed4](https://github.com/first-fluke/oh-my-agent/commit/e943ed49579a3be3dc6c36838d9999abbb01237d))


### Documentation

* **readme:** correct APM install scope (hook ships, rules/workflows don't) ([15d30cb](https://github.com/first-fluke/oh-my-agent/commit/15d30cb2248a9f2eb9dd3ebe954d5d4bdec9b344))

## [5.18.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.17.0...cli-v5.18.0) (2026-04-24)


### Features

* **apm:** add Microsoft APM package distribution ([672717c](https://github.com/first-fluke/oh-my-agent/commit/672717cc1233e318a2069627fa385e5a3efd022a))


### Refactoring

* **config:** drop legacy user-preferences.yaml read paths ([305fc4e](https://github.com/first-fluke/oh-my-agent/commit/305fc4e6e5c7719291989a67b84e89b4a68ee432))
* **config:** remove unused effort_matrix block from defaults.yaml ([76f0ef4](https://github.com/first-fluke/oh-my-agent/commit/76f0ef40ccb2e8b9aa592e352171289e0c8cef41))

## [5.17.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.16.0...cli-v5.17.0) (2026-04-24)


### Features

* **cli:** add oma image command with codex and pollinations providers ([a05cb19](https://github.com/first-fluke/oh-my-agent/commit/a05cb1969f38c6db67f90fb4717ee891a0115386))
* **hooks:** register oma-image keyword triggers ([312cb9c](https://github.com/first-fluke/oh-my-agent/commit/312cb9c9ef99240b8c74689c83e803efbb61e296))
* **skill:** add oma-image skill with clarification protocol ([7616bc6](https://github.com/first-fluke/oh-my-agent/commit/7616bc61e548007b4b3f32aa49fe47097ca5469d))


### Bug Fixes

* address code review on PR [#270](https://github.com/first-fluke/oh-my-agent/issues/270) ([a9d22d5](https://github.com/first-fluke/oh-my-agent/commit/a9d22d5d265027ddc5c879f4cd823bee7c1a130a))
* **doctor:** walk parent dirs when discovering .agents config ([6aae72f](https://github.com/first-fluke/oh-my-agent/commit/6aae72f5d910b1ee91115813537c8bb7cb805b37))
* **io:** honor oma-config.yaml for per-agent dispatch and quota cap ([bbe96b3](https://github.com/first-fluke/oh-my-agent/commit/bbe96b3dd5afdcc16f6f69055874aa54f97afd98))
* **io:** honor oma-config.yaml in resolveAgentPlan and loadQuotaCap ([15ea4d9](https://github.com/first-fluke/oh-my-agent/commit/15ea4d9305f8b6c7b386c291d17ab6fa327326c4))


### Documentation

* drop RARDO codename, fix slug bugs, consolidate oma-config.yaml references ([ef6630e](https://github.com/first-fluke/oh-my-agent/commit/ef6630ef13f4ce470e3db41cd6f0085ab881f02e))
* **readme:** add oma-image row to skill table in all locales ([90de0f4](https://github.com/first-fluke/oh-my-agent/commit/90de0f4deaee4cd51a440d6ad1877d016c950761))
* **skill/oma-image:** link prompt galleries and clean stale docs ([0f0ad16](https://github.com/first-fluke/oh-my-agent/commit/0f0ad16451edc42dca408cadb7f3625c17e7ebc2))

## [5.16.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.15.0...cli-v5.16.0) (2026-04-23)


### Features

* **agent:** wire T11 findings, T12 difficulty, T15 quota into spawn path ([aff6788](https://github.com/first-fluke/oh-my-agent/commit/aff678839b09cb349b713f1eeac6c11d9d78b3b3))
* **composer:** skip CHARTER_CHECK for Simple tasks ([4798b5e](https://github.com/first-fluke/oh-my-agent/commit/4798b5e168c7747b3c084241176f05d9a01dafda))
* **config:** support dual-format agent_cli_mapping ([6c51ea5](https://github.com/first-fluke/oh-my-agent/commit/6c51ea5f6a3675a726f2c39b29f92fb95f099fd8))
* **defaults:** add Profile B baked-in agent defaults ([fb3da52](https://github.com/first-fluke/oh-my-agent/commit/fb3da52d37731b2dfdd64145442f7917b4b3fdc4))
* **defaults:** add qwen-only runtime profile ([44d3034](https://github.com/first-fluke/oh-my-agent/commit/44d3034214747a5a22de72f0d9fd632b88ce8000))
* **dispatch:** add qwen runtime with forced external fallback ([8782b02](https://github.com/first-fluke/oh-my-agent/commit/8782b02dbbd0fa934202d3eb13d115c91ddcd742))
* **dispatch:** add resolveAgentPlan for per-agent model and effort ([f0b4549](https://github.com/first-fluke/oh-my-agent/commit/f0b454942f3680429dfb3daeb4bbf2ca2174471d))
* **dispatch:** wire resolveAgentPlan into planDispatch spawn path ([c92fd99](https://github.com/first-fluke/oh-my-agent/commit/c92fd991bba5ac9d147e22683e1037fede865793))
* **doctor:** add --profile flag with auth matrix ([031e234](https://github.com/first-fluke/oh-my-agent/commit/031e234839ecfd4c026e46a0039dbfb361bf0915))
* **install:** version-gated defaults.yaml upgrades ([94299e6](https://github.com/first-fluke/oh-my-agent/commit/94299e62055d61aff33fda4e5a8e0de8883af4bf))
* **io:** add session quota cap accounting ([efa7aaf](https://github.com/first-fluke/oh-my-agent/commit/efa7aaf4e8d03ce124c9d665c102c0baa0245709))
* **io:** add shared findings cache (L3) ([ade8dac](https://github.com/first-fluke/oh-my-agent/commit/ade8dac91e17f7e9de45b56bef630fcd746d9dd2))
* **platform:** add difficulty-adaptive context loader ([efe2bf8](https://github.com/first-fluke/oh-my-agent/commit/efe2bf8838d9554fcc22a30f87cb7cbc87f196d8))
* P0 — Registry + Config + Dispatch + Doctor ([4f89b8a](https://github.com/first-fluke/oh-my-agent/commit/4f89b8a90b8a338f6972e8c3416f0a6820498e19))
* **registry:** add model registry with 12 verified slugs ([16840c2](https://github.com/first-fluke/oh-my-agent/commit/16840c2de8e6fcee41975070bd5ed70358dbbb53))
* **registry:** support user models.yaml override ([b751955](https://github.com/first-fluke/oh-my-agent/commit/b7519551695fd0f5814aca2c0f817365478fac7e))
* **resolve:** honor legacy vendor override via runtime_profiles ([ea14658](https://github.com/first-fluke/oh-my-agent/commit/ea14658ba02a39827a7d8f55e753a5f3e7896fae))
* **workflows:** add cost-cap termination to Review Loop ([82d5f8b](https://github.com/first-fluke/oh-my-agent/commit/82d5f8bfb84353265a05d1e92bb46abfdee9b264))


### Bug Fixes

* **agent:** import session-cost helpers into spawn-status ([c54d087](https://github.com/first-fluke/oh-my-agent/commit/c54d08748383780244b657e12acb8d0bdbd5abec))
* **composer:** sanitize frontmatter per-vendor to stop R14 effort leak ([cb1d729](https://github.com/first-fluke/oh-my-agent/commit/cb1d7299879cca5b24434dcd9ffdf444a7401872))
* **doctor:** resolve model slug from defaults when user-pref is legacy ([08454ae](https://github.com/first-fluke/oh-my-agent/commit/08454ae72b6935555e0934c1100dd480b84f03bb))
* **hooks:** guard keyword-detector against retrigger loops (R17) ([ad01209](https://github.com/first-fluke/oh-my-agent/commit/ad012090029684c5a1a9a69142798ff88e15e3a4))
* **install:** remove dangling symlinks during oma install ([31f1525](https://github.com/first-fluke/oh-my-agent/commit/31f1525f4b11aa2b6e52035500577a376bf46054))
* **io:** validate sessionId to prevent path traversal ([6f5369e](https://github.com/first-fluke/oh-my-agent/commit/6f5369eda2b1a05619a59d117f5bcac855474283))
* **qwen:** detect deprecated OAuth sessions and print migration guide ([fe399f7](https://github.com/first-fluke/oh-my-agent/commit/fe399f7442b10d7d55ee91538f54c7050d0430c8))
* **variants:** correct gemini modelDefault to gemini-3-flash ([b1f276f](https://github.com/first-fluke/oh-my-agent/commit/b1f276f1d9230f2fa14dc337ebf2d90cb2d9b627))
* **vendors:** harden qwen OAuth detection and codex effort typing ([5f81a98](https://github.com/first-fluke/oh-my-agent/commit/5f81a9822d7a07ad0f4543b3a5fdbc95e7dcf9bf))


### Documentation

* **cli:** sync README Per-Agent Models section ([be3c51b](https://github.com/first-fluke/oh-my-agent/commit/be3c51bdea4756fc0a80418c5715922990d348f5))
* reference per-agent models from root README and docs/* ([7760f59](https://github.com/first-fluke/oh-my-agent/commit/7760f592b079207c79459958fb1d9359bcbcb6ab))

## [5.15.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.14.3...cli-v5.15.0) (2026-04-23)


### Features

* **backend:** route oma verify backend through stack.yaml manifest ([453873a](https://github.com/first-fluke/oh-my-agent/commit/453873a8451fb33450259178c8826ef467c960a9))


### Bug Fixes

* **cli:** escape inner quote in checkSqlInjection grep pattern ([#265](https://github.com/first-fluke/oh-my-agent/issues/265)) ([20938c6](https://github.com/first-fluke/oh-my-agent/commit/20938c64915ac533440cc6f8393e392f332abc97))


### Documentation

* **cli:** sync README skill table (auto) ([7507489](https://github.com/first-fluke/oh-my-agent/commit/75074899ae21b228bc13cf08f5f00b8b0271eb96))

## [5.14.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.14.2...cli-v5.14.3) (2026-04-22)


### Documentation

* reflect oma-observability + 5 missing agents and fix counts ([67e9da0](https://github.com/first-fluke/oh-my-agent/commit/67e9da03000a84636872a88c5315e33361941442))

## [5.14.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.14.1...cli-v5.14.2) (2026-04-21)


### Documentation

* **readme:** add oma-observability to agent team table ([64e478d](https://github.com/first-fluke/oh-my-agent/commit/64e478dfc6a71b1f3abc034342c370458e2ea0ea))

## [5.14.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.14.0...cli-v5.14.1) (2026-04-21)


### Refactoring

* **oma-observability:** remove process-theater metadata ([d37891a](https://github.com/first-fluke/oh-my-agent/commit/d37891ab11ed7eba2cec1aac7f3f6b992adfc2ae))

## [5.14.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.13.0...cli-v5.14.0) (2026-04-21)


### Features

* **cli:** register Serena MCP for Codex and Qwen runtimes ([688e06a](https://github.com/first-fluke/oh-my-agent/commit/688e06abab474f32bc17076ca8e6bf4a14344b8d))
* **skills:** add oma-observability skill (33 files / 10.8k lines) ([add31cc](https://github.com/first-fluke/oh-my-agent/commit/add31cc124a13ab23760c5a1c65a73bd8f96f5d4))


### Refactoring

* **cli:** add @cli/* path alias and slice boundary tooling ([9c796bc](https://github.com/first-fluke/oh-my-agent/commit/9c796bc48b4136e0cbc4609b15d72a5a4a77ebb8))
* **cli:** colocate slice tests with implementation ([10b7a10](https://github.com/first-fluke/oh-my-agent/commit/10b7a109767e7fcebd796ffc7cc99adc95de019c))
* **cli:** extract per-vendor adapters into cli/vendors/ ([c14d0cb](https://github.com/first-fluke/oh-my-agent/commit/c14d0cbf262ea12519f35e366e7b0dbe4e12ba57))
* **cli:** move SSOT installer into cli/platform/ ([2869a26](https://github.com/first-fluke/oh-my-agent/commit/2869a264116a39421d79c9253856c4d58367e1b7))
* **cli:** slice all remaining commands + remove lib/ ([52b0ac5](https://github.com/first-fluke/oh-my-agent/commit/52b0ac5895aaa287f74fcfef9bdfc484b298da7c))
* **cli:** slice commands/bridge into {command,bridge} ([045dac7](https://github.com/first-fluke/oh-my-agent/commit/045dac749e6a89c2d9377ff432e93170e84c678b))
* **cli:** slice commands/doctor into {command,doctor,ui} ([59f7f1c](https://github.com/first-fluke/oh-my-agent/commit/59f7f1c7e68dab51f72e3fd4e6c50f85c715914e))
* **cli:** slice commands/install into {command,install} ([b26e6cf](https://github.com/first-fluke/oh-my-agent/commit/b26e6cfdc21d36760b30063b40f6b552091be256))
* **cli:** slice commands/update into {command,update} ([db513e4](https://github.com/first-fluke/oh-my-agent/commit/db513e4daf98c1aee16d4031167aaffffd329b5b))
* **cli:** slice commands/verify into {command,verify,ui} ([764bf16](https://github.com/first-fluke/oh-my-agent/commit/764bf1661d3fccc115790b6d8f7f5ce3c96349dd))
* **cli:** split external I/O and presentation into io/ + cli-kit/ ([84a96fb](https://github.com/first-fluke/oh-my-agent/commit/84a96fb9eeb10fcc1984f5f2771848da590caef9))
* **cli:** update ARCHITECTURE.md with final layout ([654e7ed](https://github.com/first-fluke/oh-my-agent/commit/654e7ed8f22113c22d7d22f54a86c044318b9991))

## [5.13.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.12.0...cli-v5.13.0) (2026-04-19)


### Features

* **cli:** add oma search with auto-escalating fetch pipeline ([a84b24f](https://github.com/first-fluke/oh-my-agent/commit/a84b24fb8f86b57dcb50dfb2c31a952036a79dad))
* **hooks:** add oma-hwp triggers to skill injector ([1b2939e](https://github.com/first-fluke/oh-my-agent/commit/1b2939ed1980a46ba2f0f3c6d12624e874730ed6))


### Bug Fixes

* **cli:** write bare bun in hook commands to prevent per-machine churn ([d22aafc](https://github.com/first-fluke/oh-my-agent/commit/d22aafcdb92935308bef34ed2da5e86f6479f6b5))


### Refactoring

* **cli:** clarify self-update notices as "global oh-my-agent" ([624ae95](https://github.com/first-fluke/oh-my-agent/commit/624ae95ff75dbfd5cc98ca37f65a9925216cb6e4))


### Documentation

* add oma-hwp entry to agent tables in all READMEs ([2938942](https://github.com/first-fluke/oh-my-agent/commit/2938942437bfb75c776b7ca4c8330523e1c5f9d3))

## [5.12.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.11.0...cli-v5.12.0) (2026-04-18)


### Features

* **skills:** add oma-hwp skill for HWP/HWPX to Markdown ([e9cabd3](https://github.com/first-fluke/oh-my-agent/commit/e9cabd3fbb9e609836113403c918471781ed3185))
* **skills:** flatten kordoc HTML tables to GFM in oma-hwp ([48fa0d3](https://github.com/first-fluke/oh-my-agent/commit/48fa0d3001e47afc6d536173edbc6f9e89e936c2))
* **skills:** strip Private Use Area glyphs in oma-hwp post-process ([507df19](https://github.com/first-fluke/oh-my-agent/commit/507df19e82fbf90990d0e7bfca4745e61e90f4b2))

## [5.11.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.10.0...cli-v5.11.0) (2026-04-18)


### Features

* **translator:** enforce em dash and formatting rules via blocking verification gate ([4690dad](https://github.com/first-fluke/oh-my-agent/commit/4690dadd8a1d2c9e7c7718f73c1ce0f16452b72b))


### Bug Fixes

* **skills:** correct shared-core relative paths ([24a21ce](https://github.com/first-fluke/oh-my-agent/commit/24a21ce432e5b89128ab4e9336bc24e4a509591d))


### Refactoring

* **skills:** expand tf-infra Step 0 with decision cues ([6fc161d](https://github.com/first-fluke/oh-my-agent/commit/6fc161d8fe910a1c2ecb13282a4b3f30c4dcbc33))
* **skills:** slim oma-frontend and drop vendor-specific refs ([4cdcca1](https://github.com/first-fluke/oh-my-agent/commit/4cdcca14db735828a52d3efece7eb1d989117e09))


### Documentation

* **readme:** sync locales with English source and polish CJK translations ([427d6ab](https://github.com/first-fluke/oh-my-agent/commit/427d6ab4d29af6aeddf5bdafc31787831cb3414d))

## [5.10.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.9.0...cli-v5.10.0) (2026-04-18)


### Features

* **cli:** auto-update CLI when outdated, opt-out via config ([a8ae5c9](https://github.com/first-fluke/oh-my-agent/commit/a8ae5c9e71ffd8411f0bf8637f3d4fa52a29367d))

## [5.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.8.0...cli-v5.9.0) (2026-04-17)


### Features

* **hooks:** auto-inject skills via trigger matching ([1dd9cd0](https://github.com/first-fluke/oh-my-agent/commit/1dd9cd08eabceb2f41a5091a1c56cc2d73195654))

## [5.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.7.0...cli-v5.8.0) (2026-04-16)


### Features

* **mobile:** add Maestro as E2E testing tool ([e58dfa4](https://github.com/first-fluke/oh-my-agent/commit/e58dfa4c1a058d250901f4d02fd95faf0b7b95b8))

## [5.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.6.1...cli-v5.7.0) (2026-04-16)


### Features

* **mcp:** add Context7 MCP server and docs-search tool group ([5ab861b](https://github.com/first-fluke/oh-my-agent/commit/5ab861bc73996708fafdb117c54fa6ee5703f067))
* **skills:** add oma-search skill — intent-based search router with trust scoring ([17a7aa6](https://github.com/first-fluke/oh-my-agent/commit/17a7aa6bdc4e9497fa975cba3d7944476ab7c32d))

## [5.6.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.6.0...cli-v5.6.1) (2026-04-16)


### Refactoring

* **web:** migrate from Next.js to Docusaurus 3 ([cbabcbe](https://github.com/first-fluke/oh-my-agent/commit/cbabcbe71af1e136ec90f2032ed932d96ead7b03))

## [5.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.5.0...cli-v5.6.0) (2026-04-16)


### Features

* **cli:** add ENABLE_PROMPT_CACHING_1H to recommended settings ([89eab33](https://github.com/first-fluke/oh-my-agent/commit/89eab33e3a56708ba588440038069f0f149163b5))

## [5.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.4.4...cli-v5.5.0) (2026-04-16)


### Features

* **cli:** add effortLevel and CLAUDE_CODE_DISABLE_ADAPTIVE_THINKING settings ([b1ecccf](https://github.com/first-fluke/oh-my-agent/commit/b1ecccf1be80a5ceb816de280bfbb348a353558a))
* **cli:** add git instructions disable and skip dangerous mode prompt settings ([c508e16](https://github.com/first-fluke/oh-my-agent/commit/c508e16fa326981551560f2d0d2c7338050fd36e))

## [5.4.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.4.3...cli-v5.4.4) (2026-04-14)


### Bug Fixes

* **hooks:** write Stop hook reason to stderr before exit 2 ([6b67490](https://github.com/first-fluke/oh-my-agent/commit/6b674903ba290eb1b5f2168952b0f32b62d5cb00))

## [5.4.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.4.2...cli-v5.4.3) (2026-04-14)


### Bug Fixes

* **cli:** add tarball download fallbacks ([9f2c930](https://github.com/first-fluke/oh-my-agent/commit/9f2c930d0dbfc2dbe6ce3c0aa210ade43863b57a))


### Refactoring

* **cli:** split large modules and harden hooks ([fe930f1](https://github.com/first-fluke/oh-my-agent/commit/fe930f1a9a01dda53a022dd642480b19f726ef1e))

## [5.4.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.4.1...cli-v5.4.2) (2026-04-14)


### Bug Fixes

* **cli:** resolve all type errors and lint warnings ([7a0339b](https://github.com/first-fluke/oh-my-agent/commit/7a0339b2c7c5acec3160f4f726b024a182969b77))

## [5.4.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.4.0...cli-v5.4.1) (2026-04-14)


### Bug Fixes

* **cli:** use axios with IPv4-only https agent to fix fetch timeout on Node.js v24 ([c710bbe](https://github.com/first-fluke/oh-my-agent/commit/c710bbe146f3d369b8f2eac7cd18987f6f0be639))

## [5.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.3.0...cli-v5.4.0) (2026-04-14)


### Features

* **cli:** add Codex native agent generation and same-vendor dispatch ([8e97673](https://github.com/first-fluke/oh-my-agent/commit/8e97673fc739153f8f6eb6e50f25825b1d2cd0d6))
* **cli:** add native runtime dispatch ([e1b0efd](https://github.com/first-fluke/oh-my-agent/commit/e1b0efd0bc933dce524e45b9e03f99ca246c8c50))
* **cli:** add native runtime dispatch ([e758aa9](https://github.com/first-fluke/oh-my-agent/commit/e758aa9d5068250b1a662b3ccfd194e7ad842778))

## [5.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.2.2...cli-v5.3.0) (2026-04-14)


### Features

* **cli:** support role-based agent dispatch ([d575d08](https://github.com/first-fluke/oh-my-agent/commit/d575d08718b6c02a18c635104c2222d96e504723))
* **docs:** add oma-recap entry to multilingual README files ([404cfb4](https://github.com/first-fluke/oh-my-agent/commit/404cfb4afd85cd4e93f203c37ae72c2b332b840a))


### Bug Fixes

* **cli:** restore skills facade exports ([a9fc4bc](https://github.com/first-fluke/oh-my-agent/commit/a9fc4bc7556e8f10499a817fd8f8e4b32d3fa62f))

## [5.2.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.2.1...cli-v5.2.2) (2026-04-13)


### Bug Fixes

* **hooks:** skip missing test filter script ([90f52ba](https://github.com/first-fluke/oh-my-agent/commit/90f52ba39fdd70e1b1b4155765f85565ec741869))
* **update:** harden codex hook reconciliation ([71e7793](https://github.com/first-fluke/oh-my-agent/commit/71e77934bae241db8e97811073b19556b9cf79b3))

## [5.2.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.2.0...cli-v5.2.1) (2026-04-13)


### Bug Fixes

* **cli:** register oma-recap in package.json skills list ([d2c804a](https://github.com/first-fluke/oh-my-agent/commit/d2c804ab41bd5da9d8fc531502b30feec913ecd1))

## [5.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.1.0...cli-v5.2.0) (2026-04-13)


### Features

* **cli:** add AI response context to recap parsers ([c249871](https://github.com/first-fluke/oh-my-agent/commit/c24987181652fb8548c0cf764551279232c9a5ba))
* **cli:** add interactive D3.js graph visualization for summary ([0d883fb](https://github.com/first-fluke/oh-my-agent/commit/0d883fb3f94226280f255f20a10ad89301b61233))
* **cli:** add summary command for multi-tool conversation history analysis ([26fd8d7](https://github.com/first-fluke/oh-my-agent/commit/26fd8d7640ebf0d8be0a724ff377c98a62dbed27))
* **cli:** add tool filter, prompt panel, and activity heatmap to summary graph ([9b2131f](https://github.com/first-fluke/oh-my-agent/commit/9b2131fee50d80ab142ca92cdc4d243778f35c44))
* **cli:** render summary graph nodes as pie charts showing tool distribution ([0c7cd84](https://github.com/first-fluke/oh-my-agent/commit/0c7cd84f0c2421065ac1bc6921202d9ca84b7897))
* **skill:** add multi-day date-driven format to oma-recap ([783e974](https://github.com/first-fluke/oh-my-agent/commit/783e974fd739cf28790098bb56a27b422216d555))


### Bug Fixes

* **cli:** improve Claude and Codex response matching in recap parsers ([cbd4b88](https://github.com/first-fluke/oh-my-agent/commit/cbd4b88b3a200b4d818245305e05f63d32c85436))
* **cli:** replace hardcoded green heatmap with tool-colored stacked bars ([bcca81f](https://github.com/first-fluke/oh-my-agent/commit/bcca81fbfb5ff335f5701985351bac0380a08fbd))
* **cli:** resolve (unknown) project names in codex and gemini parsers ([3c5b190](https://github.com/first-fluke/oh-my-agent/commit/3c5b19004190c6512f3e768df3c80e2c936707eb))
* **skill:** add natural language date resolution step to oma-summary ([5bcb621](https://github.com/first-fluke/oh-my-agent/commit/5bcb62161de5099a1257fdc2d91cc823f10d0311))
* **skill:** make date resolution language-agnostic in oma-summary ([2e23875](https://github.com/first-fluke/oh-my-agent/commit/2e238756b29d11e15fe272dc53e302087475934d))
* **skill:** remove internal metrics from recap project headers ([3e80b59](https://github.com/first-fluke/oh-my-agent/commit/3e80b597dc24f64fcff6b794574587bc8c5d5e69))


### Refactoring

* **cli:** migrate dashboard pages to Tailwind CSS and fix filter toggle bug ([77dfe0e](https://github.com/first-fluke/oh-my-agent/commit/77dfe0e7ace2538b0a20e225fc601318030e4678))
* **cli:** rename summary to recap across entire feature ([ad7d6ef](https://github.com/first-fluke/oh-my-agent/commit/ad7d6ef14258ed8e477294bb6ee89c35ee6254bf))
* **skill:** rewrite oma-summary SKILL.md in English with TL;DR and result saving ([f0a3b73](https://github.com/first-fluke/oh-my-agent/commit/f0a3b732e2e1f32c36045f3e2f960283ea95cda1))
* **skill:** unify multi-day recap to project-driven format ([f5e9ca7](https://github.com/first-fluke/oh-my-agent/commit/f5e9ca7742baaf5d2a35802b076af51f4185b948))

## [5.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v5.0.0...cli-v5.1.0) (2026-04-13)


### Features

* **cli:** add link command ([93215cd](https://github.com/first-fluke/oh-my-agent/commit/93215cd54a5f671e22fd691db9586d473db8effc))


### Bug Fixes

* **cli:** unset deprecated claude prompt caching ([326e312](https://github.com/first-fluke/oh-my-agent/commit/326e312e4afff46f11245ed96d411c47f7dcd792))

## [5.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.31.0...cli-v5.0.0) (2026-04-12)


### ⚠ BREAKING CHANGES

* **cli:** oma usage:anti is removed. auth:status JSON omits antigravity.

### Refactoring

* **cli:** remove usage:anti and Antigravity quota bridge ([d32403c](https://github.com/first-fluke/oh-my-agent/commit/d32403c4636640c4841a77ecad3cb3e8e995a509))

## [4.31.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.30.2...cli-v4.31.0) (2026-04-12)


### Features

* **cli:** enhance Gemini CLI compatibility and hooks normalization ([059873e](https://github.com/first-fluke/oh-my-agent/commit/059873e820a5a4cbbf84e8a482a003db6d7db4bf))
* **cli:** symlink Cursor MCP config to .agents/mcp.json on install/update ([c88d855](https://github.com/first-fluke/oh-my-agent/commit/c88d855f25d701c41d2fc4313ed8e9347744400a))


### Documentation

* align Thai README workflow step numbers with English ([59c8eb4](https://github.com/first-fluke/oh-my-agent/commit/59c8eb410c66e227299844ace4bfbb26fc96800c))
* align workflow step numbers in How It Works section ([43a27d1](https://github.com/first-fluke/oh-my-agent/commit/43a27d11e7fc058da75ab4ff6a4b212fe94b66cc))
* **i18n:** add Thai README and update localized links ([55b52f4](https://github.com/first-fluke/oh-my-agent/commit/55b52f42ffca9dc4a2e7751359c96c2126a9d926))
* **i18n:** add Thai README and update localized links ([4b830e6](https://github.com/first-fluke/oh-my-agent/commit/4b830e6579aca4a0c0be483f8aeb95f01ab8519c))

## [4.30.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.30.1...cli-v4.30.2) (2026-04-12)


### Bug Fixes

* **bridge:** use `serena start-mcp-server` subcommand format ([2ba4db8](https://github.com/first-fluke/oh-my-agent/commit/2ba4db8e3012ed1732664027252d9585ddd65d02))

## [4.30.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.30.0...cli-v4.30.1) (2026-04-12)


### Documentation

* **readme:** add workflow step column to slash-command tables ([d060d04](https://github.com/first-fluke/oh-my-agent/commit/d060d046a60b8eadef9340b2bc1d991ab2745ef4))
* **readme:** align auto-detection blurbs with EN keyword set ([41e4625](https://github.com/first-fluke/oh-my-agent/commit/41e46258de56afc583bbd4b01ef263d78a516f71))
* **readme:** align locale READMEs with EN after translator review ([3f246da](https://github.com/first-fluke/oh-my-agent/commit/3f246da642d892a6a6d5ca2c1cec0d5fc2b3bd8d))
* **readme:** list oma-scm after oma-qa in agent team tables ([7316d20](https://github.com/first-fluke/oh-my-agent/commit/7316d209569dc99ef504635b9490c83e6467f961))
* **readme:** order How It Works slash commands by workflow stage ([5ed9f01](https://github.com/first-fluke/oh-my-agent/commit/5ed9f01b08a5107cf1eb8f46ceed17730a384243))
* **readme:** spell out IaC as Infrastructure as Code for tf-infra ([c651df5](https://github.com/first-fluke/oh-my-agent/commit/c651df55d04a2d6100bac1ccefe0c0839ad3c3c4))

## [4.30.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.29.0...cli-v4.30.0) (2026-04-12)


### Features

* **scm:** consolidate commit workflow into oma-scm ([db7c982](https://github.com/first-fluke/oh-my-agent/commit/db7c9825260a7417205634189bf2f8e5419eb66d))

## [4.29.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.28.0...cli-v4.29.0) (2026-04-11)


### Features

* **cli:** keep vendor config project-local and modularize settings helpers ([245b48a](https://github.com/first-fluke/oh-my-agent/commit/245b48a310a0e923a604b1a932e65d5f110ca1ad))


### Documentation

* **readme:** sync architecture agent ordering and diagram entries ([e58f6fd](https://github.com/first-fluke/oh-my-agent/commit/e58f6fdf16202cb6e7a316b0a849904b3287db63))

## [4.28.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.27.1...cli-v4.28.0) (2026-04-11)


### Features

* **cli:** add cursor hooks and unify vendor guide generation ([aa21004](https://github.com/first-fluke/oh-my-agent/commit/aa210040ffa4dc6cac949986c4a563f98157ac94))
* **cli:** align vendor artifacts with .agents SSOT ([988afbd](https://github.com/first-fluke/oh-my-agent/commit/988afbd739eec8ea2a782c17b39502c95578d459))

## [4.27.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.27.0...cli-v4.27.1) (2026-04-11)


### Bug Fixes

* **hooks:** resolve codex filter path and bun runtime ([bfd98ca](https://github.com/first-fluke/oh-my-agent/commit/bfd98ca4f073ac43a2c7169b5c18f89d93292cbd))


### Documentation

* **benchmark:** add harness benchmark design ([71b219f](https://github.com/first-fluke/oh-my-agent/commit/71b219fb12b710b902cc567ea7ea2e5f55c510bb))

## [4.27.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.26.3...cli-v4.27.0) (2026-04-10)


### Features

* **oma-design:** add vendor inspiration via getdesign for Phase 2 seeding ([c1b60a5](https://github.com/first-fluke/oh-my-agent/commit/c1b60a5a13909bb944d87ea8f43174b988388a31))

## [4.26.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.26.2...cli-v4.26.3) (2026-04-10)


### Bug Fixes

* **hooks:** resolve broken symlinks in consumer project hooks directory ([cb70727](https://github.com/first-fluke/oh-my-agent/commit/cb70727ab8257a282f227d0b41d629fce49db52f))

## [4.26.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.26.1...cli-v4.26.2) (2026-04-10)


### Bug Fixes

* clean up .migration-backup/ after successful update ([4038b82](https://github.com/first-fluke/oh-my-agent/commit/4038b82dceac639c02bbd7c6afb44ea5bb6cc8e7))
* reconcile vendor outputs after migrations when version is already current ([c4b54fb](https://github.com/first-fluke/oh-my-agent/commit/c4b54fbfa4736a50ca68715d643fca602bbd4d7b))

## [4.26.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.26.0...cli-v4.26.1) (2026-04-09)


### Bug Fixes

* handle unbound BASH_SOURCE when install.sh is piped to bash ([2fbc432](https://github.com/first-fluke/oh-my-agent/commit/2fbc432a5b8dae4ccea0361ab2db760d9e0dedd9))

## [4.26.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.25.0...cli-v4.26.0) (2026-04-09)


### Features

* add cross-vendor rules system with .agents/rules/ as SSOT ([9c2d56e](https://github.com/first-fluke/oh-my-agent/commit/9c2d56e34e26f15f91b6e89a1faa4ef688609830))

## [4.25.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.24.1...cli-v4.25.0) (2026-04-08)


### Features

* add session cost, rate limits, and lines changed to HUD statusline ([8f116a6](https://github.com/first-fluke/oh-my-agent/commit/8f116a6befe5527d0e6257123e127fd336f8736e))

## [4.24.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.24.0...cli-v4.24.1) (2026-04-08)


### Refactoring

* move plan.json to session-scoped results/plan-{sessionId}.json ([9f019f5](https://github.com/first-fluke/oh-my-agent/commit/9f019f564f91910447b8ceba16470c795d9dc8c7))

## [4.24.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.23.4...cli-v4.24.0) (2026-04-08)


### Features

* add test output filter hook and SSOT hooks architecture ([8b8fae4](https://github.com/first-fluke/oh-my-agent/commit/8b8fae482324caa62ac3c255357011045c89a228))

## [4.23.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.23.3...cli-v4.23.4) (2026-04-08)


### Refactoring

* extract shared Claude Code recommended settings ([d31c740](https://github.com/first-fluke/oh-my-agent/commit/d31c74041d156c6c05b9e76a21de9f5be92eca0c))

## [4.23.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.23.2...cli-v4.23.3) (2026-04-06)


### Refactoring

* rename oh-my-ag CLI references to oma ([25b10b2](https://github.com/first-fluke/oh-my-agent/commit/25b10b2602d8b3258ab18cf7afd71a29a58cdd93))
* replace oh-my-ag with oma/oh-my-agent across docs ([9a7c791](https://github.com/first-fluke/oh-my-agent/commit/9a7c7914dd34884870afc62d4470053c6cd7e368))


### Documentation

* sort agent team table alphabetically in all READMEs ([4e34983](https://github.com/first-fluke/oh-my-agent/commit/4e349833770579363238ec2908756fe02823c320))

## [4.23.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.23.1...cli-v4.23.2) (2026-04-06)


### Refactoring

* rename /coordinate workflow to /work ([15e9b8e](https://github.com/first-fluke/oh-my-agent/commit/15e9b8e9166d097ada043864669a0c9fb5a48c5c))

## [4.23.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.23.0...cli-v4.23.1) (2026-04-06)


### Refactoring

* **cli:** consolidate all migrations into commands/migrations/ ([4bd8720](https://github.com/first-fluke/oh-my-agent/commit/4bd8720a3a21eab6ce3c655b4aa98e64f597574b))
* move .agents/config/user-preferences.yaml to .agents/oma-config.yaml ([c702a4b](https://github.com/first-fluke/oh-my-agent/commit/c702a4bc41f14b9ed6b6797d13ed970357c5d354))


### Documentation

* add migrations README with conventions and registry ([c5dcdb5](https://github.com/first-fluke/oh-my-agent/commit/c5dcdb5246244bef3e5e97a1b4d5b552bedee85d))
* add oma-pdf to agent table in all README files ([5ab63bf](https://github.com/first-fluke/oh-my-agent/commit/5ab63bf6ea0a8c650eea0bb7f1315cc8a47480ca))

## [4.23.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.22.4...cli-v4.23.0) (2026-04-05)


### Features

* **cli:** register oma-pdf in skills registry and antigravity config ([86609e4](https://github.com/first-fluke/oh-my-agent/commit/86609e4b01851e0dbe702a75f09414d0ed1fa3c2))
* **skills:** add oma-pdf skill for PDF to Markdown conversion ([8cce569](https://github.com/first-fluke/oh-my-agent/commit/8cce569fd5a2048c8f0479f50d7fbec31e66f309))

## [4.22.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.22.3...cli-v4.22.4) (2026-04-05)


### Bug Fixes

* use session-scoped naming for state and result files ([ff8e5b7](https://github.com/first-fluke/oh-my-agent/commit/ff8e5b79add74c299b6b0bff8d9b73141ed79688))

## [4.22.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.22.2...cli-v4.22.3) (2026-04-04)


### Bug Fixes

* harden installer bootstrap ([3c214f3](https://github.com/first-fluke/oh-my-agent/commit/3c214f3644f236ccbd3d982dd9ca3899853e1d97))

## [4.22.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.22.1...cli-v4.22.2) (2026-04-03)


### Bug Fixes

* **cli:** separate update flow from install ([7bf8bf9](https://github.com/first-fluke/oh-my-agent/commit/7bf8bf9f30959e32166edeba51ac9adf8139c3e8))


### Documentation

* add benchmark prompt ([fce19ec](https://github.com/first-fluke/oh-my-agent/commit/fce19ec28e681e5bf7cccf2eaf7460bb91e817d1))

## [4.22.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.22.0...cli-v4.22.1) (2026-04-03)


### Documentation

* add /oma-translator skill reference to i18n guide ([75db46c](https://github.com/first-fluke/oh-my-agent/commit/75db46cc53abef019ec4455a5fb7501d3a9631fb))

## [4.22.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.21.0...cli-v4.22.0) (2026-04-02)


### Features

* auto-register Serena project during install and update ([b868047](https://github.com/first-fluke/oh-my-agent/commit/b868047878d2b95b8b77ab2988ae0983b2df69a7))

## [4.21.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.20.2...cli-v4.21.0) (2026-04-02)


### Features

* dynamically scan available languages from docs/README.*.md ([f4d419c](https://github.com/first-fluke/oh-my-agent/commit/f4d419c017428e592087b3ce0f7de4b912a26bfb))
* prompt language selection during oma install ([b706646](https://github.com/first-fluke/oh-my-agent/commit/b706646022f11a21c1567a1079dc7f107c1c8a41))

## [4.20.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.20.1...cli-v4.20.2) (2026-04-02)


### Bug Fixes

* detect active competitor installs instead of leftover directories ([a437845](https://github.com/first-fluke/oh-my-agent/commit/a43784573c1b8e4e8ab05a051a07813177601122))
* remove chore type from changelog sections ([7098d92](https://github.com/first-fluke/oh-my-agent/commit/7098d92d3d472c4abfb7320c7d998895e0e5bd33))
* rewrite i18n guide in English and align frontmatter format ([fbe5a8f](https://github.com/first-fluke/oh-my-agent/commit/fbe5a8f661abf12ea7aad4d3bac565a062ae9730))

## [4.20.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.20.0...cli-v4.20.1) (2026-04-02)


### Bug Fixes

* remove hardcoded Korean text from i18n guide ([8f69034](https://github.com/first-fluke/oh-my-agent/commit/8f690341fd9ec0bbf9931e94d518c3353402a502))
* replace dead oh-my-agent.dev URL with GitHub Pages link ([bdcaf6e](https://github.com/first-fluke/oh-my-agent/commit/bdcaf6efa25483ed4cfe291745d2351aa7987dec))


### Miscellaneous

* **main:** release cli 4.20.0 ([db2bfe7](https://github.com/first-fluke/oh-my-agent/commit/db2bfe76b161eb1a14d7d21913ea02c8e49e75c2))
* **main:** release cli 4.20.0 ([60984fd](https://github.com/first-fluke/oh-my-agent/commit/60984fdf97ec7ff43648af3b0feede81f0ad279e))
* **main:** release cli 4.20.0 ([5e3dbb4](https://github.com/first-fluke/oh-my-agent/commit/5e3dbb464f48687c074886e0e3b5ee3cc1018cee))
* **main:** release cli 4.20.0 ([068d3b8](https://github.com/first-fluke/oh-my-agent/commit/068d3b836d5553ef7e1b32682209a5d7b5433d46))
* **main:** release web 0.3.13 ([ed97d0a](https://github.com/first-fluke/oh-my-agent/commit/ed97d0a8c8d8a599a18703c81ad276f55b594fc3))
* **main:** release web 0.3.13 ([b32295e](https://github.com/first-fluke/oh-my-agent/commit/b32295e5ff7755c3d75077e4b23127a2eccafc6f))

## [4.20.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.19.0...cli-v4.20.0) (2026-04-02)


### Features

* add chrome-devtools MCP server with isolated mode ([bbc162e](https://github.com/first-fluke/oh-my-agent/commit/bbc162e8a4d3b0858c58813b646ba12308fcaeba))
* add rules installation to CLI install/update pipeline ([c9ae3fc](https://github.com/first-fluke/oh-my-agent/commit/c9ae3fcde48eabb9f43c31890dd0e817e4b78b5f))


### Bug Fixes

* redirect stdin from /dev/tty for interactive CLI in pipe install ([4019f59](https://github.com/first-fluke/oh-my-agent/commit/4019f5973a046957c7b835820a47350e4327f7fd))
* replace dead oh-my-agent.dev URL with GitHub Pages link ([bdcaf6e](https://github.com/first-fluke/oh-my-agent/commit/bdcaf6efa25483ed4cfe291745d2351aa7987dec))


### Documentation

* add Vietnamese web content and register vi locale ([53e7fd1](https://github.com/first-fluke/oh-my-agent/commit/53e7fd12e9426963f7b6ec2cee375347bf9e711d))


### Miscellaneous

* **main:** release cli 4.20.0 ([5e3dbb4](https://github.com/first-fluke/oh-my-agent/commit/5e3dbb464f48687c074886e0e3b5ee3cc1018cee))
* **main:** release cli 4.20.0 ([068d3b8](https://github.com/first-fluke/oh-my-agent/commit/068d3b836d5553ef7e1b32682209a5d7b5433d46))
* **main:** release cli 4.20.0 ([104bfd2](https://github.com/first-fluke/oh-my-agent/commit/104bfd23cbc0251ac7c94fc4666dd98a00cf5530))
* **main:** release cli 4.20.0 ([f71efc1](https://github.com/first-fluke/oh-my-agent/commit/f71efc10a8e28d456718c318f3ee08132d2a9db8))
* **main:** release web 0.3.13 ([ed97d0a](https://github.com/first-fluke/oh-my-agent/commit/ed97d0a8c8d8a599a18703c81ad276f55b594fc3))
* **main:** release web 0.3.13 ([b32295e](https://github.com/first-fluke/oh-my-agent/commit/b32295e5ff7755c3d75077e4b23127a2eccafc6f))

## [4.20.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.19.0...cli-v4.20.0) (2026-04-02)


### Features

* add chrome-devtools MCP server with isolated mode ([bbc162e](https://github.com/first-fluke/oh-my-agent/commit/bbc162e8a4d3b0858c58813b646ba12308fcaeba))
* add rules installation to CLI install/update pipeline ([c9ae3fc](https://github.com/first-fluke/oh-my-agent/commit/c9ae3fcde48eabb9f43c31890dd0e817e4b78b5f))


### Bug Fixes

* redirect stdin from /dev/tty for interactive CLI in pipe install ([4019f59](https://github.com/first-fluke/oh-my-agent/commit/4019f5973a046957c7b835820a47350e4327f7fd))


### Documentation

* add Vietnamese web content and register vi locale ([53e7fd1](https://github.com/first-fluke/oh-my-agent/commit/53e7fd12e9426963f7b6ec2cee375347bf9e711d))

## [4.19.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.18.5...cli-v4.19.0) (2026-04-02)


### Features

* add i18n response language rules ([4cb69b8](https://github.com/first-fluke/oh-my-agent/commit/4cb69b8ab39dbe9e65207e61c2923acf003e91f8))


### Documentation

* add Vietnamese README translation and fix language nav links ([9af8468](https://github.com/first-fluke/oh-my-agent/commit/9af84685ece2ef87aa08f1f3140280bb9f8bb5eb))

## [4.18.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.18.4...cli-v4.18.5) (2026-04-02)


### Bug Fixes

* reduce false positives in keyword-detector and improve persistent mode deactivation ([8f1cd67](https://github.com/first-fluke/oh-my-agent/commit/8f1cd679d770b1be46e5ec2b56633b43477f0657))

## [4.18.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.18.3...cli-v4.18.4) (2026-04-01)


### Bug Fixes

* enforce auth boundary in frontend agent to prevent direct DB access ([c0c83dd](https://github.com/first-fluke/oh-my-agent/commit/c0c83dd51305cc1af48fa296011a07fcfc2c81fd))

## [4.18.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.18.2...cli-v4.18.3) (2026-04-01)


### Bug Fixes

* strengthen oma-translator skill wording and coverage ([aa2a527](https://github.com/first-fluke/oh-my-agent/commit/aa2a527e390b7eb0bf16d492aefe862f6715ac4f))


### Documentation

* add design rationale link to Why section across all READMEs ([4ff61d1](https://github.com/first-fluke/oh-my-agent/commit/4ff61d19e937dd083fc599a96a6e123436bed983))

## [4.18.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.18.1...cli-v4.18.2) (2026-04-01)


### Bug Fixes

* **cli:** improve agent stability and Claude Code integration ([17655fb](https://github.com/first-fluke/oh-my-agent/commit/17655fbc604513d0e6b0d87bdadadc2507b418ad))
* **cli:** inline omc uninstall to avoid ETIMEDOUT from curl|bash ([955eef5](https://github.com/first-fluke/oh-my-agent/commit/955eef533b81e4dfa2be493d6eaca493d0dab66d))
* **cli:** preserve oma skill routers when removing omc skills ([91fa766](https://github.com/first-fluke/oh-my-agent/commit/91fa76651441581c74ae4aa0acd1a3c7724fec9e))


### Miscellaneous

* **main:** release web 0.3.12 ([1b85118](https://github.com/first-fluke/oh-my-agent/commit/1b851183a38c5032a992062d33efc77d17b33bf6))

## [4.18.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.18.0...cli-v4.18.1) (2026-03-31)


### Refactoring

* remove deprecated /setup workflow replaced by oma install/update ([faf9bae](https://github.com/first-fluke/oh-my-agent/commit/faf9baeac1b922977be547b4825f762e97e312e9))

## [4.18.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.17.2...cli-v4.18.0) (2026-03-31)


### Features

* **cli:** auto-install codex-plugin-cc when both Claude and Codex are detected ([71ef5a0](https://github.com/first-fluke/oh-my-agent/commit/71ef5a0ff42184b038eac861fa073cb432981a2d))


### Bug Fixes

* **cli:** ensure ~/.claude directory exists before writing CLAUDE.md in CI ([0f1b5b8](https://github.com/first-fluke/oh-my-agent/commit/0f1b5b83cc69f1287f0785ebab749206d8aa64c7))
* **cli:** use codex --version instead of which for cross-platform detection ([a637add](https://github.com/first-fluke/oh-my-agent/commit/a637add7ae61f8dd32fccfaed4b6c54bd5a6b983))

## [4.17.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.17.1...cli-v4.17.2) (2026-03-30)


### Bug Fixes

* rename oh-my-ag display name to oh-my-agent and use oma alias in demos ([bd96bcb](https://github.com/first-fluke/oh-my-agent/commit/bd96bcb71669b29a5bd9722819887eb237fd7992))

## [4.17.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.17.0...cli-v4.17.1) (2026-03-30)


### Bug Fixes

* **hooks:** resolve CLAUDE_PROJECT_DIR to git root to prevent subdirectory state file misplacement ([96c381c](https://github.com/first-fluke/oh-my-agent/commit/96c381c392774cf82daf1477ac251d3ed00b1691))

## [4.17.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.16.0...cli-v4.17.0) (2026-03-30)


### Features

* **qa:** add Chrome DevTools MCP isolated runtime verification and skeptical evaluator posture ([10c4dba](https://github.com/first-fluke/oh-my-agent/commit/10c4dba079da80898b6af179e05c6c561fb712a9))

## [4.16.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.15.2...cli-v4.16.0) (2026-03-30)


### Features

* **hooks:** fix informational filter, expand keywords, add extension-based agent routing ([7881f4d](https://github.com/first-fluke/oh-my-agent/commit/7881f4d5571414f0234e757cb927e73ae4e48a4c))


### Bug Fixes

* **hooks:** prevent false positive workflow activation on meta-discussion ([771d309](https://github.com/first-fluke/oh-my-agent/commit/771d3099988f856afc1e2db420c2ad4607e8913f))

## [4.15.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.15.1...cli-v4.15.2) (2026-03-29)


### Refactoring

* **skills:** remove hardcoded stack versions from oma-pm ([0f8d14e](https://github.com/first-fluke/oh-my-agent/commit/0f8d14eceac7bc9e21e0bfd149271f9444c6687a))

## [4.15.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.15.0...cli-v4.15.1) (2026-03-29)


### Bug Fixes

* **skills:** update outdated stack versions in oma-pm ([08d56b1](https://github.com/first-fluke/oh-my-agent/commit/08d56b1a8c6290bc1896091b7358f56475048d42))


### Documentation

* fill undocumented codebase features in EN/KO web content ([49b5f7e](https://github.com/first-fluke/oh-my-agent/commit/49b5f7e03c3e9fe0ab771a396a0b008522baeb0e))


### Miscellaneous

* **main:** release web 0.3.11 ([07a1a7a](https://github.com/first-fluke/oh-my-agent/commit/07a1a7a97b9af302137451acb9e80d442ac63e50))
* **main:** release web 0.3.11 ([d923737](https://github.com/first-fluke/oh-my-agent/commit/d92373763e1fd8fe489039753e1a4efc6950c028))

## [4.15.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.14.0...cli-v4.15.0) (2026-03-28)


### Features

* **cli:** add explicit install command and auto-redirect from update ([477eeb3](https://github.com/first-fluke/oh-my-agent/commit/477eeb384af94900decb10cf4453340d5449c666))

## [4.14.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.13.0...cli-v4.14.0) (2026-03-28)


### Features

* **cli:** add recommended Claude Code settings and user-level CLAUDE.md ([3f41e35](https://github.com/first-fluke/oh-my-agent/commit/3f41e35963fc4e6c065fba84793409f0ea7bd0e6))
* **skills:** add 12-Factor cloud readiness rules to oma-backend ([4d3ac32](https://github.com/first-fluke/oh-my-agent/commit/4d3ac328eef01c8af7eb5eed8416cf2a04502cab))


### Miscellaneous

* **main:** release web 0.3.10 ([5257dbc](https://github.com/first-fluke/oh-my-agent/commit/5257dbc1b5a354fc9fc9511dc284571cae661d4d))

## [4.13.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.12.0...cli-v4.13.0) (2026-03-28)


### Features

* add deactivation detection, export hooks for testing, detect superpowers ([d3baa71](https://github.com/first-fluke/oh-my-agent/commit/d3baa71f4a4f186b33636b18d299c3ceb3ce1760))


### Bug Fixes

* close Simple fast-track verification gaps found via agent testing ([dade64b](https://github.com/first-fluke/oh-my-agent/commit/dade64bf63d5430b27584bed3daa6efcb7b3abc2))


### Documentation

* review and improve translations across all 10 languages ([35eb06b](https://github.com/first-fluke/oh-my-agent/commit/35eb06b95d2252a4b8a653598fab330a9aa87ad1))


### Miscellaneous

* **main:** release web 0.3.9 ([0974500](https://github.com/first-fluke/oh-my-agent/commit/09745007a3c118ed5960242a6768563f46be6b89))

## [4.12.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.11.0...cli-v4.12.0) (2026-03-27)


### Features

* **cli:** add agent:review command and rename -v to -m flag ([1b48055](https://github.com/first-fluke/oh-my-agent/commit/1b480555eca21e60aa19f26ab066fc1f208ba589))


### Miscellaneous

* add docs/plans/ to gitignore ([1135a5f](https://github.com/first-fluke/oh-my-agent/commit/1135a5f664a8a18557e321a2f2adc79fdc89cb22))
* **main:** release action 1.1.1 ([a582b9b](https://github.com/first-fluke/oh-my-agent/commit/a582b9b84c979860a3d6551ea4e09b7743c0261e))
* **main:** release action 1.1.1 ([1d7fee0](https://github.com/first-fluke/oh-my-agent/commit/1d7fee08c061b8b7fef695fca3ac1c660a819a24))

## [4.11.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.10.3...cli-v4.11.0) (2026-03-26)


### Features

* add oma-ralph persistent self-referential execution loop ([cf42146](https://github.com/first-fluke/oh-my-agent/commit/cf42146c1a51ce4b8ffef903a17824517ea8c8c7))

## [4.10.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.10.2...cli-v4.10.3) (2026-03-26)


### Bug Fixes

* **cli:** remove skill symlinks from repo to fix update error ([be16d10](https://github.com/first-fluke/oh-my-agent/commit/be16d10bb705dfa0d49f9dbc7e75fd3b53e8ecf9))

## [4.10.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.10.1...cli-v4.10.2) (2026-03-26)


### Bug Fixes

* **ci:** add pull --rebase before push in sync-manifest workflow ([ebae49b](https://github.com/first-fluke/oh-my-agent/commit/ebae49b3e66fa3db382da318bbad45d5da3c7017))


### Miscellaneous

* **main:** release web 0.3.8 ([0c2d7bb](https://github.com/first-fluke/oh-my-agent/commit/0c2d7bbc8af5bd2d2d4104dab74efe5e34897849))

## [4.10.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.10.0...cli-v4.10.1) (2026-03-26)


### Bug Fixes

* **hooks:** remove yaml dependency from keyword-detector hook ([a6a7a7b](https://github.com/first-fluke/oh-my-agent/commit/a6a7a7b0503121f411d8ee2ef05cf684d732ab08))

## [4.10.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.9.0...cli-v4.10.0) (2026-03-26)


### Features

* **agents:** reinforce harness design based on Anthropic research ([b0920bb](https://github.com/first-fluke/oh-my-agent/commit/b0920bbc98d26419342dc58c172e854211770d0d))

## [4.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.8.1...cli-v4.9.0) (2026-03-25)


### Features

* **cli:** prompt star on install and update if not yet starred ([acecd71](https://github.com/first-fluke/oh-my-agent/commit/acecd7174f3c246b021a217d78bee1f4707cccca))

## [4.8.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.8.0...cli-v4.8.1) (2026-03-25)


### Documentation

* comprehensive documentation rewrite (198 files, 11 languages) ([c97a771](https://github.com/first-fluke/oh-my-agent/commit/c97a7712d61e732fb686b37f79dbb4d51e0febd6))
* restore Star History section to all README files ([5871fa5](https://github.com/first-fluke/oh-my-agent/commit/5871fa550a9768e19527cc62a4353c8dae0194c0))


### Miscellaneous

* **main:** release web 0.3.6 ([5f84b5f](https://github.com/first-fluke/oh-my-agent/commit/5f84b5fad455f1f6b349e8765c167d72aa14542c))
* **main:** release web 0.3.6 ([472ab41](https://github.com/first-fluke/oh-my-agent/commit/472ab41cd124c225200aa87c9ff5fca2e022573b))
* **main:** release web 0.3.7 ([67f596b](https://github.com/first-fluke/oh-my-agent/commit/67f596b4ba7035958fe63a40e6188bbe759e28b0))
* **main:** release web 0.3.7 ([4b390c0](https://github.com/first-fluke/oh-my-agent/commit/4b390c0afd5a4b27132d9bc74187369d21f793e3))

## [4.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.7.0...cli-v4.8.0) (2026-03-24)


### Features

* add agent scope violation check to verify command ([339e658](https://github.com/first-fluke/oh-my-agent/commit/339e65846bcebfc4d909ffc1d0e21452d88c0c6c))


### Bug Fixes

* force-remove .agent/ after merge and add migrateToAgents tests ([9dbd6cc](https://github.com/first-fluke/oh-my-agent/commit/9dbd6cc24cbc3c28c7d463308a7bec5b510e3753))


### Refactoring

* remove .agents/brain/ and consolidate output to .agents/results/ ([3760861](https://github.com/first-fluke/oh-my-agent/commit/37608617a133bd688bfb53ed3757634bd01ecad5))


### Miscellaneous

* bump typescript from ^5 to ^6 ([c7f9166](https://github.com/first-fluke/oh-my-agent/commit/c7f91668f091e1cfd80a4fda401dfe1842e62f69))
* sync cli README and add metadata to Manifest type ([fcd00b5](https://github.com/first-fluke/oh-my-agent/commit/fcd00b553493fdabcd22a1eceba8a33e99d59aaf))

## [4.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.6.0...cli-v4.7.0) (2026-03-24)


### Features

* add oma-design skill with DESIGN.md workflow and anti-pattern system ([4f7a897](https://github.com/first-fluke/oh-my-agent/commit/4f7a8971c1ecd59509acbfa117d5f8818a421b3b))
* enhance oma-translator with Europeanized patterns and refined mode ([074c63c](https://github.com/first-fluke/oh-my-agent/commit/074c63cbc8ca6baed6f4b7314b2e1cc75240c23b))


### Miscellaneous

* **main:** release web 0.3.5 ([0b79ce6](https://github.com/first-fluke/oh-my-agent/commit/0b79ce66133f23cb9bd9a90cd7c8c69584d87967))
* **main:** release web 0.3.5 ([42b2673](https://github.com/first-fluke/oh-my-agent/commit/42b267389349093b612c76d0738f4372b8722d3b))
* remove completed design plans ([6d7173f](https://github.com/first-fluke/oh-my-agent/commit/6d7173f66c8b7355f047b448757e70e8f50546c2))
* update serena project configuration ([84b5591](https://github.com/first-fluke/oh-my-agent/commit/84b5591185ad3db795e1cd0cf793110cc2123b1a))

## [4.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.5.0...cli-v4.6.0) (2026-03-23)


### Features

* auto-enable codex_hooks feature flag on oma install ([fd94cb6](https://github.com/first-fluke/oh-my-agent/commit/fd94cb65a143a91255f8e68d63f7ccccb19fb030))

## [4.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.4.0...cli-v4.5.0) (2026-03-23)


### Features

* add OMA HUD statusline for Claude Code ([6f4cbf8](https://github.com/first-fluke/oh-my-agent/commit/6f4cbf8c8d3c7bf43673f88eb194a2f697116a57))


### Bug Fixes

* add plugin hooks.json and tighten orchestrate triggers ([9760f1a](https://github.com/first-fluke/oh-my-agent/commit/9760f1a354d76eeecd2e3d53ecb86b38bef4038b))


### Refactoring

* add HUD to CLAUDE.md template, deduplicate settings merge ([8b812de](https://github.com/first-fluke/oh-my-agent/commit/8b812def8b033ee709976957c9523aad103e27ef))

## [4.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.3.1...cli-v4.4.0) (2026-03-23)


### Features

* add Claude Code hooks for automatic workflow detection ([5f18af3](https://github.com/first-fluke/oh-my-agent/commit/5f18af38ecfe7bf4228d121cda5d491ce9f58788))
* add cross-vendor hook support for Codex CLI and Gemini CLI ([9fc8513](https://github.com/first-fluke/oh-my-agent/commit/9fc85130803bc62cef1725b25a39562ad1714419))
* add Qwen Code hook support ([2670f1d](https://github.com/first-fluke/oh-my-agent/commit/2670f1d67ebab627d779426041ca44781a01a18c))


### Bug Fixes

* correct Gemini deny decision and Codex hook paths ([76e1de5](https://github.com/first-fluke/oh-my-agent/commit/76e1de55ce13793fe95b44865018e706041595f3))
* install hooks for all 3 vendors on oma install/update ([1d8f8d1](https://github.com/first-fluke/oh-my-agent/commit/1d8f8d1cba1ecf9054cc910f11957ec8239c8af4))


### Miscellaneous

* **main:** release web 0.3.4 ([2ac2484](https://github.com/first-fluke/oh-my-agent/commit/2ac2484b2be2cedbfc96f45ab4dfc8c940e402e4))
* **main:** release web 0.3.4 ([fcf98ba](https://github.com/first-fluke/oh-my-agent/commit/fcf98ba8d7246091913c948ec8889b2775b27e50))

## [4.3.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.3.0...cli-v4.3.1) (2026-03-22)


### Miscellaneous

* **main:** release action 1.1.0 ([66e9eab](https://github.com/first-fluke/oh-my-agent/commit/66e9eabffe5fd80e3fbbccb5846d0ce548984a6a))

## [4.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.2.1...cli-v4.3.0) (2026-03-22)


### Features

* **action:** add GitHub Action for automated oma update ([dc22007](https://github.com/first-fluke/oh-my-agent/commit/dc220070a1c180d3e32b9c2f00eafb2e5c1888b3))


### Documentation

* add brew install oh-my-agent as global installation option ([026169e](https://github.com/first-fluke/oh-my-agent/commit/026169ef10b451fe72461979b13b778026371c83))


### Miscellaneous

* **main:** release web 0.3.3 ([926ae67](https://github.com/first-fluke/oh-my-agent/commit/926ae670118a291c6cbb312738a42d7686ce9bc6))
* **main:** release web 0.3.3 ([4ab0dff](https://github.com/first-fluke/oh-my-agent/commit/4ab0dffabb40634178eda2734c950ab69549edf1))

## [4.2.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.2.0...cli-v4.2.1) (2026-03-22)


### Documentation

* add headers and badges to all README files ([a703c54](https://github.com/first-fluke/oh-my-agent/commit/a703c541dac3c6c1a97adc518ca30843cbe6f809))
* fix all README TOC order and remove outdated content ([b759ddc](https://github.com/first-fluke/oh-my-agent/commit/b759ddc12fe956760307edc110d565efaa79a2c4))
* fix README.md section order ([2c5af23](https://github.com/first-fluke/oh-my-agent/commit/2c5af233dd1aeb0709376a0af25a6d02112221f3))
* fix README.md TOC and section order ([2fd99a4](https://github.com/first-fluke/oh-my-agent/commit/2fd99a43c43e1e40c950f579e61bb79686b268f1))
* reorder all README files to standard structure ([f27f163](https://github.com/first-fluke/oh-my-agent/commit/f27f1632ebf9a39e7b4aa1411a2e1266cbb85b77))
* simplify user-facing documentation and standardize structure ([fcbaad7](https://github.com/first-fluke/oh-my-agent/commit/fcbaad7a19b72a002193a0bb325bed10c3b27085))
* translate Chinese README - remove Korean text ([8210f18](https://github.com/first-fluke/oh-my-agent/commit/8210f185a60155723c391327605d49b01435c5a0))


### Miscellaneous

* **main:** release web 0.3.1 ([3bd7a94](https://github.com/first-fluke/oh-my-agent/commit/3bd7a940283e25a2ccb2b979c34d5cf51786d095))
* **main:** release web 0.3.2 ([5ab400e](https://github.com/first-fluke/oh-my-agent/commit/5ab400e6e5b9d983adac77c9574abbbef1c77f5b))
* **main:** release web 0.3.2 ([0a12651](https://github.com/first-fluke/oh-my-agent/commit/0a12651d193a84c2c862f5204044a95358902573))
* move and sync homebrew formula to cli/ from merged PR ([6f91a28](https://github.com/first-fluke/oh-my-agent/commit/6f91a286a1e1295cde4042085f6103ffb3f0f35d))

## [4.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.1.0...cli-v4.2.0) (2026-03-21)


### Features

* add vendor adaptation infrastructure ([d7ab84d](https://github.com/first-fluke/oh-my-agent/commit/d7ab84d2c75234982f761bd512cb88df92aeafcb))


### Bug Fixes

* address reviewer feedback — inject Execution Protocol, remove deprecated calls ([848dca0](https://github.com/first-fluke/oh-my-agent/commit/848dca03d3bb2f9d2b26233cbf67d6e1b840eb49))
* harden parseFrontmatter against inline --- and malformed YAML ([d51c05d](https://github.com/first-fluke/oh-my-agent/commit/d51c05d2b48bf1946d3d0e21e498d5fee84252ab))
* regenerate .claude/agents with correct runtime/ execution protocol path ([bc286e6](https://github.com/first-fluke/oh-my-agent/commit/bc286e6f40b91a2eee7e957c9fe9f53aa5a7f57e))
* simplify parseFrontmatter offset and anchor resultName regex ([7a7e6bc](https://github.com/first-fluke/oh-my-agent/commit/7a7e6bcd62ca9368340d45298cc81a32aaa92021))
* update workflow count to 13, fix commit mapping, clarify skill-routing stage 2 ([1d515d4](https://github.com/first-fluke/oh-my-agent/commit/1d515d44d6a36e478d93e0c34eeb51dd88b000a4))
* use withFileTypes, clearNonDirectory, scope Codex/Gemini docs as planned ([3ccd1c5](https://github.com/first-fluke/oh-my-agent/commit/3ccd1c5f4371f7751f79fbde0dacab890a4c9a6d))
* wire up installVendorAdaptations and fix YAML escaping ([dc43298](https://github.com/first-fluke/oh-my-agent/commit/dc43298213edac608412a4b561698a60584d1ba4))


### Refactoring

* convert .claude/skills/ to thin routers and mark agents as derivatives ([3481a90](https://github.com/first-fluke/oh-my-agent/commit/3481a903bdc6603548348d00d74af44387766684))
* extract abstract agent definitions to .agents/agents/ ([e8cd4b3](https://github.com/first-fluke/oh-my-agent/commit/e8cd4b35c6d6e117951a16ae41756167814a86ea))
* move Execution Protocol to abstract agents with vendor placeholder ([7d3f160](https://github.com/first-fluke/oh-my-agent/commit/7d3f16089cd00cd94b25e05fd98ab67a07856e8f))
* replace keyword-based auto-activation with explicit skill invocation ([6be9ce7](https://github.com/first-fluke/oh-my-agent/commit/6be9ce7f587e96539edf96cd049dbe274b27eb3c))
* unify workflows and agents into .agents/ SSOT ([0195cd8](https://github.com/first-fluke/oh-my-agent/commit/0195cd806cb37aab7f6b15a4e2c4a8fbf3ce571b))
* unify workflows with vendor detection branches ([162e59d](https://github.com/first-fluke/oh-my-agent/commit/162e59dfb0aa54c811919e4bd1a33c485d97aa4b))


### Documentation

* add SSOT workflow unification design and task plan ([f354723](https://github.com/first-fluke/oh-my-agent/commit/f3547239c7875b496fec16d205ee65fd2b697eb0))
* update docs and README for SSOT unification ([72b7a71](https://github.com/first-fluke/oh-my-agent/commit/72b7a71c13b0903658352e3fc16066e0903acd4d))

## [4.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v4.0.0...cli-v4.1.0) (2026-03-21)


### Features

* detect and offer to remove competing oh-my-* tools on install/update ([bfc0118](https://github.com/first-fluke/oh-my-agent/commit/bfc0118654fe896bb90e9516a9e00917f5b604ae))

## [4.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v3.0.0...cli-v4.0.0) (2026-03-21)


### ⚠ BREAKING CHANGES

* oma-backend resources directory restructured with language-specific files moved to variants/ subdirectories.

### Features

* add /stack-set workflow and Node.js/Rust presets ([438d5fd](https://github.com/first-fluke/oh-my-agent/commit/438d5fd734bb1d0672616e626f333522a299839f))
* add language variant selection to CLI install/update ([a62f81d](https://github.com/first-fluke/oh-my-agent/commit/a62f81dd83061c62f2eb94491968328d18bd9ce8))


### Bug Fixes

* address code review findings ([e395bce](https://github.com/first-fluke/oh-my-agent/commit/e395bce6ac3434f493eff0a912b5cfcdc57aba53))
* address reviewer feedback on PR [#123](https://github.com/first-fluke/oh-my-agent/issues/123) ([bd1ba25](https://github.com/first-fluke/oh-my-agent/commit/bd1ba2570b43367c447ab08766c765b80aabd1ce))
* correct preset tables, auth commands, and shared layout migration ([27d6bb0](https://github.com/first-fluke/oh-my-agent/commit/27d6bb04ccd19d3b7d5fca327ced4bddaa9abcfa))
* detect legacy files before cpSync in update migration ([b88c7f4](https://github.com/first-fluke/oh-my-agent/commit/b88c7f4713b27d7b57a4386322ad7d4a2dc540c2))
* read migration variant from repoDir and move variants/ cleanup after migration ([8f16788](https://github.com/first-fluke/oh-my-agent/commit/8f16788b05a257c23110e6e44e57bb3c5f0d51bc))


### Refactoring

* abstract oma-backend skill to be language-agnostic ([efe842e](https://github.com/first-fluke/oh-my-agent/commit/efe842e4ecf9eedaab97454c8de02678fe371a83))
* abstract oma-backend to language-agnostic skill ([a3bdb1c](https://github.com/first-fluke/oh-my-agent/commit/a3bdb1ccd81eadf0118aed4aa21794ddfff0cfe9))


### Documentation

* add dev commands and clarify SSOT rules in CLAUDE.md ([bcddda6](https://github.com/first-fluke/oh-my-agent/commit/bcddda63bfc10d6d3518d5200fd1aa69da8060f8))
* update documentation for backend stack abstraction ([2dc7743](https://github.com/first-fluke/oh-my-agent/commit/2dc77436cbd779f73f5ccaafa9ae243997af0b66))


### Miscellaneous

* **main:** release web 0.3.0 ([3544d60](https://github.com/first-fluke/oh-my-agent/commit/3544d60c3395fe16f5806249d5fd6c63d86a933d))
* resolve merge conflicts with main shared layout restructure ([d6eff72](https://github.com/first-fluke/oh-my-agent/commit/d6eff72f5bef2b7731d2e23b2f3854ae396ac262))

## [3.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.12.0...cli-v3.0.0) (2026-03-21)


### ⚠ BREAKING CHANGES

* All skill directory names changed from `{domain}-agent` to `oma-{domain}` prefix (e.g. `backend-agent` → `oma-backend`). Agent files renamed from `-impl` to role names (e.g. `backend-impl` → `backend-engineer`). `workflow-guide` renamed to `oma-coordination`.

### Refactoring

* rename skills to oma-* prefix and agents to role-based names ([766b1e2](https://github.com/first-fluke/oh-my-agent/commit/766b1e208f8397fd0835803e69b71b9a03a32ce4))

## [2.12.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.11.3...cli-v2.12.0) (2026-03-21)


### Features

* add autoresearch-inspired protocols with full infrastructure compatibility ([84b0c4d](https://github.com/first-fluke/oh-my-agent/commit/84b0c4d31e61ef4759ffd13bffc252d1f1e80e81))
* autoresearch-inspired protocols v2 (infrastructure-compatible) ([2bc9b9c](https://github.com/first-fluke/oh-my-agent/commit/2bc9b9cf6fdb5a817b41652309f88fdd993f15f4))
* **cli:** add auth:status command and integrate auth checks into doctor ([cdeaf53](https://github.com/first-fluke/oh-my-agent/commit/cdeaf53675ba83b9e68bda83443ebc5fe434357a))


### Miscellaneous

* **main:** release web 0.2.7 ([1a4a1cd](https://github.com/first-fluke/oh-my-agent/commit/1a4a1cd7eae4eeec868ff1b8cfd6cdd0340c56e9))

## [2.11.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.11.2...cli-v2.11.3) (2026-03-18)


### Bug Fixes

* **demo:** use Hack Nerd Font for VHS recording ([b16bdd7](https://github.com/first-fluke/oh-my-agent/commit/b16bdd711e38ba4c58bca589926d8d5488480839))

## [2.11.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.11.1...cli-v2.11.2) (2026-03-18)


### Documentation

* **skills:** modernize frontend-agent stack and fix inconsistencies ([b4622a1](https://github.com/first-fluke/oh-my-agent/commit/b4622a1387d7b43f5bb8912a5d87e702d829c497))
* **web:** add missing agents and workflows across all 11 languages ([998924f](https://github.com/first-fluke/oh-my-agent/commit/998924fb38da8ec59cb93910217c40f149d478b7))


### Miscellaneous

* **main:** release web 0.2.6 ([ace79de](https://github.com/first-fluke/oh-my-agent/commit/ace79ded4d27b3be80aa114a14f9523cf485f1af))
* **main:** release web 0.2.6 ([30567fa](https://github.com/first-fluke/oh-my-agent/commit/30567fae104344798881e2cb19bc616303246158))

## [2.11.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.11.0...cli-v2.11.1) (2026-03-18)


### Refactoring

* **skills:** standardize dev-workflow and translator SKILL.md format ([dee1234](https://github.com/first-fluke/oh-my-agent/commit/dee12349fcaa3bc4e9ab523002bdb4e337f68202))

## [2.11.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.10.2...cli-v2.11.0) (2026-03-18)


### Features

* **cli:** preserve user-customized config files during update ([bb80216](https://github.com/first-fluke/oh-my-agent/commit/bb802168834343b5bc108601ef39edcc83d9d322))


### Bug Fixes

* align marketplace plugin name with plugin.json ([f82f871](https://github.com/first-fluke/oh-my-agent/commit/f82f8715042cf29dc0ef8990607085d06b37af77))


### Refactoring

* **cli:** remove non-null assertions and fix lint issues ([0c76aa4](https://github.com/first-fluke/oh-my-agent/commit/0c76aa4f000718789fc0b39aea0d8df8dff6a652))

## [2.10.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.10.1...cli-v2.10.2) (2026-03-17)


### Bug Fixes

* remove slash from marketplace plugin name ([8ea9616](https://github.com/first-fluke/oh-my-agent/commit/8ea9616b6420405e797bb477ac4509ae740506d0))
* remove slash from marketplace plugin name ([686250c](https://github.com/first-fluke/oh-my-agent/commit/686250ccc9888a9dc77e09a65f1d22a7ef04b650))
* remove slash from marketplace plugin name ([15b1d0e](https://github.com/first-fluke/oh-my-agent/commit/15b1d0e5898e820ee7df2e00335617411469e1e8))

## [2.10.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.10.0...cli-v2.10.1) (2026-03-17)


### Bug Fixes

* **cli:** handle existing symlinks during reinstallation ([adf43a2](https://github.com/first-fluke/oh-my-agent/commit/adf43a29b640e171307fe0942f0e4ecd5dea405a))


### Miscellaneous

* **main:** release web 0.2.5 ([8471872](https://github.com/first-fluke/oh-my-agent/commit/847187209bfe721e3d452b376238e9fe153e1c24))
* **main:** release web 0.2.5 ([8ef6562](https://github.com/first-fluke/oh-my-agent/commit/8ef6562bbeb3615f9b2c546933f9a3852332cce8))

## [2.10.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.9.1...cli-v2.10.0) (2026-03-16)


### Features

* **cli:** sync CLI version from package.json and auto-bump Homebrew formula ([de179a1](https://github.com/first-fluke/oh-my-agent/commit/de179a149e58b1c43476f4f394322ea5992f9211))
* **skills:** add translator skill with anti-AI pattern detection ([1c62625](https://github.com/first-fluke/oh-my-agent/commit/1c62625c24eae78b12d839dcc5284421a956c820))


### Bug Fixes

* **ci:** extract homebrew bump to manual workflow and update formula ([7e57bac](https://github.com/first-fluke/oh-my-agent/commit/7e57bac22a808bb184a52c273c837a6973bd2362))
* **docs:** improve all 10 README translations with anti-AI patterns ([bef08a5](https://github.com/first-fluke/oh-my-agent/commit/bef08a5a77bd547b04f144c7a94548fe9812ac30))


### Refactoring

* **skills:** restructure tf-infra-agent to match standard skill pattern ([cf1b8f7](https://github.com/first-fluke/oh-my-agent/commit/cf1b8f7f1b83061296541e20112b2740979933ff))

## [2.9.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.9.0...cli-v2.9.1) (2026-03-15)


### Performance

* **cli:** replace individual file downloads with tarball extraction ([f1a1927](https://github.com/first-fluke/oh-my-agent/commit/f1a19273888bfcaa821ef59d754621ec4f2f3606))

## [2.9.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.8.1...cli-v2.9.0) (2026-03-15)


### Features

* **plugin:** add Claude Code plugin manifest and marketplace ([91d9c1b](https://github.com/first-fluke/oh-my-agent/commit/91d9c1ba0db9e9ad6af5f2651dcb8d36f227fb93))

## [2.8.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.8.0...cli-v2.8.1) (2026-03-15)


### Refactoring

* **cli:** remove image export from visualize command ([a3b313c](https://github.com/first-fluke/oh-my-agent/commit/a3b313c98b43b038090cc8c879126f2ad523e799))


### Miscellaneous

* update lockfile after removing @resvg/resvg-js ([433c19d](https://github.com/first-fluke/oh-my-agent/commit/433c19d4e8e5b6e82eb289a0d27c2745870ac992))

## [2.8.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.7.0...cli-v2.8.0) (2026-03-15)


### Features

* **cli:** add visualize command for dependency graph ([e8ea4aa](https://github.com/first-fluke/oh-my-agent/commit/e8ea4aa2142675485460bd5f5ee9cbb8337174ee))

## [2.7.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.6.0...cli-v2.7.0) (2026-03-15)


### Features

* **cli:** install Claude Code native skills and agents on install/update ([2fd5627](https://github.com/first-fluke/oh-my-agent/commit/2fd562760e8a3a1ac8b1f1cb3b5f23a86193792e))


### Refactoring

* **claude-skills:** make all skills self-contained, remove Required Reading indirection ([ef3868d](https://github.com/first-fluke/oh-my-agent/commit/ef3868d85e529071ab221e8ea53df9791c8ee4c1))

## [2.6.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.5.0...cli-v2.6.0) (2026-03-15)


### Features

* **cli:** enhance retro command with rich metrics, time windows, and compare mode ([ad901aa](https://github.com/first-fluke/oh-my-agent/commit/ad901aad4e9d158e9ae7ce74e348ce27eedd1399))


### Documentation

* remove redundant integration option from README ([05ee5ab](https://github.com/first-fluke/oh-my-agent/commit/05ee5ab177f37e4b16df78d8c7961a06e9e60102))
* remove workflow-guide from README graphs and tables ([22955be](https://github.com/first-fluke/oh-my-agent/commit/22955befc30b9288bc7c1d9e9e2e189133d38cc9))


### Miscellaneous

* **claude-agents:** translate Korean skill and agent descriptions to English ([1ec0b22](https://github.com/first-fluke/oh-my-agent/commit/1ec0b22558ee20268ce2935e630516ba5e0c434a))
* sync prompt-manifest.json [skip ci] ([54ae747](https://github.com/first-fluke/oh-my-agent/commit/54ae74758e6941e4efd52707e719178bd7db9f39))
* sync prompt-manifest.json [skip ci] ([7325bf7](https://github.com/first-fluke/oh-my-agent/commit/7325bf786e5c7746cb7639d813d9dd0e9426d430))

## [2.5.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.4.2...cli-v2.5.0) (2026-03-14)


### Features

* **claude:** add native Claude Code adapter layer with skills, agents, and orchestration loops ([2a2cce0](https://github.com/first-fluke/oh-my-agent/commit/2a2cce095423e8a58aec0495f74db7cf2f605da8))


### Documentation

* update compatibility tables and specs for Claude Code native integration ([28f5827](https://github.com/first-fluke/oh-my-agent/commit/28f58279ec9090877212c43da4b72f925c7ef128))


### Miscellaneous

* sync prompt-manifest.json [skip ci] ([b4db9ea](https://github.com/first-fluke/oh-my-agent/commit/b4db9ea1f826b9e5d62c6412358ffcec4efae72f))

## [2.4.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.4.1...cli-v2.4.2) (2026-03-14)


### Documentation

* **backend-agent:** add ORM guidance ([f9a9339](https://github.com/first-fluke/oh-my-agent/commit/f9a93393dc55c40e88db7d34b32cc2913e88a07e))


### Miscellaneous

* sync prompt-manifest.json [skip ci] ([adbd40f](https://github.com/first-fluke/oh-my-agent/commit/adbd40fffab3a80f6f69ac0a9cf84ca6b0c3ce9d))

## [2.4.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.4.0...cli-v2.4.1) (2026-03-13)


### Documentation

* add .agents spec and compatibility positioning ([54608d8](https://github.com/first-fluke/oh-my-agent/commit/54608d87abcf95a61e48acc48aeb161253041dea))
* sync localized readmes and remove uk docs ([3808917](https://github.com/first-fluke/oh-my-agent/commit/3808917ced96721766535e7b17fc39436d3fbd36))
* update translated README titles and descriptions ([5a10620](https://github.com/first-fluke/oh-my-agent/commit/5a1062055bc9286c2f3e418d22772e38eb65af4d))


### Miscellaneous

* **main:** release web 0.2.4 ([113a056](https://github.com/first-fluke/oh-my-agent/commit/113a056fab411ba71ea478a02d041251df7aa00b))
* sync prompt-manifest.json [skip ci] ([0eb09b2](https://github.com/first-fluke/oh-my-agent/commit/0eb09b2659c30a7346a8ac6f95d8fcbff933e808))

## [2.4.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.3.0...cli-v2.4.0) (2026-03-13)


### Features

* **skills:** add db-agent with vector retrieval guidance ([f433c18](https://github.com/first-fluke/oh-my-agent/commit/f433c184efa72f95c49ce8616ead7fad9b1be6eb))
* **skills:** add ISO guidance across core agents ([58ce1af](https://github.com/first-fluke/oh-my-agent/commit/58ce1afe7e6b663210c0a9ea5b888db67419daa7))


### Miscellaneous

* sync prompt-manifest.json [skip ci] ([5010329](https://github.com/first-fluke/oh-my-agent/commit/50103293e06e9272349af9a883098e68e279b60d))
* sync prompt-manifest.json [skip ci] ([77c800f](https://github.com/first-fluke/oh-my-agent/commit/77c800f1a167b3e15cfeb62ce087efee83ef24cb))

## [2.3.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.2.0...cli-v2.3.0) (2026-03-13)


### Features

* **cli:** auto-create .claude/skills/ symlinks without prompting ([05e24d3](https://github.com/first-fluke/oh-my-agent/commit/05e24d3f0d80c1bd209bd3c803e2f950d10c64bb))


### Bug Fixes

* **ci:** prevent release-please race with sync-manifest workflow ([9135cee](https://github.com/first-fluke/oh-my-agent/commit/9135cee38d4b00c14f21b89a6562894b74303d39))
* **cli:** sync npm readme from root ([1a6112f](https://github.com/first-fluke/oh-my-agent/commit/1a6112fd3ca31fd360bc8fa9beb5d719f26ba1b9))
* **docs:** escape pipe character in curl command for proper markdown table rendering ([4c47f4d](https://github.com/first-fluke/oh-my-agent/commit/4c47f4dbe2dd9c098d212d064ad4c9373486bb68))
* **test:** use dynamic version comparison in metadata test ([3ce8fbf](https://github.com/first-fluke/oh-my-agent/commit/3ce8fbf68951be7e7bdd634ecb37478130c9b19d))


### Refactoring

* **skill:** rename developer-workflow to dev-workflow ([00b019f](https://github.com/first-fluke/oh-my-agent/commit/00b019fd25da33dcfcd2df54941539e89b7afb1a))


### Documentation

* add blank line between badges and language switcher ([4deb9b7](https://github.com/first-fluke/oh-my-agent/commit/4deb9b76351dd151ddaea8ed80043452a93d971d))
* add npm, stars, license, and last-updated badges to all READMEs ([8d799ab](https://github.com/first-fluke/oh-my-agent/commit/8d799ab26948635fb0df1bc4fb3e921d9a528fe2))
* clarify subtitle as 'The Ultimate Agent Orchestrator' ([9de9776](https://github.com/first-fluke/oh-my-agent/commit/9de9776699bde00cb4ba0c05fb12a247db64d556))
* license ([838fb60](https://github.com/first-fluke/oh-my-agent/commit/838fb602da61bfe871f5e9db8fed3afc2f64e734))
* swap Harness/Orchestrator naming (Harness=title, Orchestrator=description) ([6687245](https://github.com/first-fluke/oh-my-agent/commit/6687245d0dc5a063c09ce9674959108e790b7d1e))
* translate 'Agent Orchestrator' in all languages ([25ce948](https://github.com/first-fluke/oh-my-agent/commit/25ce948e08ed38cfa604d4838d17bd154f7e9190))


### Miscellaneous

* sync prompt-manifest.json [skip ci] ([c5ab9c6](https://github.com/first-fluke/oh-my-agent/commit/c5ab9c699f21fb86738b091a682559f55afde2eb))

## [2.2.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.1.0...cli-v2.2.0) (2026-03-13)


### Features

* **cli:** add DevOps preset to install wizard ([e428529](https://github.com/first-fluke/oh-my-agent/commit/e428529010aca69be8d08796afc7b328d747042d))


### Miscellaneous

* sync prompt-manifest.json ([88983ff](https://github.com/first-fluke/oh-my-agent/commit/88983ffc8943afd64c766165419bfc730bd5b88d))

## [2.1.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.0.8...cli-v2.1.0) (2026-03-13)


### Features

* **cli:** restore Claude Code and GitHub Copilot symlink prompt during install ([db93945](https://github.com/first-fluke/oh-my-agent/commit/db93945aa337dae1874ca7de91831720ee4f95b8))
* **cli:** show contextual support message based on star status ([42d7b19](https://github.com/first-fluke/oh-my-agent/commit/42d7b198bc1519ef523d7fa4a1d1d9d7e95497fb))


### Miscellaneous

* sync prompt-manifest.json ([9d51af1](https://github.com/first-fluke/oh-my-agent/commit/9d51af154f70ed30751dab07784b5a926b04b473))

## [2.0.8](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.0.7...cli-v2.0.8) (2026-03-13)


### Documentation

* add Antigravity as first AI IDE in README files ([80b1099](https://github.com/first-fluke/oh-my-agent/commit/80b1099bbf597b5a2506e6e97c1d22b265cb6ab8))


### Miscellaneous

* sync prompt-manifest.json ([7fec362](https://github.com/first-fluke/oh-my-agent/commit/7fec362c7f200ddb47f98e81681a88dcdc8d7de9))

## [2.0.7](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.0.6...cli-v2.0.7) (2026-03-13)


### Refactoring

* vendor-agnostic execution protocol injection ([61fc225](https://github.com/first-fluke/oh-my-agent/commit/61fc2259ec0c5294db9c994ef266d745e722bbbe))


### Miscellaneous

* sync prompt-manifest.json ([8b9ca59](https://github.com/first-fluke/oh-my-agent/commit/8b9ca597c3b3b906a7cdc0854aaf591e8a4e20dc))

## [2.0.6](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.0.5...cli-v2.0.6) (2026-03-13)


### Miscellaneous

* **release:** deprecate legacy npm package ([2b3ae4a](https://github.com/first-fluke/oh-my-agent/commit/2b3ae4a9451627af1e37312cef99919300f6f70b))
* sync prompt-manifest.json ([23d73a6](https://github.com/first-fluke/oh-my-agent/commit/23d73a64683ca207b7e6fe77090ae2ff9c5ebbc9))

## [2.0.5](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.0.4...cli-v2.0.5) (2026-03-13)


### Bug Fixes

* **release:** remove legacy publish lifecycle scripts ([26ac606](https://github.com/first-fluke/oh-my-agent/commit/26ac6061e7b37c8c3e6b021fe270b99fbd38553e))


### Miscellaneous

* sync prompt-manifest.json ([3adacce](https://github.com/first-fluke/oh-my-agent/commit/3adacced034a247cedb0d4a49d8f854adb58a3af))

## [2.0.4](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.0.3...cli-v2.0.4) (2026-03-13)


### Bug Fixes

* **release:** allow legacy publish without license file ([6c69839](https://github.com/first-fluke/oh-my-agent/commit/6c698394b23327bbc7bcff24076d5cc4d4440fcb))


### Miscellaneous

* sync prompt-manifest.json ([87b0e4d](https://github.com/first-fluke/oh-my-agent/commit/87b0e4d1b6c95cb6ca6e491a63133a8361ef7c3f))

## [2.0.3](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.0.2...cli-v2.0.3) (2026-03-13)


### Documentation

* update Claude CLI installation command to official bash script ([2e5e6aa](https://github.com/first-fluke/oh-my-agent/commit/2e5e6aa1ce2ced32c00a94346182ae6ae1af6aa3))


### Miscellaneous

* **main:** release web 0.2.3 ([a36c653](https://github.com/first-fluke/oh-my-agent/commit/a36c653b2a58891da0582ea8a7f2ec767daca722))
* **main:** release web 0.2.3 ([d13385f](https://github.com/first-fluke/oh-my-agent/commit/d13385f2df7936fb86df1115cf4493c4aec27023))
* **release:** publish legacy oh-my-ag package ([320edb2](https://github.com/first-fluke/oh-my-agent/commit/320edb26a0b8e649d3f47a972152d7bede35c1a6))
* sync prompt-manifest.json ([22bc45c](https://github.com/first-fluke/oh-my-agent/commit/22bc45c0c944661044f38e51144f1cef46ec09ce))

## [2.0.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.0.1...cli-v2.0.2) (2026-03-13)


### Bug Fixes

* **ci:** refine release-please publish flow ([1c98953](https://github.com/first-fluke/oh-my-agent/commit/1c989531d7df063bc216634e37871d4c9e05fa24))
* **deps:** sync bun lockfile metadata ([d46dff4](https://github.com/first-fluke/oh-my-agent/commit/d46dff44cbacbf98f93d5aeb0aec34ad5d8e6294))


### Documentation

* update usage command references to usage:anti in CHANGELOG ([d739d2c](https://github.com/first-fluke/oh-my-agent/commit/d739d2cf07bac097cfefdc8e939bb025ebb7599b))
* update usage command to usage:anti across all documentation ([c696920](https://github.com/first-fluke/oh-my-agent/commit/c6969203005ce46eae40d5a3fd0ccea77c0cba84))


### Miscellaneous

* **main:** release web 0.2.2 ([a24121d](https://github.com/first-fluke/oh-my-agent/commit/a24121dfc8f4913ba73a914674826109afdc06e0))
* **main:** release web 0.2.2 ([821d1bb](https://github.com/first-fluke/oh-my-agent/commit/821d1bb7bd9953237be4d5e59def00f3207d6d0f))
* sync prompt-manifest.json ([e3db65d](https://github.com/first-fluke/oh-my-agent/commit/e3db65d410920aba196ba3242a3c39a1215e1c02))
* sync prompt-manifest.json ([43dc2b6](https://github.com/first-fluke/oh-my-agent/commit/43dc2b6b3ac922477acda6e32e7f0fd0e42d9f2b))

## [2.0.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v2.0.0...cli-v2.0.1) (2026-03-13)


### Miscellaneous

* **main:** release web 0.2.1 ([43b65bd](https://github.com/first-fluke/oh-my-agent/commit/43b65bd5bf0201d383cfb2bbc98f7b5c8c15ec42))
* **main:** release web 0.2.1 ([f9fd4b2](https://github.com/first-fluke/oh-my-agent/commit/f9fd4b23fefe9adf5c475ef5d22a706f33192ecb))
* rename project to oh-my-agent ([9d6edbf](https://github.com/first-fluke/oh-my-agent/commit/9d6edbf46e49e14df817f6a5baabfee7719690f2))
* sync prompt-manifest.json ([f04e473](https://github.com/first-fluke/oh-my-agent/commit/f04e473b951988f4e76f0ea7c346a6004d261abe))
* sync prompt-manifest.json ([7969a6f](https://github.com/first-fluke/oh-my-agent/commit/7969a6f4805cf1e043d3d45d21f909d413e378df))

## [2.0.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.29.0...cli-v2.0.0) (2026-03-13)


### ⚠ BREAKING CHANGES

* .agents/ replaces .agent/ as the canonical root directory. Cursor and Antigravity now natively support .agents/, so legacy symlinks (.cursor/skills/, .claude/skills/, .github/skills/) are no longer needed.

### Features

* adopt .agents/ as canonical root with auto-migration ([a2ade10](https://github.com/first-fluke/oh-my-agent/commit/a2ade10bb92be61d2d8f4b433b9f00481a900c56))
* **cli:** add oma command alias ([c7a8a6b](https://github.com/first-fluke/oh-my-agent/commit/c7a8a6b7fd1bdd83b4db64e339bf0ce48a13e746))
* **skills:** apply harness engineering patterns ([f73405a](https://github.com/first-fluke/oh-my-agent/commit/f73405a184aee8a3745154a5df9b242baf8d7d15))


### Bug Fixes

* correct manifest version lookup for release-please key change ([aab419f](https://github.com/first-fluke/oh-my-agent/commit/aab419f07dd21103681e864189cf56d7bb74a964))
* correct release-please extra file paths ([ae0da99](https://github.com/first-fluke/oh-my-agent/commit/ae0da997514a5e727028ccf17c7be070adf64b0c))
* route all non-web commits to cli release ([26c4753](https://github.com/first-fluke/oh-my-agent/commit/26c4753204e62ba950ed8f8f57a5cc71e8db31fe))


### Refactoring

* rename .agent/ to .agents/ as canonical root ([ca3ca3f](https://github.com/first-fluke/oh-my-agent/commit/ca3ca3f658ed3ead256dad96dc1196b92d8a81c6))
* **workflow:** redesign deepinit as harness initializer ([568f332](https://github.com/first-fluke/oh-my-agent/commit/568f3321d37672f8b7430a33ee6b2c9708de36dc))


### Miscellaneous

* **main:** release web 0.2.0 ([5609d11](https://github.com/first-fluke/oh-my-agent/commit/5609d11ed3b19d82cdca9d328e61ff1a1db8d27f))
* **main:** release web 0.2.0 ([d1cc988](https://github.com/first-fluke/oh-my-agent/commit/d1cc988288361588e04846f6c470fb601efe4536))
* sync prompt-manifest.json ([c442789](https://github.com/first-fluke/oh-my-agent/commit/c442789f5850c77ce6f38d23105aadf982432b1c))
* sync prompt-manifest.json ([884fc20](https://github.com/first-fluke/oh-my-agent/commit/884fc20c3197ccbbdc1a32b5fdc3b6f6afe04bd0))
* sync prompt-manifest.json ([82f05bf](https://github.com/first-fluke/oh-my-agent/commit/82f05bf30c1fd5f93bcb1738253e910e8a900021))

## [1.29.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.28.0...cli-v1.29.0) (2026-03-11)


### Features

* switch skills ssot to .agents ([c4b63a2](https://github.com/first-fluke/oh-my-agent/commit/c4b63a295e96aa471cf575495bc048cf0e3cda69))

## [1.28.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.27.0...cli-v1.28.0) (2026-03-11)


### Features

* **cli:** improve agent-facing ergonomics ([ca6661d](https://github.com/first-fluke/oh-my-agent/commit/ca6661d9e66f18868807b3f304ca59927b0af053))

## [1.27.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.26.2...cli-v1.27.0) (2026-03-08)


### Features

* **cli:** add star command for GitHub starring with gh CLI integration ([de28489](https://github.com/first-fluke/oh-my-agent/commit/de28489d3e8cdb185a307060061398148d2a3898))

## [1.26.2](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.26.1...cli-v1.26.2) (2026-03-08)


### Refactoring

* rename terraform-infra-engineer to tf-infra-agent ([3c03852](https://github.com/first-fluke/oh-my-agent/commit/3c03852ef473a5e307ce7d497e15d16bbf89b468))

## [1.26.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.26.0...cli-v1.26.1) (2026-03-08)


### Bug Fixes

* **cli:** correct release-please extra-files paths for root-level manifest ([ecd18f1](https://github.com/first-fluke/oh-my-agent/commit/ecd18f1d333f90d5fc19845fb52d104eeafc2b25))

## [1.26.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.25.1...cli-v1.26.0) (2026-03-08)


### Features

* add brainstorm skill for design-first ideation pipeline ([7fd31b8](https://github.com/first-fluke/oh-my-agent/commit/7fd31b8800046a51121d33ba0dc72e75f713db06))

## [1.25.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.25.0...cli-v1.25.1) (2026-03-04)


### Miscellaneous

* **cli:** bump package version to 1.25.1 ([3bcb4d4](https://github.com/first-fluke/oh-my-agent/commit/3bcb4d4bf09a5d8582b03e89fb7859299200dd06))
* **cli:** update dependencies to latest ([e73285a](https://github.com/first-fluke/oh-my-agent/commit/e73285a2aca442d4c596e2ddcc2b6541e0b210ef))

## [1.25.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.24.0...cli-v1.25.0) (2026-02-19)


### Features

* broaden dashboard file filtering to all markdown files and enhance activity name parsing by removing additional prefixes and suffixes ([513d0ec](https://github.com/first-fluke/oh-my-agent/commit/513d0ec8bc647b0311528f1c3156a3d42631f62a))

## [1.24.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.23.0...cli-v1.24.0) (2026-02-19)


### Features

* **cleanup:** add Gemini directory cleanup with -y flag ([061d193](https://github.com/first-fluke/oh-my-agent/commit/061d193b4f3b20eebf411ae3c190d75de37c6a7d))
* **cli:** add agent:parallel command to replace parallel-run.sh ([1527d6b](https://github.com/first-fluke/oh-my-agent/commit/1527d6b5619c98ba28fbe9a1ea9b7a3466085be2))
* **cli:** add Cursor (.cursor/skills/) support to install, update, doctor ([b699b29](https://github.com/first-fluke/oh-my-agent/commit/b699b299bc2e8e531223ae70db8798ea3881e7a0))
* **cli:** add help and version commands ([cdba845](https://github.com/first-fluke/oh-my-agent/commit/cdba84527627b859723a55d0add1431a0342db29))
* **cli:** add infrastructure skills category with terraform and mise support ([48cae1a](https://github.com/first-fluke/oh-my-agent/commit/48cae1aa3113608b99259b2d8397c80581c1d185))
* **cli:** add multi-CLI symlink support for skills ([dc29b6d](https://github.com/first-fluke/oh-my-agent/commit/dc29b6d23ae4a53aefbd0ac9a16a34437bc28ab6))
* **doctor:** add symlink validation for multi-CLI setup ([1d6fa4f](https://github.com/first-fluke/oh-my-agent/commit/1d6fa4fa51e39ba7beb20c964ce876397b218c6c))
* merge OpenCode/Amp/Codex options and add GitHub Copilot support ([b2e7fa1](https://github.com/first-fluke/oh-my-agent/commit/b2e7fa1d8e6f748cfdf92f351d8f5d72f81eded6))
* split cli/web workspaces and docs release flow ([5609032](https://github.com/first-fluke/oh-my-agent/commit/5609032bf657e4e4d71e0acaa2e319effcdf8a35))
* **update:** auto-update CLI symlinks when updating skills ([fe6a99c](https://github.com/first-fluke/oh-my-agent/commit/fe6a99c6a0ce49ad6355ba0a210271c31d944e30))


### Bug Fixes

* **cli:** fetch reference files during skill installation ([05be60d](https://github.com/first-fluke/oh-my-agent/commit/05be60d19c7738cdb914afc29e7f85dd42c3a294))
* **cli:** use SKILLS registry whitelist for symlink creation ([8f87501](https://github.com/first-fluke/oh-my-agent/commit/8f875015993a011316b4e018a4ae9979b5c518b8))
* OpenCode, Amp, Codex all use .agents/skills/ ([ed4f9bd](https://github.com/first-fluke/oh-my-agent/commit/ed4f9bdf688d69620af22bc27234b0f7f8b0182e))
* resolve user-preferences.yaml by walking up parent directories ([0d1d68b](https://github.com/first-fluke/oh-my-agent/commit/0d1d68b0bd2d6e4922f35005f34f770698f7bdac))
* update Codex skills path from .codex/skills to .agents/skills ([8c30a97](https://github.com/first-fluke/oh-my-agent/commit/8c30a97cbe29d7117aa13322b11acad011a1a03d))


### Refactoring

* rename references to resources and add dynamic file fetching ([7493587](https://github.com/first-fluke/oh-my-agent/commit/7493587fcaff96e9109ca5989932c6fb7b3c9ee2))
* **skills:** rename mise-devops-runner to dev-workflow ([7a34b46](https://github.com/first-fluke/oh-my-agent/commit/7a34b46c44b060afc08c1634e6b66bedb54a5035))


### Miscellaneous

* **main:** release cli 1.15.0 ([5deacf7](https://github.com/first-fluke/oh-my-agent/commit/5deacf780afe674d37f8f8064cbf4b16c9a1477e))
* **main:** release cli 1.15.0 ([1f23594](https://github.com/first-fluke/oh-my-agent/commit/1f23594723e81caf084ef2ae14ed6b41febb1c53))
* **main:** release cli 1.16.0 ([7130613](https://github.com/first-fluke/oh-my-agent/commit/71306130547405288acb1801c0c38ab31a1daf90))
* **main:** release cli 1.16.0 ([ccba318](https://github.com/first-fluke/oh-my-agent/commit/ccba318b0afeeb1e6a9b6a7e9aadeeaad324fa3f))
* **main:** release cli 1.17.0 ([1aefed4](https://github.com/first-fluke/oh-my-agent/commit/1aefed40880be3bceac390d1220833977a48a315))
* **main:** release cli 1.17.0 ([26c70b2](https://github.com/first-fluke/oh-my-agent/commit/26c70b262ac37e0d752d9610d0e29a643ee892c7))
* **main:** release cli 1.18.0 ([4226997](https://github.com/first-fluke/oh-my-agent/commit/4226997393e3dc02b26767a67027c16f564521eb))
* **main:** release cli 1.18.0 ([fec3d99](https://github.com/first-fluke/oh-my-agent/commit/fec3d99344e205945c86853c14a8a858c63f2937))
* **main:** release cli 1.19.0 ([7bde6b6](https://github.com/first-fluke/oh-my-agent/commit/7bde6b6cfcf056c86d37bc8e3b8398b00a8cf7b1))
* **main:** release cli 1.19.0 ([a5c0ce3](https://github.com/first-fluke/oh-my-agent/commit/a5c0ce31feb8c2d18a70fb24b84e3c04bf91a8f3))
* **main:** release cli 1.20.0 ([6eb44db](https://github.com/first-fluke/oh-my-agent/commit/6eb44dbb6e76a1290c6606dcf12d94a4453793d2))
* **main:** release cli 1.20.0 ([18109b2](https://github.com/first-fluke/oh-my-agent/commit/18109b22d8ac23ad1499ec42390c111912eebbc7))
* **main:** release cli 1.20.1 ([ef2c038](https://github.com/first-fluke/oh-my-agent/commit/ef2c03846271c392b7e578ad404415a459d0bae2))
* **main:** release cli 1.20.1 ([35eb769](https://github.com/first-fluke/oh-my-agent/commit/35eb769a556c34bfa4a5bbef2f56daec6c7ec997))
* **main:** release cli 1.21.0 ([cb2094f](https://github.com/first-fluke/oh-my-agent/commit/cb2094ff1fbeb6a57a6522375ee2db5141e0ecb5))
* **main:** release cli 1.21.0 ([306d85b](https://github.com/first-fluke/oh-my-agent/commit/306d85b67cc48e5319b26c911a746efaf7810d0d))
* **main:** release cli 1.21.1 ([511309d](https://github.com/first-fluke/oh-my-agent/commit/511309d3f69884ca85c4193678816d826efadb0c))
* **main:** release cli 1.21.1 ([cd453d6](https://github.com/first-fluke/oh-my-agent/commit/cd453d631f3232c3c1820239531100a693e92bf0))
* update CLI hints to show shared directories ([c0e78a2](https://github.com/first-fluke/oh-my-agent/commit/c0e78a221ab1a297affb9c91a9690efbf5978360))
* version sync 1.23.0 ([6d09e9a](https://github.com/first-fluke/oh-my-agent/commit/6d09e9ab5dd4209c4e957210da0b511f2c943a58))

## [1.21.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.21.0...cli-v1.21.1) (2026-02-15)


### Bug Fixes

* resolve user-preferences.yaml by walking up parent directories ([0d1d68b](https://github.com/first-fluke/oh-my-agent/commit/0d1d68b0bd2d6e4922f35005f34f770698f7bdac))

## [1.21.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.20.1...cli-v1.21.0) (2026-02-12)


### Features

* **cli:** add agent:parallel command to replace parallel-run.sh ([1527d6b](https://github.com/first-fluke/oh-my-agent/commit/1527d6b5619c98ba28fbe9a1ea9b7a3466085be2))

## [1.20.1](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.20.0...cli-v1.20.1) (2026-02-12)


### Bug Fixes

* **cli:** use SKILLS registry whitelist for symlink creation ([8f87501](https://github.com/first-fluke/oh-my-agent/commit/8f875015993a011316b4e018a4ae9979b5c518b8))

## [1.20.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.19.0...cli-v1.20.0) (2026-02-11)


### Features

* **cli:** add Cursor (.cursor/skills/) support to install, update, doctor ([b699b29](https://github.com/first-fluke/oh-my-agent/commit/b699b299bc2e8e531223ae70db8798ea3881e7a0))

## [1.19.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.18.0...cli-v1.19.0) (2026-02-11)


### Features

* merge OpenCode/Amp/Codex options and add GitHub Copilot support ([b2e7fa1](https://github.com/first-fluke/oh-my-agent/commit/b2e7fa1d8e6f748cfdf92f351d8f5d72f81eded6))


### Bug Fixes

* OpenCode, Amp, Codex all use .agents/skills/ ([ed4f9bd](https://github.com/first-fluke/oh-my-agent/commit/ed4f9bdf688d69620af22bc27234b0f7f8b0182e))
* update Codex skills path from .codex/skills to .agents/skills ([8c30a97](https://github.com/first-fluke/oh-my-agent/commit/8c30a97cbe29d7117aa13322b11acad011a1a03d))


### Miscellaneous

* update CLI hints to show shared directories ([c0e78a2](https://github.com/first-fluke/oh-my-agent/commit/c0e78a221ab1a297affb9c91a9690efbf5978360))

## [1.18.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.17.0...cli-v1.18.0) (2026-02-11)


### Features

* **cleanup:** add Gemini directory cleanup with -y flag ([061d193](https://github.com/first-fluke/oh-my-agent/commit/061d193b4f3b20eebf411ae3c190d75de37c6a7d))

## [1.17.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.16.0...cli-v1.17.0) (2026-02-11)


### Features

* **cli:** add help and version commands ([cdba845](https://github.com/first-fluke/oh-my-agent/commit/cdba84527627b859723a55d0add1431a0342db29))
* **doctor:** add symlink validation for multi-CLI setup ([1d6fa4f](https://github.com/first-fluke/oh-my-agent/commit/1d6fa4fa51e39ba7beb20c964ce876397b218c6c))
* **update:** auto-update CLI symlinks when updating skills ([fe6a99c](https://github.com/first-fluke/oh-my-agent/commit/fe6a99c6a0ce49ad6355ba0a210271c31d944e30))

## [1.16.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.15.0...cli-v1.16.0) (2026-02-11)


### Features

* **cli:** add multi-CLI symlink support for skills ([dc29b6d](https://github.com/first-fluke/oh-my-agent/commit/dc29b6d23ae4a53aefbd0ac9a16a34437bc28ab6))

## [1.15.0](https://github.com/first-fluke/oh-my-agent/compare/cli-v1.14.1...cli-v1.15.0) (2026-02-09)


### Features

* split cli/web workspaces and docs release flow ([5609032](https://github.com/first-fluke/oh-my-agent/commit/5609032bf657e4e4d71e0acaa2e319effcdf8a35))
