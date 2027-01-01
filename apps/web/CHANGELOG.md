# Changelog

## [21.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v20.13.2...web-v21.0.0) (2027-01-01)


### ⚠ BREAKING CHANGES

* retire root installer and action paths after the workspace move ([#2002](https://github.com/first-fluke/oh-my-agent/issues/2002))

### Refactoring

* retire root installer and action paths after the workspace move ([#2002](https://github.com/first-fluke/oh-my-agent/issues/2002)) ([e6d8a50](https://github.com/first-fluke/oh-my-agent/commit/e6d8a506364a573d803a2aee0ea6b564805b5e08))

## [20.13.2](https://github.com/first-fluke/oh-my-agent/compare/web-v20.13.1...web-v20.13.2) (2027-01-01)


### Refactoring

* organize applications and shared hook logic into Bun workspaces ([#1996](https://github.com/first-fluke/oh-my-agent/issues/1996)) ([e37a3cd](https://github.com/first-fluke/oh-my-agent/commit/e37a3cde20b49db16e979b3e7f4849d059d8d7f6))

## [20.13.1](https://github.com/first-fluke/oh-my-agent/compare/web-v20.13.0...web-v20.13.1) (2027-01-01)


### Bug Fixes

* **update:** repair commands that lead to a removed workflow file ([#1993](https://github.com/first-fluke/oh-my-agent/issues/1993)) ([c43be8c](https://github.com/first-fluke/oh-my-agent/commit/c43be8c892af74cbf0ec4dbeef76371b61c88c35))

## [20.13.0](https://github.com/first-fluke/oh-my-agent/compare/web-v20.12.2...web-v20.13.0) (2027-01-01)


### Features

* **link:** turn off Claude Code's own commit trailer and pull request line ([#1990](https://github.com/first-fluke/oh-my-agent/issues/1990)) ([95ce5fd](https://github.com/first-fluke/oh-my-agent/commit/95ce5fd4f1dc0d20b796b464e3fec37698b4306d))

## [20.12.2](https://github.com/first-fluke/oh-my-agent/compare/web-v20.12.1...web-v20.12.2) (2026-12-29)


### Bug Fixes

* **cli:** warn that the commands for real links undo what was written into the files ([#1950](https://github.com/first-fluke/oh-my-agent/issues/1950)) ([ab369c0](https://github.com/first-fluke/oh-my-agent/commit/ab369c04eb688023b721f4fcb410b1f2117f1c5c))


### Performance

* **hooks:** stop waiting for checks after a shell command ([#1938](https://github.com/first-fluke/oh-my-agent/issues/1938)) ([b466f5d](https://github.com/first-fluke/oh-my-agent/commit/b466f5dc3efdd8e4e1231c2cc7aee872a146dc73))

## [20.12.1](https://github.com/first-fluke/oh-my-agent/compare/web-v20.12.0...web-v20.12.1) (2026-12-29)


### Bug Fixes

* **cli:** install on Windows where a folder is a link in Git ([#1943](https://github.com/first-fluke/oh-my-agent/issues/1943)) ([0648806](https://github.com/first-fluke/oh-my-agent/commit/06488064270a837b0d0a205faf893287568e26f4))

## [20.12.0](https://github.com/first-fluke/oh-my-agent/compare/web-v20.11.1...web-v20.12.0) (2026-12-28)


### Features

* **memory:** share scoped handoffs across devices through a private gateway ([#1894](https://github.com/first-fluke/oh-my-agent/issues/1894)) ([b6b051c](https://github.com/first-fluke/oh-my-agent/commit/b6b051c37606eba874277d8c8e19b31e953c3972))

## [20.11.1](https://github.com/first-fluke/oh-my-agent/compare/web-v20.11.0...web-v20.11.1) (2026-12-28)


### Bug Fixes

* **skills:** remove SSL-lite boilerplate from skills and obsolete paper citation ([#1881](https://github.com/first-fluke/oh-my-agent/issues/1881)) ([0921c72](https://github.com/first-fluke/oh-my-agent/commit/0921c727dbb9b4e1be00815a4a896e5f18a76f2e))

## [20.11.0](https://github.com/first-fluke/oh-my-agent/compare/web-v20.10.6...web-v20.11.0) (2026-12-27)


### Features

* **cli:** add lightweight opt-in serena code-intelligence provider ([#1874](https://github.com/first-fluke/oh-my-agent/issues/1874)) ([a87bc65](https://github.com/first-fluke/oh-my-agent/commit/a87bc65b9a0f79f0d9e7725ef3f23a1ab08c3814))

## [20.10.6](https://github.com/first-fluke/oh-my-agent/compare/web-v20.10.5...web-v20.10.6) (2026-12-27)


### Performance

* **hooks:** let an agent wait less for the hooks around a command ([#1811](https://github.com/first-fluke/oh-my-agent/issues/1811)) ([2f9e0e4](https://github.com/first-fluke/oh-my-agent/commit/2f9e0e48d08dc090fbc28d4d0ccb27294b5efc61))

## [20.10.5](https://github.com/first-fluke/oh-my-agent/compare/web-v20.10.4...web-v20.10.5) (2026-12-27)


### Documentation

* **code:** update documentation for oma-code 0.3.3 ([#1804](https://github.com/first-fluke/oh-my-agent/issues/1804)) ([d162794](https://github.com/first-fluke/oh-my-agent/commit/d162794b86d847e871c8ef5b1beaee1ae8291f4c))

## [20.10.4](https://github.com/first-fluke/oh-my-agent/compare/web-v20.10.3...web-v20.10.4) (2026-12-27)


### Bug Fixes

* **hooks:** notice what a command changes in large repositories ([#1796](https://github.com/first-fluke/oh-my-agent/issues/1796)) ([a236a12](https://github.com/first-fluke/oh-my-agent/commit/a236a12aa59cc758ef1b79789855c4b453a3bd62))

## [20.10.3](https://github.com/first-fluke/oh-my-agent/compare/web-v20.10.2...web-v20.10.3) (2026-12-26)


### Documentation

* **code:** say what the price in the trial with an agent is ([#1774](https://github.com/first-fluke/oh-my-agent/issues/1774)) ([bf99e58](https://github.com/first-fluke/oh-my-agent/commit/bf99e58e307cdfef9e6937fdcff481916c61233b))

## [20.10.2](https://github.com/first-fluke/oh-my-agent/compare/web-v20.10.1...web-v20.10.2) (2026-12-26)


### Documentation

* **code:** say what a small trial with an agent showed ([#1773](https://github.com/first-fluke/oh-my-agent/issues/1773)) ([0e94f82](https://github.com/first-fluke/oh-my-agent/commit/0e94f823d19838177fc695cf1e5ccd66624f5014))

## [20.10.1](https://github.com/first-fluke/oh-my-agent/compare/web-v20.10.0...web-v20.10.1) (2026-12-26)


### Documentation

* **web:** bring the translated pages about hooks up to date ([#1764](https://github.com/first-fluke/oh-my-agent/issues/1764)) ([eb6e0ab](https://github.com/first-fluke/oh-my-agent/commit/eb6e0ab7b7574bd12fb4988e92b1241b4085c6c9))
* **web:** close the last gaps in the translated pages ([#1765](https://github.com/first-fluke/oh-my-agent/issues/1765)) ([77516f2](https://github.com/first-fluke/oh-my-agent/commit/77516f29dcdf34e95b80983e4500f075dc98fd07))

## [20.10.0](https://github.com/first-fluke/oh-my-agent/compare/web-v20.9.3...web-v20.10.0) (2026-12-26)


### Features

* **hooks:** tell the agent of new errors after a shell command ([#1758](https://github.com/first-fluke/oh-my-agent/issues/1758)) ([d97e5db](https://github.com/first-fluke/oh-my-agent/commit/d97e5dbe15d706c1445523cf270863cc1f9620fa))

## [20.9.3](https://github.com/first-fluke/oh-my-agent/compare/web-v20.9.2...web-v20.9.3) (2026-12-26)


### Documentation

* **web:** bring the translated guides up to date ([#1756](https://github.com/first-fluke/oh-my-agent/issues/1756)) ([c99be34](https://github.com/first-fluke/oh-my-agent/commit/c99be34572bc2f134b5965c626e970b81f9aa393))
* **web:** bring the translated setup pages up to date ([#1751](https://github.com/first-fluke/oh-my-agent/issues/1751)) ([150d46e](https://github.com/first-fluke/oh-my-agent/commit/150d46e36f52103ff8eb51a63ad62722b24f529f))

## [20.9.2](https://github.com/first-fluke/oh-my-agent/compare/web-v20.9.1...web-v20.9.2) (2026-12-26)


### Bug Fixes

* **hooks:** see the work inside of a word before a search is refused ([#1747](https://github.com/first-fluke/oh-my-agent/issues/1747)) ([aa802db](https://github.com/first-fluke/oh-my-agent/commit/aa802dba75757e51f3e16c36bdc34632a2af41eb))


### Documentation

* **code:** update comparison with Serena running Pyright for Python ([#1748](https://github.com/first-fluke/oh-my-agent/issues/1748)) ([68ec04c](https://github.com/first-fluke/oh-my-agent/commit/68ec04cf3dcae662d066ed19aefd7c8477623c4f))

## [20.9.1](https://github.com/first-fluke/oh-my-agent/compare/web-v20.9.0...web-v20.9.1) (2026-12-26)


### Documentation

* **cli:** translate the pages about rechecks, notes and restore ([#1734](https://github.com/first-fluke/oh-my-agent/issues/1734)) ([f0bbf86](https://github.com/first-fluke/oh-my-agent/commit/f0bbf8606bfcbd2fc1151abebb1cebebe6e2b768))

## [20.9.0](https://github.com/first-fluke/oh-my-agent/compare/web-v20.8.3...web-v20.9.0) (2026-12-26)


### Features

* **cli:** run a check that failed in a sandbox once more outside of it ([#1735](https://github.com/first-fluke/oh-my-agent/issues/1735)) ([e5e3426](https://github.com/first-fluke/oh-my-agent/commit/e5e3426b059f15aecb94ae9567c9acaeebaba87b))

## [20.8.3](https://github.com/first-fluke/oh-my-agent/compare/web-v20.8.2...web-v20.8.3) (2026-12-26)


### Bug Fixes

* **cli:** let checks and later claims decide about delivered files ([#1729](https://github.com/first-fluke/oh-my-agent/issues/1729)) ([faaa638](https://github.com/first-fluke/oh-my-agent/commit/faaa6382b6745c27c6f6cefc5bbb94679ad251ee))

## [20.8.2](https://github.com/first-fluke/oh-my-agent/compare/web-v20.8.1...web-v20.8.2) (2026-12-26)


### Bug Fixes

* **cli:** send planning agents to a command that exists ([#1712](https://github.com/first-fluke/oh-my-agent/issues/1712)) ([2b8e8d0](https://github.com/first-fluke/oh-my-agent/commit/2b8e8d0f76e89da3ed771596dafb5a6d6751f885))

## [20.8.1](https://github.com/first-fluke/oh-my-agent/compare/web-v20.8.0...web-v20.8.1) (2026-12-26)


### Documentation

* **cli:** describe rechecks, notes and restore ([#1702](https://github.com/first-fluke/oh-my-agent/issues/1702)) ([9f50a1d](https://github.com/first-fluke/oh-my-agent/commit/9f50a1d771fb293bbc2a87f89effe8b08fcfd736))
* **code:** compare oma-code with Serena and Gortex ([#1700](https://github.com/first-fluke/oh-my-agent/issues/1700)) ([4b0a215](https://github.com/first-fluke/oh-my-agent/commit/4b0a215c0424adb5cf3a4b19477fa7b9600ea258))

## [20.8.0](https://github.com/first-fluke/oh-my-agent/compare/web-v20.7.0...web-v20.8.0) (2026-12-26)


### Features

* **cli:** let a claim say what blocks it and what is only a note ([#1694](https://github.com/first-fluke/oh-my-agent/issues/1694)) ([100c903](https://github.com/first-fluke/oh-my-agent/commit/100c90362fee33b7626ad84ed850b00fc6fd3ef9))


### Bug Fixes

* **cli:** leave a file that another run has claimed, and remove old copies ([#1695](https://github.com/first-fluke/oh-my-agent/issues/1695)) ([49c0552](https://github.com/first-fluke/oh-my-agent/commit/49c0552d4dceb3a173efe868c3b298ec265ae6e4))

## [20.7.0](https://github.com/first-fluke/oh-my-agent/compare/web-v20.6.0...web-v20.7.0) (2026-12-26)


### Features

* **cli:** bring back a delivered file as it was claimed ([#1690](https://github.com/first-fluke/oh-my-agent/issues/1690)) ([f4be1ec](https://github.com/first-fluke/oh-my-agent/commit/f4be1ec9021c5b37ddbe28d6b993d5ea3b1ffaca))

## [20.6.0](https://github.com/first-fluke/oh-my-agent/compare/web-v20.5.2...web-v20.6.0) (2026-12-26)


### Features

* **cli:** run missing and outdated checks before an agent has to work again ([#1683](https://github.com/first-fluke/oh-my-agent/issues/1683)) ([74249e3](https://github.com/first-fluke/oh-my-agent/commit/74249e3d1734462db3ee0b92874931381d362a73))

## [20.5.2](https://github.com/first-fluke/oh-my-agent/compare/web-v20.5.1...web-v20.5.2) (2026-12-26)


### Bug Fixes

* **cli:** name the delivered file that changed, and print only JSON from verify ([#1668](https://github.com/first-fluke/oh-my-agent/issues/1668)) ([20b2761](https://github.com/first-fluke/oh-my-agent/commit/20b2761c8eab46757133e130e9a3449447d64d43))

## [20.5.1](https://github.com/first-fluke/oh-my-agent/compare/web-v20.5.0...web-v20.5.1) (2026-12-26)


### Documentation

* **code:** say that oma-code brings its compilers along ([#1648](https://github.com/first-fluke/oh-my-agent/issues/1648)) ([c733aa3](https://github.com/first-fluke/oh-my-agent/commit/c733aa3e81bb5b0b4171d8adaf9b6cc47965400f))

## [20.5.0](https://github.com/first-fluke/oh-my-agent/compare/web-v20.4.0...web-v20.5.0) (2026-12-26)


### Features

* **skills:** measure a workflow like a skill ([#1542](https://github.com/first-fluke/oh-my-agent/issues/1542)) ([a7ae29f](https://github.com/first-fluke/oh-my-agent/commit/a7ae29fe82b20c1f468ae703fa384978b71e278f))

## [20.4.0](https://github.com/first-fluke/oh-my-agent/compare/web-v20.3.1...web-v20.4.0) (2026-12-26)


### Features

* **qa:** add oma test-smells command ([#1541](https://github.com/first-fluke/oh-my-agent/issues/1541)) ([3bb9dc9](https://github.com/first-fluke/oh-my-agent/commit/3bb9dc910adb63e549e9197eec3d76644d6e0ed5))

## [20.3.1](https://github.com/first-fluke/oh-my-agent/compare/web-v20.3.0...web-v20.3.1) (2026-12-25)


### Documentation

* **code:** document oma-code 0.2.3 benchmark results ([#1549](https://github.com/first-fluke/oh-my-agent/issues/1549)) ([96411ab](https://github.com/first-fluke/oh-my-agent/commit/96411ab0f1e0ad4c41fe8af909d0f1900c3fb41a))

## [20.3.0](https://github.com/first-fluke/oh-my-agent/compare/web-v20.2.0...web-v20.3.0) (2026-12-25)


### Features

* **workflows:** move workflow sources into .agents/skills ([#1544](https://github.com/first-fluke/oh-my-agent/issues/1544)) ([4c896b6](https://github.com/first-fluke/oh-my-agent/commit/4c896b61dbcd4477f66fffa92c18c817901afc6d))

## [20.2.0](https://github.com/first-fluke/oh-my-agent/compare/web-v20.1.0...web-v20.2.0) (2026-12-25)


### Features

* **hooks:** consolidate global hook wrapper into single OMA_HOME copy ([#1543](https://github.com/first-fluke/oh-my-agent/issues/1543)) ([d646c5d](https://github.com/first-fluke/oh-my-agent/commit/d646c5d81f3c4190d2e516ff6da13bac7a157893))

## [20.1.0](https://github.com/first-fluke/oh-my-agent/compare/web-v20.0.2...web-v20.1.0) (2026-12-25)


### Features

* **skills:** keep skills and workflows only in .agents ([0a88eaf](https://github.com/first-fluke/oh-my-agent/commit/0a88eaf7b2076ab14eddd3708d2e1bbee9107155))

## [20.0.2](https://github.com/first-fluke/oh-my-agent/compare/web-v20.0.1...web-v20.0.2) (2026-12-25)


### Bug Fixes

* **mcp:** take a server out of your agent programs when it leaves .agents/mcp.json ([d34399c](https://github.com/first-fluke/oh-my-agent/commit/d34399c0f184ccff7c40761d2d50eebbb8a4510c))

## [20.0.1](https://github.com/first-fluke/oh-my-agent/compare/web-v20.0.0...web-v20.0.1) (2026-12-25)


### Bug Fixes

* **cli:** let oma describe take --json like every other JSON command ([d86a25d](https://github.com/first-fluke/oh-my-agent/commit/d86a25d67abc260ea0b44e2441dec79f54fe62ce))
* **docs:** show bold text in the Korean, Japanese and Chinese docs ([6c67787](https://github.com/first-fluke/oh-my-agent/commit/6c6778705c61b59161f22a236b4500f44279c692))

## [20.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v19.6.3...web-v20.0.0) (2026-12-25)


### ⚠ BREAKING CHANGES

* **code:** Questions about symbols work in TypeScript, JavaScript, Python and Dart. In other languages agents search the text. To keep Serena, add it to your agent yourself, under another name than `serena`. The commands `oma serena setup` and `oma serena reaper` are gone.

### Features

* **code:** replace Serena with OMA's own oma-code ([8a7c75b](https://github.com/first-fluke/oh-my-agent/commit/8a7c75b604365562faf37ba68172c648cc3fdcc7))

## [19.6.3](https://github.com/first-fluke/oh-my-agent/compare/web-v19.6.2...web-v19.6.3) (2026-12-25)


### Bug Fixes

* **agent:** review the committed changes of the branch with --no-uncommitted ([04d60ef](https://github.com/first-fluke/oh-my-agent/commit/04d60eff25bf938c2a218a7eb1c3febd9e6a780b))
* **agent:** start reviewers in a mode that changes no file ([b18086c](https://github.com/first-fluke/oh-my-agent/commit/b18086ce0dc950a1765d916f2f29c21e06fb07cc))
* **agent:** start spawned reviewers in a mode that changes no file ([8c634d9](https://github.com/first-fluke/oh-my-agent/commit/8c634d9eefe15207e52654c74fffc581de60b546))
* **codex:** name the setting for reports in a Codex session of the user ([905fd5e](https://github.com/first-fluke/oh-my-agent/commit/905fd5e23b34f3c3b1e16a928a3071cb3f2ea8aa))
* **install:** put a global installation where Claude Code and Codex look for it ([4d3ac3b](https://github.com/first-fluke/oh-my-agent/commit/4d3ac3bed8be775ff6ed89f32ab7884e560a9abd))

## [19.6.2](https://github.com/first-fluke/oh-my-agent/compare/web-v19.6.1...web-v19.6.2) (2026-12-25)


### Bug Fixes

* **hooks:** let the background CLI update run again ([df1084c](https://github.com/first-fluke/oh-my-agent/commit/df1084c7aa83e9c28a073791dfc6061c65057dd2))

## [19.6.1](https://github.com/first-fluke/oh-my-agent/compare/web-v19.6.0...web-v19.6.1) (2026-12-25)


### Bug Fixes

* **agent:** a Codex agent that OMA starts can finish its task ([40ba141](https://github.com/first-fluke/oh-my-agent/commit/40ba1410514b48530655a067f8f291c27db1f8cd))
* **cli:** repair small faults in checks, sessions, skill hints and texts ([df1c396](https://github.com/first-fluke/oh-my-agent/commit/df1c39614b75efc60706e547c44a1b0ae7460091))
* repair small faults in slides, pictures, docs checks and hooks ([286a307](https://github.com/first-fluke/oh-my-agent/commit/286a307397905796d8c81b46db91dd8117f12a22))


### Documentation

* say what the commands do today ([7a1fb1f](https://github.com/first-fluke/oh-my-agent/commit/7a1fb1f31a94b8ee4cfbaea405a787d30f761003))

## [19.6.0](https://github.com/first-fluke/oh-my-agent/compare/web-v19.5.0...web-v19.6.0) (2026-12-25)


### Features

* **hooks:** the Stop hook asks once for the decisions a run has not recorded ([970e734](https://github.com/first-fluke/oh-my-agent/commit/970e734125bed25ea92fe2ee4612b15a78e1f250))
* **image:** change one thing in a picture with oma image edit ([d050681](https://github.com/first-fluke/oh-my-agent/commit/d050681b27ad3ec41d83beb28b4adefa4f28a386))
* **market:** ask before last30days is installed ([31111d5](https://github.com/first-fluke/oh-my-agent/commit/31111d51292fd230ad51fc7ef6e8bc1b0828698b))
* **run:** give each task of a plan a folder, and merge the finished ones after a yes ([fd2bee1](https://github.com/first-fluke/oh-my-agent/commit/fd2bee13163358860d3494559bbeb2fb3ddbc290))
* **verify:** run the stack checks of what an engineer changed ([6033fbb](https://github.com/first-fluke/oh-my-agent/commit/6033fbb4b34e288524616668907569de7f955bbc))


### Bug Fixes

* **image:** a run never replaces a manifest.json that is already there ([8f4280c](https://github.com/first-fluke/oh-my-agent/commit/8f4280c8b97bb5603dae2d91ab268b809d14b464))
* repair more small faults found beside the review ([593696d](https://github.com/first-fluke/oh-my-agent/commit/593696d2834baf4005b9dcba8a80d731e58ab26a))


### Documentation

* **i18n:** the translations no longer describe the removed oma diagram ([3a4b1a3](https://github.com/first-fluke/oh-my-agent/commit/3a4b1a3dc0c4dbc7c2bfd20efe6f4197af5ddb10))
* **models:** the full example works, and the guide names the required fields ([ee789ea](https://github.com/first-fluke/oh-my-agent/commit/ee789ea373333ced7c1b9ca3797ab387308cb457))
* **work:** say which checks finish a multi-agent project or a bug fix ([26d9844](https://github.com/first-fluke/oh-my-agent/commit/26d984466ebe867db06587e925088f785a1ec5b9))

## [19.5.0](https://github.com/first-fluke/oh-my-agent/compare/web-v19.4.0...web-v19.5.0) (2026-12-25)


### Features

* **goal:** oma goal cycle says whether a review round is left ([8bef58a](https://github.com/first-fluke/oh-my-agent/commit/8bef58a56c356b0cde257b0fbddc4185bc3294f8))
* **hooks:** a reviewing role can no longer edit the project ([b11d527](https://github.com/first-fluke/oh-my-agent/commit/b11d527b226440fe053fb115880e6dd412adff5d))
* **image:** say what each image service can do in oma image doctor ([c6f585d](https://github.com/first-fluke/oh-my-agent/commit/c6f585df491853c86a043b0b4bc9b7fb2a97277a))
* **skills:** let the check of an evaluation task read the answer ([cc0b019](https://github.com/first-fluke/oh-my-agent/commit/cc0b01942ccfe7e4e08d4eba7971cd2c04e36400))
* **slide:** the text of an exported PPTX can be edited ([99c7423](https://github.com/first-fluke/oh-my-agent/commit/99c74235ed7d56889efb9d7230612aeb833af4ce))


### Bug Fixes

* **doctor:** report the skills that the plugin and oma install both bring ([1cfd292](https://github.com/first-fluke/oh-my-agent/commit/1cfd2927767753aa5e5ce5992c7261921f9828e4))
* repair the small faults that turned up beside other findings ([395d68c](https://github.com/first-fluke/oh-my-agent/commit/395d68c19acb10953034a28dab7f78b65830302d))
* **skills:** let a skill be as short as it can be ([75523ce](https://github.com/first-fluke/oh-my-agent/commit/75523cec03e467f7918c90cf98f496c76d06b99a))
* **skills:** outside skills run at the version that was read, not at the newest one ([e1549d7](https://github.com/first-fluke/oh-my-agent/commit/e1549d76d4c3847c2f5b62532079030fc03545d5))
* **workflows:** a run has one session number ([14b1dde](https://github.com/first-fluke/oh-my-agent/commit/14b1dde86ab6ff79962bd5215ac3586a3052037a))

## [19.4.0](https://github.com/first-fluke/oh-my-agent/compare/web-v19.3.0...web-v19.4.0) (2026-12-25)


### Features

* **codex:** let Codex list skills with their descriptions again ([f510db1](https://github.com/first-fluke/oh-my-agent/commit/f510db12f827f97c7d742589a2d2e368dfbadaf3))
* **mcp:** write a server with an address for every host in its form ([5b1d125](https://github.com/first-fluke/oh-my-agent/commit/5b1d125673fd5cacbf0a0e5192be91742d4c65a2))
* **oma-mode:** an engineer role takes a change that needs several skills ([a43994d](https://github.com/first-fluke/oh-my-agent/commit/a43994d45e777bd0ec0249dcf78e6395e11aa359))
* **plugin:** offer the workflow commands from the first session ([29c577e](https://github.com/first-fluke/oh-my-agent/commit/29c577e1249560258fb06b5ebc5ad75615f4a183))
* **stack:** find a project's languages and frameworks with oma stack detect ([d059462](https://github.com/first-fluke/oh-my-agent/commit/d05946276d7a93d604e12d70ed5fee536f2c36f8))
* **ultrawork:** a check shows that each due review ran on its own ([60dae74](https://github.com/first-fluke/oh-my-agent/commit/60dae740b18dc252c7cac544f922215302e32314))
* **voice:** oma voice say and transcribe make files over Voicebox or VoiceStudio ([69b5828](https://github.com/first-fluke/oh-my-agent/commit/69b58283db4d12bde53c895880da42ae1df6d04d))


### Bug Fixes

* **cursor:** hooks and roles also run in its new terminal program ([70976b2](https://github.com/first-fluke/oh-my-agent/commit/70976b29dbb7cd842121f5d24b56832aec2f319d))
* **ultrawork:** the size and the kind of a change decide which of the ten reviews run ([456e93d](https://github.com/first-fluke/oh-my-agent/commit/456e93de9d890e95e1f032ef5b94420ff343ae6d))


### Refactoring

* **oma-mode:** one table picks the route, and every round runs every check ([d0fdcba](https://github.com/first-fluke/oh-my-agent/commit/d0fdcbadfb8ada1405b72e1ce7ee9cf722dbe6f4))
* **review:** /review uses the checklist of oma-qa and says where its report is ([68d21ca](https://github.com/first-fluke/oh-my-agent/commit/68d21ca7233cc2f2a669e7214fed78d17514fe5c))

## [19.3.0](https://github.com/first-fluke/oh-my-agent/compare/web-v19.2.0...web-v19.3.0) (2026-12-24)


### Features

* **oma-mode:** a judge role decides completion, and a sixth judgment fails ([820d3fd](https://github.com/first-fluke/oh-my-agent/commit/820d3fdf8df33e49ffe23bb79731c85e66cc9531))


### Bug Fixes

* **image:** make one picture with one vendor, and name what it costs ([87648c0](https://github.com/first-fluke/oh-my-agent/commit/87648c0a1bf33fa28ab6b7f773d446b2023eb7e8))


### Refactoring

* **oma-slide:** the first slide needs half as much reading ([d2a885b](https://github.com/first-fluke/oh-my-agent/commit/d2a885b1590f0da7839417e36edf9b39fe61a55b))
* **skills:** the shared documents keep what only OMA knows ([712b7f9](https://github.com/first-fluke/oh-my-agent/commit/712b7f9daeb9251711b566d00db8908707fe8a2a))
* **workflows:** /debug, /plan and /brainstorm start from their skill and keep only the order ([a1c78f5](https://github.com/first-fluke/oh-my-agent/commit/a1c78f5796a5ce746d7f23ce5909d873af9144d1))

## [19.2.0](https://github.com/first-fluke/oh-my-agent/compare/web-v19.1.0...web-v19.2.0) (2026-12-24)


### Features

* **code:** oma code hotspots ranks the code to refactor first ([571684c](https://github.com/first-fluke/oh-my-agent/commit/571684c6e9a7c0ce71b268933008d13c4754e161))
* **documents:** read Office files, and read Korean and English scans without a server ([9c7cd9d](https://github.com/first-fluke/oh-my-agent/commit/9c7cd9d32faf8f79f4ed2525e94e28c736080713))
* **observability:** show how slow, how big and how faulty the model calls of an app are ([7ac3062](https://github.com/first-fluke/oh-my-agent/commit/7ac3062f4fe4663233ed1d7f57c5487c87e2e134))
* **skills:** compare two texts of a skill, also on tasks with real work ([3549129](https://github.com/first-fluke/oh-my-agent/commit/3549129155732b82e0d3c121653301afc82c4eb4))
* **verify:** check what refactor, db, docs, terraform and architecture work leaves behind ([be00fe0](https://github.com/first-fluke/oh-my-agent/commit/be00fe08fcea62dabdf9ff559ae81da7ca7d8935))


### Bug Fixes

* **claude:** ask again before bun run and bunx tsx ([b1f56cb](https://github.com/first-fluke/oh-my-agent/commit/b1f56cb00f3fb691108404372432e43e0b7c3c94))
* **docs:** say that OMA is not measured yet instead of ranking it first ([fcb522a](https://github.com/first-fluke/oh-my-agent/commit/fcb522ad98745d6b14e7e284b30e6bb18311fecb))
* **hooks:** end or pause a workflow when the user says so ([5189c8f](https://github.com/first-fluke/oh-my-agent/commit/5189c8f4edb1b837fa616cc6e5e9d7a985ac0279))
* **hooks:** guards stop filters and quoted text no more, and let reviewers run ([0f5f984](https://github.com/first-fluke/oh-my-agent/commit/0f5f984c71f1808bf4b8d95d187617864d4defef))
* **hooks:** start, end and hint by what the prompt asks ([4f43369](https://github.com/first-fluke/oh-my-agent/commit/4f433690da833cbe452356cff3f7df01f68fd17f))
* **skills:** explanations and architecture work also search while the code search tool is down ([5561ca2](https://github.com/first-fluke/oh-my-agent/commit/5561ca2ff8e49b41256290dbcd62d03c85cb8ca9))
* **skills:** history commands no longer download old files one by one ([350ffb1](https://github.com/first-fluke/oh-my-agent/commit/350ffb13faf29733d5bb7b9bec16472876e558f0))
* **ultrawork:** every phase ends at a limit, and the workflow is /work plus ten reviews ([783fecc](https://github.com/first-fluke/oh-my-agent/commit/783fecc5107521a9e84cf82dccb36fe69120bc58))
* **video:** put the narration and the pictures of a run into its video ([b300ef2](https://github.com/first-fluke/oh-my-agent/commit/b300ef2089d31a7931d4133f06cf05000100cc10))
* **work:** later agents get the finished work of earlier ones, by one set of rules ([4937f19](https://github.com/first-fluke/oh-my-agent/commit/4937f1961ac7d35f26cf60c49a77df5a8d87df13))


### Refactoring

* **agents:** each role gets the shared rules from one line that oma adds ([0a4faad](https://github.com/first-fluke/oh-my-agent/commit/0a4faadeab88cf7443b8eec59e6db0748bdae5b9))
* **oma-scm:** the merge risk guide is about the risk, not about the inside of a hook ([e7cb384](https://github.com/first-fluke/oh-my-agent/commit/e7cb384a7eb2d139fc74167c59880ed361f88ae1))
* **skills:** one document holds the rules for experiments and lessons ([6fad2d8](https://github.com/first-fluke/oh-my-agent/commit/6fad2d8659258c13139fd33cd57485747ec2d9fa))
* **skills:** one document says what to do when the run itself is in trouble ([2f13212](https://github.com/first-fluke/oh-my-agent/commit/2f13212475dfa95acafb1caf963cdf07d2f8081e))

## [19.1.0](https://github.com/first-fluke/oh-my-agent/compare/web-v19.0.7...web-v19.1.0) (2026-12-24)


### Features

* **design:** write DESIGN.md in the format Google published ([b0aaa48](https://github.com/first-fluke/oh-my-agent/commit/b0aaa4899047ee817caafcc36d04cb9fee3e51e3))
* **recap:** recap the days from --since to --until ([773e22b](https://github.com/first-fluke/oh-my-agent/commit/773e22bf2a57312d4df1dfe5a845d2b071d83e9b))
* **scholar:** cite a paper and hand sources to a draft in one table ([7aee5d9](https://github.com/first-fluke/oh-my-agent/commit/7aee5d90de06f695f897cbc32ffd41d8230cce6a))
* **security:** connect Cloudflare's security-audit skill at one reviewed commit ([0a968ef](https://github.com/first-fluke/oh-my-agent/commit/0a968ef75518fe2c9e72330ac99e47c46d81be41))


### Bug Fixes

* **oma-refactor:** refactoring goes on to the end and starts with the code that needs it most ([1a95067](https://github.com/first-fluke/oh-my-agent/commit/1a9506740782509995f2448d0972c8a7d67e24b4))
* **skills:** agents can search the project while the code search tool is down ([5e8e7f1](https://github.com/first-fluke/oh-my-agent/commit/5e8e7f14e6f1a87a65d3efb09d6660773c58049a))
* **skills:** evaluations say how sure they are and which model ran ([45860f0](https://github.com/first-fluke/oh-my-agent/commit/45860f0f82a8f754ed22f4b165c67e22ad9a717b))
* **verify:** check every role and blame no agent for another's files ([928dc8b](https://github.com/first-fluke/oh-my-agent/commit/928dc8b732436c60888e2db10b00359bc377a922))


### Refactoring

* **observability:** one table names the guide for a question ([98ac776](https://github.com/first-fluke/oh-my-agent/commit/98ac776df01262579a98fc9802ca4a98fb19edc2))
* **oma-debug:** one document holds the debug steps ([08e6ed9](https://github.com/first-fluke/oh-my-agent/commit/08e6ed9de520016bec1d8d141a3e5c0b8e30258f))

## [19.0.7](https://github.com/first-fluke/oh-my-agent/compare/web-v19.0.6...web-v19.0.7) (2026-12-24)


### Bug Fixes

* **hooks:** let a persistent workflow wait for its workers ([cd77de4](https://github.com/first-fluke/oh-my-agent/commit/cd77de41c26a4564d1ae0374926b53893ba020b6))
* **link:** link skills and commands into a fresh checkout ([6c20d27](https://github.com/first-fluke/oh-my-agent/commit/6c20d275b537ddca0f6af63ba83105616635b2ec))
* **oma-dev-workflow:** hooks from mise.toml install beside OMA's own hook and stay current ([a159da8](https://github.com/first-fluke/oh-my-agent/commit/a159da832a970c8fea199789920ef305b22f640b))
* **skills:** keep a week's recap in that week and write papers in their language ([8f3bc9e](https://github.com/first-fluke/oh-my-agent/commit/8f3bc9ec5daa5725007866a7a1913178e5ddc0bc))
* **slide:** keep titles, lists, tables and notes when a PowerPoint file is imported ([276693b](https://github.com/first-fluke/oh-my-agent/commit/276693be793024907c95a9f9ce6113b0f6006391))

## [19.0.6](https://github.com/first-fluke/oh-my-agent/compare/web-v19.0.5...web-v19.0.6) (2026-12-24)


### Bug Fixes

* **agent:** say when a run does not count, and start Cursor with its CLI alone ([f34cee7](https://github.com/first-fluke/oh-my-agent/commit/f34cee7ca1ee013e39c9c3122795be1849acd57c))
* **convert:** keep HWP table columns and PDF list numbers as in the document ([3306025](https://github.com/first-fluke/oh-my-agent/commit/33060258205fad44250d7631deab02cedb8bbc72))
* **docs:** fail a docs check that found nothing to read ([87a0229](https://github.com/first-fluke/oh-my-agent/commit/87a0229ca337ee0832e3712bb87e0146cdef4c2b))
* **frontend:** skills and rules give web and Angular advice that works today ([6cd2b43](https://github.com/first-fluke/oh-my-agent/commit/6cd2b43535dedf18b00af84790e02d371b4cbf3a))
* **market:** accept the engine's current brief and run its discovery steps ([5087ee2](https://github.com/first-fluke/oh-my-agent/commit/5087ee2b64359e9fa3cedeb619772c71b05fec34))
* **models:** run agents on the model and effort that the config names ([c7ec7b9](https://github.com/first-fluke/oh-my-agent/commit/c7ec7b90680856fe9cdb24ee762bbdd48de33624))
* **oma-backend:** backend examples keep archived items archived and limit sign-ins ([0d9ee1f](https://github.com/first-fluke/oh-my-agent/commit/0d9ee1fc31be82d0e0a25e2cb5e738ee111b5941))
* **qa:** the test audit flags fewer sound tests, and reviews rank by severity ([d3b2383](https://github.com/first-fluke/oh-my-agent/commit/d3b2383f18f01a72d4d25eebea3f14deac3706b0))
* **scholar:** find older papers and stop sending an e-mail to OpenAlex ([0819ac1](https://github.com/first-fluke/oh-my-agent/commit/0819ac11fbf6c0ac0f71f08b64df38afddbb8e7c))
* **security:** findings get a severity, and the checks run without paid tools ([22d9168](https://github.com/first-fluke/oh-my-agent/commit/22d91684be000510f171ec7ae478b8e2528e0bb3))
* **skills:** checks no longer pass raw SQL, broken indexes or skipped apps ([ceaa671](https://github.com/first-fluke/oh-my-agent/commit/ceaa671f86d2e9bf1030a13a5f38dd677797c898))
* **skills:** skill choice, context loading and /deepinit are described as they work ([93c3943](https://github.com/first-fluke/oh-my-agent/commit/93c39434b737fea0634ad27124fbb1d890218946))
* **voice:** make audio files without playing them and send long text as it is ([313558d](https://github.com/first-fluke/oh-my-agent/commit/313558de1aacfeccaae7d0e0d8103b667451a125))
* **workflows:** the commands of a run work with parallel agents and several chats ([378f815](https://github.com/first-fluke/oh-my-agent/commit/378f8151842c62aff97068ab9f13134070934a66))

## [19.0.5](https://github.com/first-fluke/oh-my-agent/compare/web-v19.0.4...web-v19.0.5) (2026-12-24)


### Bug Fixes

* **agents:** follow the session's model in Claude Code ([#1428](https://github.com/first-fluke/oh-my-agent/issues/1428)) ([68c3781](https://github.com/first-fluke/oh-my-agent/commit/68c37815a5659b36a06d0a16f8a953cc7753922f))

## [19.0.4](https://github.com/first-fluke/oh-my-agent/compare/web-v19.0.3...web-v19.0.4) (2026-12-23)


### Bug Fixes

* **update:** report serena correctly and keep the repository's own hooks and settings ([#1321](https://github.com/first-fluke/oh-my-agent/issues/1321)) ([9c4e568](https://github.com/first-fluke/oh-my-agent/commit/9c4e568b93069bf0bd26d9a88c543ae98926a0ca))

## [19.0.3](https://github.com/first-fluke/oh-my-agent/compare/web-v19.0.2...web-v19.0.3) (2026-12-23)


### Bug Fixes

* **serena:** turn usage reporting off by default ([#1312](https://github.com/first-fluke/oh-my-agent/issues/1312)) ([0788012](https://github.com/first-fluke/oh-my-agent/commit/0788012ec8064560743fa35fac0d8f889d29f96e))

## [19.0.2](https://github.com/first-fluke/oh-my-agent/compare/web-v19.0.1...web-v19.0.2) (2026-12-23)


### Bug Fixes

* **serena:** keep serena off for every session that calls no tool ([#1307](https://github.com/first-fluke/oh-my-agent/issues/1307)) ([49feafe](https://github.com/first-fluke/oh-my-agent/commit/49feafe45ebbcf6f58e33cef80da7cc01ce191c5))

## [19.0.1](https://github.com/first-fluke/oh-my-agent/compare/web-v19.0.0...web-v19.0.1) (2026-12-22)


### Bug Fixes

* **update:** finish the update when AgentMemory is not ready ([#1279](https://github.com/first-fluke/oh-my-agent/issues/1279)) ([d1a3f19](https://github.com/first-fluke/oh-my-agent/commit/d1a3f19b42d784708dd460d9baa7497f9b255252))

## [19.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v18.9.4...web-v19.0.0) (2026-12-22)


### ⚠ BREAKING CHANGES

* **cli:** `oma verify triggers` is removed. Run the test cli/commands/verify/triggers.test.ts in the OMA repository instead.
* **cli:** schedule list --json no longer has malformedManifestEntries. Such rows are skipped on every read and leave the file with the next write.
* **cleanup:** `oma cleanup` no longer empties .gemini/antigravity/ in a project and no longer removes old pids.txt lists. Delete the folder by hand if you want it gone, and drop --yes from scripts: the command asks nothing.
* **agent:** oma retro --interactive is gone. Use oma retro; notes that were saved before stay in .serena/retrospectives.
* **hooks:** with refactor_guard enabled, a stop checks the files git reports as changed. Files that were over the budget before the session count too. Projects without git are not checked.
* **cli:** the commands and options above no longer exist, the doctor JSON has no selfHealing field, and session snapshots no longer announce skill promotions.

### Refactoring

* **agent:** remove the guided retro and workspace guessing ([8b3a2f3](https://github.com/first-fluke/oh-my-agent/commit/8b3a2f309a16413d408047e0c5344635958d6c22))
* **cleanup:** stop deleting Gemini folders ([1c7cd15](https://github.com/first-fluke/oh-my-agent/commit/1c7cd1515b99149c56f6f8d3d3a1d3badb6c2181))
* **cli:** drop old schedule, recap and bridge inputs ([adb8f1b](https://github.com/first-fluke/oh-my-agent/commit/adb8f1bc217c20693d647f5cbbd7117b29e83171))
* **cli:** remove the skill lab ([b2196b4](https://github.com/first-fluke/oh-my-agent/commit/b2196b45884683533927281d12c1ff446307941c))
* **cli:** remove verify triggers and aigc video scenes ([5d4de05](https://github.com/first-fluke/oh-my-agent/commit/5d4de05d24f553531beff72ac57970637c71f5f8))
* **hooks:** run hooks without script copies ([6a98ca6](https://github.com/first-fluke/oh-my-agent/commit/6a98ca6511fb829d5a3985c4aae3b4bc4120d2b3))

## [18.9.4](https://github.com/first-fluke/oh-my-agent/compare/web-v18.9.3...web-v18.9.4) (2026-12-22)


### Bug Fixes

* **config:** report settings that oma does not know ([bd5445c](https://github.com/first-fluke/oh-my-agent/commit/bd5445c474c6566e605c4842cc3387cbe8cb7eee))
* **model:** accept the suggested model block and roles without a model ([9d4558e](https://github.com/first-fluke/oh-my-agent/commit/9d4558e74d922152759a22bc75137694ab064c50))


### Refactoring

* **cli:** simplify agent, state, recap, retro and git code ([a2dc287](https://github.com/first-fluke/oh-my-agent/commit/a2dc2872b06e5dd2aa97d31a67dba9c6dfd596c8))
* **cli:** simplify docs, search, slide, video and verify ([9938d52](https://github.com/first-fluke/oh-my-agent/commit/9938d520c27da02259ffdb453d7316334d5a5ec1))
* **cli:** simplify skill evaluation, lint and doctor ([c48a40c](https://github.com/first-fluke/oh-my-agent/commit/c48a40ca7f0b281b3e709c1318b7db103ea4f36b))
* **install:** share steps and drop unused code in install and update ([cb7b67f](https://github.com/first-fluke/oh-my-agent/commit/cb7b67f3a0930952ab530d44f0f46d7f9f67b557))

## [18.9.3](https://github.com/first-fluke/oh-my-agent/compare/web-v18.9.2...web-v18.9.3) (2026-12-22)


### Refactoring

* **hooks:** run handlers only inside the CLI and drop the duplicated hook code ([#1259](https://github.com/first-fluke/oh-my-agent/issues/1259)) ([86c3da8](https://github.com/first-fluke/oh-my-agent/commit/86c3da8fed8250eaafeb43ade81fb41e2c0a3ee9))

## [18.9.2](https://github.com/first-fluke/oh-my-agent/compare/web-v18.9.1...web-v18.9.2) (2026-12-22)


### Bug Fixes

* **cli:** correct what stats, retro and cleanup report ([#1250](https://github.com/first-fluke/oh-my-agent/issues/1250)) ([70ac3fd](https://github.com/first-fluke/oh-my-agent/commit/70ac3fd0e9d605ebfb4853ba9fdd1d017bd3545f))
* **hooks:** close the gaps in the secret guard, merge gate, workflows and test filter ([#1244](https://github.com/first-fluke/oh-my-agent/issues/1244)) ([ff636f8](https://github.com/first-fluke/oh-my-agent/commit/ff636f82f291b0127e7c71c7a0bbae8f6cc327df))
* **memory:** back up the folder AgentMemory really stores its data in ([#1231](https://github.com/first-fluke/oh-my-agent/issues/1231)) ([8990de0](https://github.com/first-fluke/oh-my-agent/commit/8990de04d516a07dfd5db43e8c7a0973e3f9795e))
* **serena:** start serena and language servers on use and stop them when idle ([#1228](https://github.com/first-fluke/oh-my-agent/issues/1228)) ([fd17b30](https://github.com/first-fluke/oh-my-agent/commit/fd17b30cc9405e0aff08fb2e2ff4d1402d2b6879))
* **skills:** let Codex run skill evaluations again ([#1248](https://github.com/first-fluke/oh-my-agent/issues/1248)) ([c159bd6](https://github.com/first-fluke/oh-my-agent/commit/c159bd6f41a94222cd234c7eefef208b72eb5998))
* **uninstall:** remove the hooks, agents and services oma installed ([#1253](https://github.com/first-fluke/oh-my-agent/issues/1253)) ([a25c41b](https://github.com/first-fluke/oh-my-agent/commit/a25c41b97769632dcba0077668a9473eb1ea4f13))

## [18.9.1](https://github.com/first-fluke/oh-my-agent/compare/web-v18.9.0...web-v18.9.1) (2026-12-22)


### Bug Fixes

* **doctor:** report real issues, project MCP files and profile JSON ([#1254](https://github.com/first-fluke/oh-my-agent/issues/1254)) ([1c8bd13](https://github.com/first-fluke/oh-my-agent/commit/1c8bd133b6d0bd5e802893d20d1de6568ad6a900))
* **schedule:** register hourly and daily periods on Linux and Windows ([#1233](https://github.com/first-fluke/oh-my-agent/issues/1233)) ([91f0f27](https://github.com/first-fluke/oh-my-agent/commit/91f0f279c71b4e2a4ebf52c127b9fa6f07b13126))
* **serena:** read the documented reaper keys and name Windows projects correctly ([#1240](https://github.com/first-fluke/oh-my-agent/issues/1240)) ([3f8c135](https://github.com/first-fluke/oh-my-agent/commit/3f8c13588ff9a0635bed38304e72f4632ff4465d))
* **skills:** reject unknown checkers and keep --json output clean ([#1243](https://github.com/first-fluke/oh-my-agent/issues/1243)) ([7fce9bf](https://github.com/first-fluke/oh-my-agent/commit/7fce9bf8168c6bf1985589f3094e9cc45244af88))

## [18.9.0](https://github.com/first-fluke/oh-my-agent/compare/web-v18.8.0...web-v18.9.0) (2026-12-21)


### Features

* **skills:** add dart tests to the serena repl test-smell audit ([#1225](https://github.com/first-fluke/oh-my-agent/issues/1225)) ([9c5a2cb](https://github.com/first-fluke/oh-my-agent/commit/9c5a2cb0ae2c773d0a9136094ce8f94efffb6f45))

## [18.8.0](https://github.com/first-fluke/oh-my-agent/compare/web-v18.7.0...web-v18.8.0) (2026-12-21)


### Features

* **skills:** add a serena repl test-smell audit to oma-qa ([#1221](https://github.com/first-fluke/oh-my-agent/issues/1221)) ([a71934d](https://github.com/first-fluke/oh-my-agent/commit/a71934d45b653a07237be86954fbcfb6a1546ae6))

## [18.7.0](https://github.com/first-fluke/oh-my-agent/compare/web-v18.6.0...web-v18.7.0) (2026-12-20)


### Features

* **cli:** turn off Command Code commit trailers ([#1208](https://github.com/first-fluke/oh-my-agent/issues/1208)) ([2f4c0e2](https://github.com/first-fluke/oh-my-agent/commit/2f4c0e29413f21d947ee3e3e64b315aa3a9354fe))

## [18.6.0](https://github.com/first-fluke/oh-my-agent/compare/web-v18.5.2...web-v18.6.0) (2026-12-19)


### Features

* **hooks:** report and update an oma CLI older than the project ([#1199](https://github.com/first-fluke/oh-my-agent/issues/1199)) ([2fbb239](https://github.com/first-fluke/oh-my-agent/commit/2fbb23950ab2cef0ee1d18f78572c4a67d92dd0f))

## [18.5.2](https://github.com/first-fluke/oh-my-agent/compare/web-v18.5.1...web-v18.5.2) (2026-12-19)


### Bug Fixes

* **update:** refuse to downgrade project assets with an older CLI ([#1198](https://github.com/first-fluke/oh-my-agent/issues/1198)) ([1cd23d8](https://github.com/first-fluke/oh-my-agent/commit/1cd23d8d1310387921e16e2ec7c76d8cf847bd65))

## [18.5.1](https://github.com/first-fluke/oh-my-agent/compare/web-v18.5.0...web-v18.5.1) (2026-12-19)


### Bug Fixes

* **serena:** trust projects before the first session on a new install ([#1190](https://github.com/first-fluke/oh-my-agent/issues/1190)) ([3b979e0](https://github.com/first-fluke/oh-my-agent/commit/3b979e02123e54ed517019a767e1cbe4a8e2e721))

## [18.5.0](https://github.com/first-fluke/oh-my-agent/compare/web-v18.4.2...web-v18.5.0) (2026-12-19)


### Features

* **serena:** trust all projects by default with an opt-out ([#1183](https://github.com/first-fluke/oh-my-agent/issues/1183)) ([29c6800](https://github.com/first-fluke/oh-my-agent/commit/29c6800bb4502d247482ff4e84ecb511ff944115))

## [18.4.2](https://github.com/first-fluke/oh-my-agent/compare/web-v18.4.1...web-v18.4.2) (2026-12-19)


### Bug Fixes

* **serena:** make the bridge fail open and recover a dead daemon ([#1179](https://github.com/first-fluke/oh-my-agent/issues/1179)) ([1200fb8](https://github.com/first-fluke/oh-my-agent/commit/1200fb8e92f4e9e5bc7a8d7fab7c58a998f5b211))

## [18.4.1](https://github.com/first-fluke/oh-my-agent/compare/web-v18.4.0...web-v18.4.1) (2026-12-19)


### Bug Fixes

* **serena:** guard the Python adapter against upstream renames ([#1178](https://github.com/first-fluke/oh-my-agent/issues/1178)) ([1e21d53](https://github.com/first-fluke/oh-my-agent/commit/1e21d539886e4150592590187c1ed98abfda2bdf))

## [18.4.0](https://github.com/first-fluke/oh-my-agent/compare/web-v18.3.0...web-v18.4.0) (2026-12-18)


### Features

* **cli:** add Qoder CLI vendor support ([#1166](https://github.com/first-fluke/oh-my-agent/issues/1166)) ([8004de7](https://github.com/first-fluke/oh-my-agent/commit/8004de7375badfc40f71c452ba8aa8171008cf81))

## [18.3.0](https://github.com/first-fluke/oh-my-agent/compare/web-v18.2.0...web-v18.3.0) (2026-12-17)


### Features

* **cli:** add MiniMax Code (mcode) vendor support ([#1163](https://github.com/first-fluke/oh-my-agent/issues/1163)) ([26c69fd](https://github.com/first-fluke/oh-my-agent/commit/26c69fdd624ae3381493ba0a8f2e4c5d5dd2e31e))

## [18.2.0](https://github.com/first-fluke/oh-my-agent/compare/web-v18.1.2...web-v18.2.0) (2026-12-17)


### Features

* **commandcode:** seed and manage the HUD statusline config ([#1160](https://github.com/first-fluke/oh-my-agent/issues/1160)) ([6c7fc92](https://github.com/first-fluke/oh-my-agent/commit/6c7fc92a21f8ada0b789afb48463d21f5763ff13))

## [18.1.2](https://github.com/first-fluke/oh-my-agent/compare/web-v18.1.1...web-v18.1.2) (2026-12-10)


### Bug Fixes

* **commandcode:** raise subagentMaxTurns in the user settings file only ([#1149](https://github.com/first-fluke/oh-my-agent/issues/1149)) ([6cf6bb1](https://github.com/first-fluke/oh-my-agent/commit/6cf6bb1a69edfcee8c8c243ec5a25716a00ab162))

## [18.1.1](https://github.com/first-fluke/oh-my-agent/compare/web-v18.1.0...web-v18.1.1) (2026-12-09)


### Bug Fixes

* **update:** remove dangling vendor wrappers in every vendor folder ([#1146](https://github.com/first-fluke/oh-my-agent/issues/1146)) ([99461b6](https://github.com/first-fluke/oh-my-agent/commit/99461b60dd4cee3b581b35f2f000e10f6c14c4f7))

## [18.1.0](https://github.com/first-fluke/oh-my-agent/compare/web-v18.0.0...web-v18.1.0) (2026-12-09)


### Features

* **commandcode:** raise agent turn cap and reasoning effort to the maximum ([#1138](https://github.com/first-fluke/oh-my-agent/issues/1138)) ([3c0877d](https://github.com/first-fluke/oh-my-agent/commit/3c0877daad7f4392e23d026e6a668aa8197e0282))

## [18.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v17.0.2...web-v18.0.0) (2026-12-09)


### ⚠ BREAKING CHANGES

* **cli:** oma agent parallel, oma dashboard terminal and oma dashboard web no longer exist. Start agents with oma agent spawn and check them with oma agent status.

### Features

* **cli:** remove oma agent parallel and the oma dashboard commands ([#1133](https://github.com/first-fluke/oh-my-agent/issues/1133)) ([7161f86](https://github.com/first-fluke/oh-my-agent/commit/7161f86bbecbb00cb708e415921556a4aea7d593))

## [17.0.2](https://github.com/first-fluke/oh-my-agent/compare/web-v17.0.1...web-v17.0.2) (2026-12-09)


### Bug Fixes

* **update:** install only the running CLI's verified release and prune retired workflow wrappers ([#1136](https://github.com/first-fluke/oh-my-agent/issues/1136)) ([30862dd](https://github.com/first-fluke/oh-my-agent/commit/30862dd2285dbcba3c9e1c7543a5f4cfe9ec5f73))

## [17.0.1](https://github.com/first-fluke/oh-my-agent/compare/web-v17.0.0...web-v17.0.1) (2026-12-09)


### Documentation

* **i18n:** sync locales after Orca dispatch, drop inventory counts, fix worktree tests ([#1132](https://github.com/first-fluke/oh-my-agent/issues/1132)) ([bfdc8e0](https://github.com/first-fluke/oh-my-agent/commit/bfdc8e0f74ac8bb7ca42787139a3c2388e47148b))

## [17.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v16.7.0...web-v17.0.0) (2026-12-09)


### ⚠ BREAKING CHANGES

* **config:** custom_presets and agents.orchestrator are no longer read. A model_preset that names a custom preset stops dispatch with "Unknown model_preset"; set a built-in preset and move the entries to agents.<id>.

### Features

* **config:** resolve models in two steps and drop custom_presets ([#1127](https://github.com/first-fluke/oh-my-agent/issues/1127)) ([c8cca19](https://github.com/first-fluke/oh-my-agent/commit/c8cca199cd827572aa1ce6735d30d16cbd41db66))

## [16.7.0](https://github.com/first-fluke/oh-my-agent/compare/web-v16.6.1...web-v16.7.0) (2026-12-09)


### Features

* **orchestration:** dispatch through Orca workers and retire /orchestrate and /ralph ([#1126](https://github.com/first-fluke/oh-my-agent/issues/1126)) ([d7eb60d](https://github.com/first-fluke/oh-my-agent/commit/d7eb60d3c59d1dcc33b6c73d8228dc7100a01054))

## [16.6.1](https://github.com/first-fluke/oh-my-agent/compare/web-v16.6.0...web-v16.6.1) (2026-12-09)


### Bug Fixes

* **opencode:** stop nested installs failing with Duplicate plugin ID ([#1123](https://github.com/first-fluke/oh-my-agent/issues/1123)) ([79cbaf2](https://github.com/first-fluke/oh-my-agent/commit/79cbaf2adc6265df19f28de6f41260d4aead162f))

## [16.6.0](https://github.com/first-fluke/oh-my-agent/compare/web-v16.5.1...web-v16.6.0) (2026-12-09)


### Features

* **monid:** add oma-monid skill with bunx Monid CLI wrapper ([#1118](https://github.com/first-fluke/oh-my-agent/issues/1118)) ([11d4672](https://github.com/first-fluke/oh-my-agent/commit/11d4672558cdac82b7c615189fa782895630254d))

## [16.5.1](https://github.com/first-fluke/oh-my-agent/compare/web-v16.5.0...web-v16.5.1) (2026-12-09)


### Documentation

* **install:** document role install presets in installation guide ([#1117](https://github.com/first-fluke/oh-my-agent/issues/1117)) ([10baafa](https://github.com/first-fluke/oh-my-agent/commit/10baafaebd4bab0ee6520408318870afa261998f))

## [16.5.0](https://github.com/first-fluke/oh-my-agent/compare/web-v16.4.0...web-v16.5.0) (2026-12-09)


### Features

* **install:** add role install presets ([#1112](https://github.com/first-fluke/oh-my-agent/issues/1112)) ([6b195d1](https://github.com/first-fluke/oh-my-agent/commit/6b195d1301b7b39a5d0ec055047629ea60b23bd8))

## [16.4.0](https://github.com/first-fluke/oh-my-agent/compare/web-v16.3.1...web-v16.4.0) (2026-12-07)


### Features

* **verify:** add oma-mode judge gate and test-smells check ([#1105](https://github.com/first-fluke/oh-my-agent/issues/1105)) ([4f9cbf5](https://github.com/first-fluke/oh-my-agent/commit/4f9cbf53af089a84d287d70977fff744850be10f))

## [16.3.1](https://github.com/first-fluke/oh-my-agent/compare/web-v16.3.0...web-v16.3.1) (2026-12-04)


### Bug Fixes

* **frontend:** correct prop drilling resolution priority ([#1094](https://github.com/first-fluke/oh-my-agent/issues/1094)) ([5b9560a](https://github.com/first-fluke/oh-my-agent/commit/5b9560a42331ca37ced552dbb8bca6332260f6da))

## [16.3.0](https://github.com/first-fluke/oh-my-agent/compare/web-v16.2.0...web-v16.3.0) (2026-12-04)


### Features

* **workflows:** add unslop copy review ([328f0e3](https://github.com/first-fluke/oh-my-agent/commit/328f0e31ad8dd7c28c67b431e4a5311246a13919))
* **workflows:** add unslop copy review ([fbe4799](https://github.com/first-fluke/oh-my-agent/commit/fbe479951f9a415979616079501c32cba4a485ac))

## [16.2.0](https://github.com/first-fluke/oh-my-agent/compare/web-v16.1.0...web-v16.2.0) (2026-12-03)


### Features

* **cli:** add coordination views, vendor descriptors, and io slices ([fb3ddf4](https://github.com/first-fluke/oh-my-agent/commit/fb3ddf4bd5c50a99aa5fc9d9380fc8499ffcbd02))


### Refactoring

* **cli:** compress legacy migrations and drop redundant emit trees ([8649556](https://github.com/first-fluke/oh-my-agent/commit/8649556c8cafb14e31aa2190ce1270f04f90cd2c))
* **workflows:** unify work, alias orchestrate, and align prompts ([f6d3582](https://github.com/first-fluke/oh-my-agent/commit/f6d3582a761576e101e1d38a3fc47d2195f718f4))

## [16.1.0](https://github.com/first-fluke/oh-my-agent/compare/web-v16.0.1...web-v16.1.0) (2026-12-01)


### Features

* **agents:** add design reviewer and improve specialist routing ([ee9457a](https://github.com/first-fluke/oh-my-agent/commit/ee9457a98ddecfbcec00a7fbd4a0097d6b22c4da))


### Bug Fixes

* **update:** verify the installed CLI and PATH after updating ([1a7f64c](https://github.com/first-fluke/oh-my-agent/commit/1a7f64c1c4e01f07d97fabcacea444d718a114b4))

## [16.0.1](https://github.com/first-fluke/oh-my-agent/compare/web-v16.0.0...web-v16.0.1) (2026-11-29)


### Documentation

* **serena:** update guidance for the v2 REPL ([2b7318a](https://github.com/first-fluke/oh-my-agent/commit/2b7318a00df822971fbb3f7bf56b9b128d58d366))

## [16.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v15.0.0...web-v16.0.0) (2026-11-29)


### ⚠ BREAKING CHANGES

* **serena:** OMA-managed Serena integrations require Serena v2 and expose initial_instructions and serena_repl as the MCP entry points.

### Features

* **serena:** switch to the v2 REPL ([d653bc3](https://github.com/first-fluke/oh-my-agent/commit/d653bc322f3289ad8108617ed7be32af7be7fdfd))

## [15.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v14.0.2...web-v15.0.0) (2026-11-29)


### ⚠ BREAKING CHANGES

* **config:** OMA reads YAML configuration only. Run oma update to migrate existing CUE files.

### Features

* **config:** remove CUE configuration support ([f47fe99](https://github.com/first-fluke/oh-my-agent/commit/f47fe992e1c0642d98af31daf5d659d9780f1331))

## [14.0.2](https://github.com/first-fluke/oh-my-agent/compare/web-v14.0.1...web-v14.0.2) (2026-11-28)


### Bug Fixes

* **vendors:** record native skill discovery for kimi and zcode ([297b464](https://github.com/first-fluke/oh-my-agent/commit/297b46499c9c26ac3da3f7dc498db5a03fe7efde))

## [14.0.1](https://github.com/first-fluke/oh-my-agent/compare/web-v14.0.0...web-v14.0.1) (2026-11-28)


### Bug Fixes

* **serena:** recover unresponsive shared daemons and add fallback GC watcher ([28f675b](https://github.com/first-fluke/oh-my-agent/commit/28f675bbd8f67a942b9085b2b1ee2e1d396c7ff4))

## [14.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v13.0.0...web-v14.0.0) (2026-11-28)


### ⚠ BREAKING CHANGES

* **oma-mode:** add oma-mode with judge, open-ended protocol, and deprecate ralph

### Features

* **oma-mode:** add oma-mode with judge, open-ended protocol, and deprecate ralph ([171def3](https://github.com/first-fluke/oh-my-agent/commit/171def3b33faabc6dd71dc66648fc3043a3730a7))

## [13.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v12.1.0...web-v13.0.0) (2026-11-26)


### ⚠ BREAKING CHANGES

* **explain:** Removes `oma diagram`, `oma explain render --archify` / `--no-archify`, and the `diagram:` config section. Use the upstream `archify` skill route in `_shared/conditional/diagram-engine.md` instead.

### Features

* **explain:** route understand-anything and archify as skills ([74293f4](https://github.com/first-fluke/oh-my-agent/commit/74293f461a1768ce4dd7ce125d4cb1ec88dfda94))

## [12.1.0](https://github.com/first-fluke/oh-my-agent/compare/web-v12.0.0...web-v12.1.0) (2026-11-25)


### Features

* **browser:** support ego lite as a browser selection ([b380533](https://github.com/first-fluke/oh-my-agent/commit/b380533f2b7536c24e3e48a3c4d93b6b2de17727))

## [12.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.23.0...web-v12.0.0) (2026-11-18)


### ⚠ BREAKING CHANGES

* **agent:** agy subagents and `oma image` require agy 1.5.10 or later; an older agy is refused with a prompt to run `agy update`.

### Features

* **agent:** run agy subagents over agy acp instead of print mode ([8dc42cd](https://github.com/first-fluke/oh-my-agent/commit/8dc42cd719414cd36a06dc3fca2cdff394291291))

## [11.23.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.22.1...web-v11.23.0) (2026-11-16)


### Features

* **hooks:** refuse a commit while a subagent is running ([52c1e1f](https://github.com/first-fluke/oh-my-agent/commit/52c1e1faad87de3e8bf76586364062a3e6235969))
* **skills:** route a task handed to a named vendor to orchestration ([c583457](https://github.com/first-fluke/oh-my-agent/commit/c5834579224f5e56725cd382d8b7ac854cf23f5c))

## [11.22.1](https://github.com/first-fluke/oh-my-agent/compare/web-v11.22.0...web-v11.22.1) (2026-11-16)


### Refactoring

* **skills:** fold oma-coordination into shared policy and orchestration ([f469ede](https://github.com/first-fluke/oh-my-agent/commit/f469ede979ae8dc7f5d8df3ff249bd028fc807c6))

## [11.22.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.21.0...web-v11.22.0) (2026-11-15)


### Features

* **hooks:** add skill hints for docs, explanation, scholar, skill-creation ([a76d9d0](https://github.com/first-fluke/oh-my-agent/commit/a76d9d0960fc7a020412718c91b538a9c5dc1feb))

## [11.21.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.20.12...web-v11.21.0) (2026-11-15)


### Features

* **cli:** add vendor_auto_update config key ([8fcb3a1](https://github.com/first-fluke/oh-my-agent/commit/8fcb3a13ce9ba4f85cad47238840e174df919af1))

## [11.20.12](https://github.com/first-fluke/oh-my-agent/compare/web-v11.20.11...web-v11.20.12) (2026-11-14)


### Documentation

* **i18n:** unify glossary terms and remove prose em-dashes ([dee2073](https://github.com/first-fluke/oh-my-agent/commit/dee207315e5152da54d9d95762f90add5f61e6c6))

## [11.20.11](https://github.com/first-fluke/oh-my-agent/compare/web-v11.20.10...web-v11.20.11) (2026-11-14)


### Documentation

* **i18n:** close the remaining structural gaps in translated pages ([1f58b99](https://github.com/first-fluke/oh-my-agent/commit/1f58b99d18829a677fd5e6c43154928b5990c596))

## [11.20.10](https://github.com/first-fluke/oh-my-agent/compare/web-v11.20.9...web-v11.20.10) (2026-11-14)


### Documentation

* **i18n:** resync remaining translated pages ([db32097](https://github.com/first-fluke/oh-my-agent/commit/db320971aeb075bcb84b790d78da739e85a616a9))

## [11.20.9](https://github.com/first-fluke/oh-my-agent/compare/web-v11.20.8...web-v11.20.9) (2026-11-14)


### Documentation

* **i18n:** resync more translated pages ([0f564bd](https://github.com/first-fluke/oh-my-agent/commit/0f564bd04f80c78328c811ea79c126e83de1e3a4))

## [11.20.8](https://github.com/first-fluke/oh-my-agent/compare/web-v11.20.7...web-v11.20.8) (2026-11-14)


### Documentation

* **i18n:** continue the translation resync ([af1f60f](https://github.com/first-fluke/oh-my-agent/commit/af1f60f973f0848a2c294c56b0c997169c589139))

## [11.20.7](https://github.com/first-fluke/oh-my-agent/compare/web-v11.20.6...web-v11.20.7) (2026-11-14)


### Documentation

* **i18n:** resync translations and add missing pages ([f7817d1](https://github.com/first-fluke/oh-my-agent/commit/f7817d1c66186c01e0a8adb011fef5b33ee6ca56))

## [11.20.6](https://github.com/first-fluke/oh-my-agent/compare/web-v11.20.5...web-v11.20.6) (2026-11-14)


### Documentation

* **i18n:** sync translations with the english docs ([dd90d46](https://github.com/first-fluke/oh-my-agent/commit/dd90d466f2b25281bbdba2617171bd966bb48da7))

## [11.20.5](https://github.com/first-fluke/oh-my-agent/compare/web-v11.20.4...web-v11.20.5) (2026-11-14)


### Documentation

* describe how workflows and skill hints actually start ([2074964](https://github.com/first-fluke/oh-my-agent/commit/2074964ffff52391a767e46274f61586d6261b5c))
* **i18n:** partially sync translations with the english docs ([0f961b7](https://github.com/first-fluke/oh-my-agent/commit/0f961b7540c4ce874a956fbe27c7622105f4e6a4))

## [11.20.4](https://github.com/first-fluke/oh-my-agent/compare/web-v11.20.3...web-v11.20.4) (2026-11-12)


### Bug Fixes

* detect PATH-shadowing oma installs and stop creating them ([#1015](https://github.com/first-fluke/oh-my-agent/issues/1015)) ([f90b56d](https://github.com/first-fluke/oh-my-agent/commit/f90b56d2c3f0910ee7ccaf491adb0137a79a69b9))

## [11.20.3](https://github.com/first-fluke/oh-my-agent/compare/web-v11.20.2...web-v11.20.3) (2026-11-12)


### Bug Fixes

* **link:** close host trust gaps found in a live install ([0aa2399](https://github.com/first-fluke/oh-my-agent/commit/0aa23994e90431252837b13c75d617d73eec27bb))

## [11.20.2](https://github.com/first-fluke/oh-my-agent/compare/web-v11.20.1...web-v11.20.2) (2026-11-11)


### Bug Fixes

* **antigravity:** refresh stale oma hooks when vendor is unselected ([a0099b0](https://github.com/first-fluke/oh-my-agent/commit/a0099b07b364679bec4e276eeb0674b7fd693f58))

## [11.20.1](https://github.com/first-fluke/oh-my-agent/compare/web-v11.20.0...web-v11.20.1) (2026-11-10)


### Refactoring

* **config:** consolidate provider, credential and fallback keys ([9668e56](https://github.com/first-fluke/oh-my-agent/commit/9668e5682f66cd38f6c5973f85a37d053643ee77))

## [11.20.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.19.0...web-v11.20.0) (2026-11-09)


### Features

* **config:** declare LLM providers under providers and agents.default ([8589636](https://github.com/first-fluke/oh-my-agent/commit/8589636edbbb10841ad397de88ca04b52c3889cc))

## [11.19.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.18.2...web-v11.19.0) (2026-11-09)


### Features

* **qwen:** record project hook approval on link ([acdb9dc](https://github.com/first-fluke/oh-my-agent/commit/acdb9dcfcfb914bde00bd168b81183f752856df1))

## [11.18.2](https://github.com/first-fluke/oh-my-agent/compare/web-v11.18.1...web-v11.18.2) (2026-11-08)


### Refactoring

* **emit:** share one _shared tree in whole-package plugin trees ([44c9c39](https://github.com/first-fluke/oh-my-agent/commit/44c9c39d38adc0036ec9a2693846b43dbd833ba5))

## [11.18.1](https://github.com/first-fluke/oh-my-agent/compare/web-v11.18.0...web-v11.18.1) (2026-11-08)


### Documentation

* **antigravity:** say what installing the repository root yields ([beeff91](https://github.com/first-fluke/oh-my-agent/commit/beeff91c41511dc70619cc5f58bb809bff12479f))

## [11.18.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.17.2...web-v11.18.0) (2026-11-08)


### Features

* **emit:** package oma as a plugin for every supported host ([a513d1e](https://github.com/first-fluke/oh-my-agent/commit/a513d1e73fc64878e5f30cc90da1989573526831))

## [11.17.2](https://github.com/first-fluke/oh-my-agent/compare/web-v11.17.1...web-v11.17.2) (2026-11-06)


### Bug Fixes

* **install:** use system language without prompting ([35991f3](https://github.com/first-fluke/oh-my-agent/commit/35991f349c61079a0a377c62acdcf02cce792384))

## [11.17.1](https://github.com/first-fluke/oh-my-agent/compare/web-v11.17.0...web-v11.17.1) (2026-11-06)


### Documentation

* add installation instructions for ai agents ([288b159](https://github.com/first-fluke/oh-my-agent/commit/288b1598801b9f1256e5ea85e65d259b49ee7116))

## [11.17.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.16.1...web-v11.17.0) (2026-11-05)


### Features

* **vendors:** add native packages and agent integrations ([44325b5](https://github.com/first-fluke/oh-my-agent/commit/44325b53f922e927326c18da3c302d6fedca030b))

## [11.16.1](https://github.com/first-fluke/oh-my-agent/compare/web-v11.16.0...web-v11.16.1) (2026-11-03)


### Bug Fixes

* **qwen:** use native shared skill discovery ([#965](https://github.com/first-fluke/oh-my-agent/issues/965)) ([99317ab](https://github.com/first-fluke/oh-my-agent/commit/99317ab3642a18b1b32b0b7eb33bf3e9bb77053c))

## [11.16.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.15.1...web-v11.16.0) (2026-11-02)


### Features

* **grok-bot:** add install target and marketplace entry ([fa2bdc2](https://github.com/first-fluke/oh-my-agent/commit/fa2bdc23fa908e1f3be71fd3a09f0ad9abaff0be))


### Documentation

* **i18n:** sync diagram engine installation guidance ([0acd31f](https://github.com/first-fluke/oh-my-agent/commit/0acd31febf349d53b4a8a5d8ec94f2a3970615fa))

## [11.15.1](https://github.com/first-fluke/oh-my-agent/compare/web-v11.15.0...web-v11.15.1) (2026-11-02)


### Documentation

* **i18n:** add stack-diagram route to diagram guide translations ([6544d83](https://github.com/first-fluke/oh-my-agent/commit/6544d83fcfe0cbbba5670be0def4fb8dd79fa254))

## [11.15.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.14.0...web-v11.15.0) (2026-11-02)


### Features

* **skills:** route stack posters to upstream stack-diagram skill ([dc0de06](https://github.com/first-fluke/oh-my-agent/commit/dc0de067e2f62e2f895a1fe67bd50afed436f2c2))

## [11.14.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.13.0...web-v11.14.0) (2026-11-02)


### Features

* **hooks:** route persistent workflows by explicit name only ([77d28af](https://github.com/first-fluke/oh-my-agent/commit/77d28af1d6c5bc2e90b47a47af4152bd8b14636e))

## [11.13.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.12.0...web-v11.13.0) (2026-10-30)


### Features

* **video:** route sound effects to earshot ([2a370ce](https://github.com/first-fluke/oh-my-agent/commit/2a370ceeda59d4a05d629c3dfdbda620078a9a96))
* **voice:** support VoiceStudio as a speech backend ([ac46ba2](https://github.com/first-fluke/oh-my-agent/commit/ac46ba2891b3d173e5c2dabdd731880d9c4de627))

## [11.12.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.11.0...web-v11.12.0) (2026-10-30)


### Features

* **models:** move built-in presets to the latest models ([079caf8](https://github.com/first-fluke/oh-my-agent/commit/079caf8fd8e6a2eae0e2db99a6efae7128cf98f1))

## [11.11.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.10.0...web-v11.11.0) (2026-10-30)


### Features

* **antigravity:** switch presets to Gemini 4 Argon and 3.8 Flash ([90bea8b](https://github.com/first-fluke/oh-my-agent/commit/90bea8ba587621391072f08fd9c9ee1ff04e9fbc))

## [11.10.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.9.0...web-v11.10.0) (2026-10-30)


### Features

* **slide:** add native-pptx route via upstream ppt-master ([dce69cc](https://github.com/first-fluke/oh-my-agent/commit/dce69cc37d6cc367bf3ed3442aa0241c8928e718))


### Refactoring

* **cli:** install upstream skills via skills cli, drop tarballs ([6965f73](https://github.com/first-fluke/oh-my-agent/commit/6965f739ff36381c0a06fa94f915f87ab69c93ed))

## [11.9.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.8.0...web-v11.9.0) (2026-10-29)


### Features

* **mobile:** add kotlin-android variant ([f7f1dfa](https://github.com/first-fluke/oh-my-agent/commit/f7f1dfa69f3c65f02ccc1ac4e2203dfbb3c8272f))

## [11.8.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.7.1...web-v11.8.0) (2026-10-28)


### Features

* **install:** scope native plugins and workflow availability ([57fde58](https://github.com/first-fluke/oh-my-agent/commit/57fde5804aecccfb5fe0e958d5d6d5a1e0fdc010))

## [11.7.1](https://github.com/first-fluke/oh-my-agent/compare/web-v11.7.0...web-v11.7.1) (2026-10-28)


### Bug Fixes

* **docs:** resolve setup links from fallback locales ([d870a5e](https://github.com/first-fluke/oh-my-agent/commit/d870a5ec96a3bd3bffd1efd4e93f9d2052d89d26))

## [11.7.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.6.0...web-v11.7.0) (2026-10-28)


### Features

* **web:** add task guides and a worked repair ([95a1e51](https://github.com/first-fluke/oh-my-agent/commit/95a1e51e578ec3ba6099a66f111e7c4893c98081))

## [11.6.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.5.0...web-v11.6.0) (2026-10-27)


### Features

* **install:** add selective setup and reliable plugin wiring ([2a29d3a](https://github.com/first-fluke/oh-my-agent/commit/2a29d3a8eb4d760e4e4000b484c9f04761c59f5c))

## [11.5.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.4.0...web-v11.5.0) (2026-10-26)


### Features

* **search:** add exa provider and simplify search routing ([aafee62](https://github.com/first-fluke/oh-my-agent/commit/aafee62fe5f9846bd8213b59610a35a9b1360318))

## [11.4.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.3.3...web-v11.4.0) (2026-10-24)


### Features

* **agent:** enforce session deadlines and owned process cancellation ([6dc64fa](https://github.com/first-fluke/oh-my-agent/commit/6dc64fa7dd8f887a4a1c88595d89aebb9f307025))

## [11.3.3](https://github.com/first-fluke/oh-my-agent/compare/web-v11.3.2...web-v11.3.3) (2026-10-22)


### Bug Fixes

* **install:** require consent before removing other tools ([cd9cb2f](https://github.com/first-fluke/oh-my-agent/commit/cd9cb2ffe7c3793c5df36b5834e6cb76fbd1be4f))

## [11.3.2](https://github.com/first-fluke/oh-my-agent/compare/web-v11.3.1...web-v11.3.2) (2026-10-22)


### Documentation

* resolve the agent results link in fallback locales ([62a370e](https://github.com/first-fluke/oh-my-agent/commit/62a370e5d2b24a5348e37017b6946891bd2efd94))

## [11.3.1](https://github.com/first-fluke/oh-my-agent/compare/web-v11.3.0...web-v11.3.1) (2026-10-22)


### Bug Fixes

* **docs:** keep generated catalog comments valid in MDX ([799a81f](https://github.com/first-fluke/oh-my-agent/commit/799a81f3241d54356cee680c366db2ef6ab4f677))

## [11.3.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.2.2...web-v11.3.0) (2026-10-22)


### Features

* **media:** support existing video and audio processing ([dbbce44](https://github.com/first-fluke/oh-my-agent/commit/dbbce440a82d40aa720afa4844e09aad948f28c0))


### Documentation

* sync generated media skill catalogs ([4ea4376](https://github.com/first-fluke/oh-my-agent/commit/4ea4376346c60b64f159c3a8d9b0d4a6741e39a7))

## [11.2.2](https://github.com/first-fluke/oh-my-agent/compare/web-v11.2.1...web-v11.2.2) (2026-10-21)


### Bug Fixes

* **hooks:** bind stop gates to checked code ([22b860d](https://github.com/first-fluke/oh-my-agent/commit/22b860d93d713f3df6b4b32d41a40d10ff078b71)), closes [#911](https://github.com/first-fluke/oh-my-agent/issues/911)

## [11.2.1](https://github.com/first-fluke/oh-my-agent/compare/web-v11.2.0...web-v11.2.1) (2026-10-20)


### Documentation

* simplify prose across multilingual web guides ([eca45a8](https://github.com/first-fluke/oh-my-agent/commit/eca45a83465b6e8f476f88b1c802bc47fcb9f21f))

## [11.2.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.1.0...web-v11.2.0) (2026-10-20)


### Features

* **hooks:** report diagnostic changes after native edits ([263efba](https://github.com/first-fluke/oh-my-agent/commit/263efba689424e9359e321996f4414c0dfb259a7))
* **runtime:** capture native tool traces and spawn usage ([f234619](https://github.com/first-fluke/oh-my-agent/commit/f2346196635ff45d92a197c4330d0d39d3737fd9))


### Documentation

* mark optional stack manifest references ([c5f4b1c](https://github.com/first-fluke/oh-my-agent/commit/c5f4b1c466ff404e5d5e3fa1f0bb28a98755773f))

## [11.1.0](https://github.com/first-fluke/oh-my-agent/compare/web-v11.0.4...web-v11.1.0) (2026-10-15)


### Features

* **docs:** consolidate artifact storage and migrate legacy paths ([c9169af](https://github.com/first-fluke/oh-my-agent/commit/c9169afa163ddaa76da1a2daec5b7ac8cec2be6e))

## [11.0.4](https://github.com/first-fluke/oh-my-agent/compare/web-v11.0.3...web-v11.0.4) (2026-10-15)


### Bug Fixes

* **config:** save preferences where they take effect in CUE projects ([6ca1310](https://github.com/first-fluke/oh-my-agent/commit/6ca131083b3b2d82ee04dfe83c7fbb640105dd1f))
* **update:** remove stray template configs and flag the old timezone ([99a6bf6](https://github.com/first-fluke/oh-my-agent/commit/99a6bf68aa51d485c69137bc4e0b088ba8253510))


### Documentation

* **cli:** describe qa verification as having no mechanical checks ([c07b62d](https://github.com/first-fluke/oh-my-agent/commit/c07b62d06bd7d80489ef299d3ab36e8ffce0e3d3))

## [11.0.3](https://github.com/first-fluke/oh-my-agent/compare/web-v11.0.2...web-v11.0.3) (2026-10-15)


### Bug Fixes

* **cli:** name the replacement for removed command spellings ([d1b2eae](https://github.com/first-fluke/oh-my-agent/commit/d1b2eae662007ccd9b6b805b9a8e43f9e508a8b2))
* **explain:** date artifacts in the configured timezone ([f2b2342](https://github.com/first-fluke/oh-my-agent/commit/f2b2342caac886232dbb68ea787696dc7d053d33))
* **install:** stop shipping maintainer defaults to every install ([2a8826d](https://github.com/first-fluke/oh-my-agent/commit/2a8826d3f564cad65e550eb4750b398b361442d0))


### Documentation

* sync supported agents, the spec, and the READMEs with the code ([fd4ae27](https://github.com/first-fluke/oh-my-agent/commit/fd4ae27270163cc3486962ba8748f4148f9be455))

## [11.0.2](https://github.com/first-fluke/oh-my-agent/compare/web-v11.0.1...web-v11.0.2) (2026-10-15)


### Bug Fixes

* **hooks:** persist workflows invoked as slash commands ([a4f5975](https://github.com/first-fluke/oh-my-agent/commit/a4f5975c6afba0befc2a784884ef3542f69711d3))


### Documentation

* **web:** document the global oma install and slash persistence ([fec9970](https://github.com/first-fluke/oh-my-agent/commit/fec9970786bbfe98ef7b09c9b4d14e648268711e))

## [11.0.1](https://github.com/first-fluke/oh-my-agent/compare/web-v11.0.0...web-v11.0.1) (2026-10-14)


### Documentation

* **cli:** regenerate the registry and note hidden internal commands ([2869c83](https://github.com/first-fluke/oh-my-agent/commit/2869c83a42d3de4f0ca388046e6cfa8141bc6f81))

## [11.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v10.0.1...web-v11.0.0) (2026-10-14)


### ⚠ BREAKING CHANGES

* **cli:** `oma skills matrix` is rejected like the other plural spellings; use `oma skill matrix`.

### Bug Fixes

* **cli:** publish skills matrix as skill matrix ([52ae343](https://github.com/first-fluke/oh-my-agent/commit/52ae343dbd20dfd3551d8fd7a995d4827a021eb8))

## [10.0.1](https://github.com/first-fluke/oh-my-agent/compare/web-v10.0.0...web-v10.0.1) (2026-10-14)


### Documentation

* **i18n:** sync 11 locales with the improved web docs ([1a08546](https://github.com/first-fluke/oh-my-agent/commit/1a0854625389c43787e5c8794ce5f2c296f96d15))
* **web:** add diagrams, decision tables, and a glossary ([cc4a891](https://github.com/first-fluke/oh-my-agent/commit/cc4a891ba19af10b98b77686c514ea8b351cd839))

## [10.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v9.0.0...web-v10.0.0) (2026-10-11)


### ⚠ BREAKING CHANGES

* **emit:** Root plugin skills now require the shared skills tree. Use OMA preset installation instead of npx skills or APM installation.

### Bug Fixes

* **emit:** share resources once in full plugin packages ([0f7024e](https://github.com/first-fluke/oh-my-agent/commit/0f7024ea329d2cc7ab8b9d9fadb5e175048b204d))

## [9.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v8.0.0...web-v9.0.0) (2026-10-10)


### ⚠ BREAKING CHANGES

* **security:** replace the oma-deepsec skill and /deepsec workflow with oma-security and /security without compatibility aliases. Deepsec remains the default source scanning engine.

### Features

* **security:** replace deepsec workflow with security ([43200a2](https://github.com/first-fluke/oh-my-agent/commit/43200a28e580055422070d4ca62bfb0d8d0a2299))

## [8.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v7.2.0...web-v8.0.0) (2026-10-09)


### ⚠ BREAKING CHANGES

* **home:** OMA_HOME selects the global data home rather than a project installation target. Global storage now uses ~/.oma by default; old paths require migration and are not read as runtime fallbacks.

### Features

* **home:** unify global storage and default memory setup ([b3607ff](https://github.com/first-fluke/oh-my-agent/commit/b3607ffbb4551e29e1e0523079be30edd5888d10))


### Bug Fixes

* **schedule:** preserve internal services during orphan pruning ([663574c](https://github.com/first-fluke/oh-my-agent/commit/663574c50c3652c6b257aaa4958323e4043d9edf))

## [7.2.0](https://github.com/first-fluke/oh-my-agent/compare/web-v7.1.3...web-v7.2.0) (2026-10-08)


### Features

* **state:** capture and verify agent decisions ([b4d76a7](https://github.com/first-fluke/oh-my-agent/commit/b4d76a7185d1a25fe1fc2071f58871684fafa5db))

## [7.1.3](https://github.com/first-fluke/oh-my-agent/compare/web-v7.1.2...web-v7.1.3) (2026-10-07)


### Bug Fixes

* **verify:** bind evidence to exact task and run receipts ([859c300](https://github.com/first-fluke/oh-my-agent/commit/859c300128372bc5db271827ef7de8302413de10))

## [7.1.2](https://github.com/first-fluke/oh-my-agent/compare/web-v7.1.1...web-v7.1.2) (2026-10-05)


### Documentation

* **cli:** document explain lint and the template option ([8a7a85c](https://github.com/first-fluke/oh-my-agent/commit/8a7a85c3db33b14ad747123c1ca3dcee396bcd41))

## [7.1.1](https://github.com/first-fluke/oh-my-agent/compare/web-v7.1.0...web-v7.1.1) (2026-10-05)


### Documentation

* **cli:** document trajectory vendors and explain render ([316e372](https://github.com/first-fluke/oh-my-agent/commit/316e372db30548728f493bb1c7322ec736c96591))

## [7.1.0](https://github.com/first-fluke/oh-my-agent/compare/web-v7.0.5...web-v7.1.0) (2026-10-05)


### Features

* **state:** add session trajectory viewer ([c59c821](https://github.com/first-fluke/oh-my-agent/commit/c59c8213f308569e458e9c9cb12722da67e3a21a))

## [7.0.5](https://github.com/first-fluke/oh-my-agent/compare/web-v7.0.4...web-v7.0.5) (2026-10-03)


### Documentation

* drop stale token figures and fix agent spawn flags ([3cf73e8](https://github.com/first-fluke/oh-my-agent/commit/3cf73e8b8b709246c7021d31126415ab8f083c9f))
* **i18n:** render CJK bold labels and fix copied table rows ([8c2f1ca](https://github.com/first-fluke/oh-my-agent/commit/8c2f1ca64ea2f0f907e37f380244adca8c47d468))
* **i18n:** retranslate the ru, vi, and zh CLI references ([2097d8d](https://github.com/first-fluke/oh-my-agent/commit/2097d8dadd532889cc5ddd90e8c9d9fd0a67ab91))

## [7.0.4](https://github.com/first-fluke/oh-my-agent/compare/web-v7.0.3...web-v7.0.4) (2026-10-03)


### Documentation

* **cli:** stop the /setup paragraph rendering as a heading ([2076a2d](https://github.com/first-fluke/oh-my-agent/commit/2076a2d46fc1660f79be9baac6dd46c5a9c2ad2c))
* **i18n:** sync translations with the English docs ([92dd632](https://github.com/first-fluke/oh-my-agent/commit/92dd632aa668559f8f3d86bce9ecfb2f2fbb43c1))

## [7.0.3](https://github.com/first-fluke/oh-my-agent/compare/web-v7.0.2...web-v7.0.3) (2026-10-03)


### Bug Fixes

* **agents:** raise the subagent turn limit to 100 ([f4945be](https://github.com/first-fluke/oh-my-agent/commit/f4945be84e256297830a3318a7b0d8d45c0b3c59))


### Documentation

* lead new users through one scoped first task ([b96655e](https://github.com/first-fluke/oh-my-agent/commit/b96655eaabe5690e2bec7474275cf9b15e5a9a41))

## [7.0.2](https://github.com/first-fluke/oh-my-agent/compare/web-v7.0.1...web-v7.0.2) (2026-10-03)


### Bug Fixes

* **agent:** run codex subagents in the workspace-write sandbox ([60db173](https://github.com/first-fluke/oh-my-agent/commit/60db1730d2b02a85b1d5fc7449d9dee4b41972cd))
* **hook:** drop only duplicate deliveries from a second registration ([f0d5ed3](https://github.com/first-fluke/oh-my-agent/commit/f0d5ed33b90ff0bc3584f28d18ed1a9ae5f9473f))
* **hook:** require explicit triggers for persistent workflows ([40d61f4](https://github.com/first-fluke/oh-my-agent/commit/40d61f4e470b0dd2903f721971127f8e8c7bf093))
* **update:** install from the checksum-verified release asset ([5101552](https://github.com/first-fluke/oh-my-agent/commit/510155295a72dbf5e38141a3fbb26b0dbcb99617))

## [7.0.1](https://github.com/first-fluke/oh-my-agent/compare/web-v7.0.0...web-v7.0.1) (2026-10-01)


### Bug Fixes

* **hooks:** hide native-search bypass from project source ([c8f4f9b](https://github.com/first-fluke/oh-my-agent/commit/c8f4f9b5a12cd7ab89e252db4ceff2c99c30a7c8))

## [7.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v6.10.2...web-v7.0.0) (2026-09-23)


### ⚠ BREAKING CHANGES

* **video:** the `video.remotion` config key is now `video.hyperframes`, and `--compositor remotion` is replaced by `--compositor hyperframes`.

### Features

* **video:** replace remotion compositor with hyperframes ([55a7461](https://github.com/first-fluke/oh-my-agent/commit/55a74610917fa4ab2430dede816103163403ea38))

## [6.10.2](https://github.com/first-fluke/oh-my-agent/compare/web-v6.10.1...web-v6.10.2) (2026-09-22)


### Bug Fixes

* **hooks:** allow native search in provider-excluded paths ([#806](https://github.com/first-fluke/oh-my-agent/issues/806)) ([da6cc67](https://github.com/first-fluke/oh-my-agent/commit/da6cc678071b61a8b6283958c585902a07de4947))

## [6.10.1](https://github.com/first-fluke/oh-my-agent/compare/web-v6.10.0...web-v6.10.1) (2026-09-21)


### Documentation

* **cli:** replace removed -m/--model spawn flag with --vendor ([#804](https://github.com/first-fluke/oh-my-agent/issues/804)) ([90e426d](https://github.com/first-fluke/oh-my-agent/commit/90e426d85460a473ce04c24c5d5ba2d2f61318a9))
* lead install CTA with npx skills add ([#801](https://github.com/first-fluke/oh-my-agent/issues/801)) ([51cbf62](https://github.com/first-fluke/oh-my-agent/commit/51cbf62513b6b2eab178fbfa6e3c924f8f3390cf))

## [6.10.0](https://github.com/first-fluke/oh-my-agent/compare/web-v6.9.3...web-v6.10.0) (2026-09-19)


### Features

* **link:** manage AGENTS.md only and retire CLAUDE.md OMA block ([f81c5a4](https://github.com/first-fluke/oh-my-agent/commit/f81c5a4c661b314d721a57a95fa952c9ea4b8b00))

## [6.9.3](https://github.com/first-fluke/oh-my-agent/compare/web-v6.9.2...web-v6.9.3) (2026-09-19)


### Bug Fixes

* **schedule:** keep pre-rename OS registrations working and resync stale jobs ([428e80e](https://github.com/first-fluke/oh-my-agent/commit/428e80e93fa9e4e6e9776e755ee57af4ba5cd929))

## [6.9.2](https://github.com/first-fluke/oh-my-agent/compare/web-v6.9.1...web-v6.9.2) (2026-09-18)


### Documentation

* **i18n:** add ja and zh harness-evolution guides and harden source link ([99ef73b](https://github.com/first-fluke/oh-my-agent/commit/99ef73bcafcb465cde403e072c4464fd7de45bae))
* **i18n:** add Korean harness-evolution guide and sidebar entry ([f8de2a9](https://github.com/first-fluke/oh-my-agent/commit/f8de2a93684c7f79448a005e0fc6d97619fb59cc))

## [6.9.1](https://github.com/first-fluke/oh-my-agent/compare/web-v6.9.0...web-v6.9.1) (2026-09-18)


### Bug Fixes

* **link:** refuse project-mode link and update from HOME ([8e9465b](https://github.com/first-fluke/oh-my-agent/commit/8e9465b4ba7e0e1ba267b6993c2d29c11e3b6641))

## [6.9.0](https://github.com/first-fluke/oh-my-agent/compare/web-v6.8.1...web-v6.9.0) (2026-09-18)


### Features

* **hooks:** enforce code-intelligence provider with PreToolUse guard ([b5a5598](https://github.com/first-fluke/oh-my-agent/commit/b5a5598a38f08e7acf9f945d75dc5aee7ed16260))

## [6.8.1](https://github.com/first-fluke/oh-my-agent/compare/web-v6.8.0...web-v6.8.1) (2026-09-15)


### Documentation

* **i18n:** add harness incident guides for all locales ([e41fd5e](https://github.com/first-fluke/oh-my-agent/commit/e41fd5e749c2ea205d08a0b883627ef67afd2f58))

## [6.8.0](https://github.com/first-fluke/oh-my-agent/compare/web-v6.7.0...web-v6.8.0) (2026-09-15)


### Features

* **qwen:** support native agents and reinforce serena hooks ([b2340ee](https://github.com/first-fluke/oh-my-agent/commit/b2340eedd1f9d75699f7a83306da0d0a8460bbff))


### Bug Fixes

* **qwen:** align hooks with the shared code intelligence primer ([23a2b15](https://github.com/first-fluke/oh-my-agent/commit/23a2b15186aad795053ec18e29f26d31daec71b1))

## [6.7.0](https://github.com/first-fluke/oh-my-agent/compare/web-v6.6.0...web-v6.7.0) (2026-09-15)


### Features

* **harness:** add budgeted project skill evolution ([23484f1](https://github.com/first-fluke/oh-my-agent/commit/23484f17f9c14014c25c6d7cd6ac9168e7d4ee91))


### Bug Fixes

* **docs:** resolve harness links across locales ([dea8fdb](https://github.com/first-fluke/oh-my-agent/commit/dea8fdb0734a202160df75d6f90677496b11bc71))

## [6.6.0](https://github.com/first-fluke/oh-my-agent/compare/web-v6.5.0...web-v6.6.0) (2026-09-14)


### Features

* **hooks:** announce harness changes once at session start ([e289ff2](https://github.com/first-fluke/oh-my-agent/commit/e289ff2f871d98d335b02081de5db59a22f98783))
* **skills:** adopt the meta-optimized procedure and surface harness evolution ([3388a33](https://github.com/first-fluke/oh-my-agent/commit/3388a33edcd004a5a83fdc4dca6d5e9901e0f788))
* **skills:** narrate promotions and show the evolution loop in doctor ([27907b1](https://github.com/first-fluke/oh-my-agent/commit/27907b1d64b653ba595a0f1d679347a9ebbd25c6))


### Bug Fixes

* **skills:** keep evolution procedure out of the eval fixtures updates clear ([1680ef7](https://github.com/first-fluke/oh-my-agent/commit/1680ef7e3664ae2aa1e3f40b39e5b6126749d21e))

## [6.5.0](https://github.com/first-fluke/oh-my-agent/compare/web-v6.4.0...web-v6.5.0) (2026-09-14)


### Features

* **agent:** preserve run output so failures can become incidents ([c77e405](https://github.com/first-fluke/oh-my-agent/commit/c77e4059bb92c04075ca5062798908322f58b15a))
* **eval:** account vendor-reported tokens and cost per dispatch ([d949f97](https://github.com/first-fluke/oh-my-agent/commit/d949f973455dd2b2d87b06de051e90e6057fadf8))
* **harness:** add incident regression capture and evidence replay ([6617108](https://github.com/first-fluke/oh-my-agent/commit/6617108258c1067fa4fc591ad5c4d1c153984c6b))
* **harness:** capture failed runs as incidents from their task contracts ([26d2632](https://github.com/first-fluke/oh-my-agent/commit/26d26325e1899ccdb91b97fedb90c61d7c18db34))
* **harness:** promote incidents to skill fixtures and close the feedback loop ([5809e63](https://github.com/first-fluke/oh-my-agent/commit/5809e633f00f8ee29d2e340ac3715bc2b94cb5de))
* **harness:** record execution conditions, env allowlist, and arm traces ([815339f](https://github.com/first-fluke/oh-my-agent/commit/815339f2fb869f5cdcab39193c564b71d7c86c3c))
* **harness:** scan failed agent runs for uncaptured incidents ([cec500c](https://github.com/first-fluke/oh-my-agent/commit/cec500ca73c01abd9d8d521ea183094203843afd))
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


### Bug Fixes

* **harness:** read the answer out of preserved run envelopes and route incidents to skills ([1a48496](https://github.com/first-fluke/oh-my-agent/commit/1a4849646ae18b1bbabf7da2000aa64856a58893))
* **skills:** allow 180s per eval dispatch ([cca995d](https://github.com/first-fluke/oh-my-agent/commit/cca995de938aae3e5c374f1a66c25018e1f212be))
* **skills:** fall back to a cross-domain neighbor sample for negative transfer ([356710e](https://github.com/first-fluke/oh-my-agent/commit/356710ea16c996166ca6ea78af2d17674c769fdf))
* **skills:** retry a timed-out eval dispatch once ([c4695b5](https://github.com/first-fluke/oh-my-agent/commit/c4695b5e81b1157d3fc161b9614e57f4473d6f4c))


### Performance

* **skills:** run live eval dispatches through a bounded parallel pool ([e539eb1](https://github.com/first-fluke/oh-my-agent/commit/e539eb17e0d8c57b4d156605a0c844ea87beb70f))


### Documentation

* **cli:** list skill promotions, rollback, --trials, and --routing ([01b0e91](https://github.com/first-fluke/oh-my-agent/commit/01b0e91a3445a7517551d574204238eb4663303a))
* **skills:** document meta-optimization concurrency ([09200a9](https://github.com/first-fluke/oh-my-agent/commit/09200a94efa0fa4450889614339a61ba7267d65e))
* **skills:** note blocked inner runs and headroom in meta-optimization ([b8b917b](https://github.com/first-fluke/oh-my-agent/commit/b8b917bd43fe927b2ce7be51b26c9e78bcefe114))

## [6.4.0](https://github.com/first-fluke/oh-my-agent/compare/web-v6.3.6...web-v6.4.0) (2026-09-12)


### Features

* **providers:** register gortex project and excludes on install/update ([0963c30](https://github.com/first-fluke/oh-my-agent/commit/0963c307ecd9878ba5f97fb6051dcbe398024fdf))

## [6.3.6](https://github.com/first-fluke/oh-my-agent/compare/web-v6.3.5...web-v6.3.6) (2026-09-12)


### Bug Fixes

* **skills:** simplify prompts and context loading ([7e4c0d1](https://github.com/first-fluke/oh-my-agent/commit/7e4c0d1960c5b050ea239e0dc342ba40a219fcd6))

## [6.3.5](https://github.com/first-fluke/oh-my-agent/compare/web-v6.3.4...web-v6.3.5) (2026-09-10)


### Documentation

* **cli:** remove command count and version snapshots ([4a9c1d9](https://github.com/first-fluke/oh-my-agent/commit/4a9c1d92b5c44ef41878870ecc704e3b25428557))

## [6.3.4](https://github.com/first-fluke/oh-my-agent/compare/web-v6.3.3...web-v6.3.4) (2026-09-10)


### Documentation

* **web:** expand guides across all locales ([e2852d5](https://github.com/first-fluke/oh-my-agent/commit/e2852d516b045929576fcecc1e560c700dd2d9ac))

## [6.3.3](https://github.com/first-fluke/oh-my-agent/compare/web-v6.3.2...web-v6.3.3) (2026-09-09)


### Bug Fixes

* **agent:** update codex write-mode flag ([484e399](https://github.com/first-fluke/oh-my-agent/commit/484e3993f9c60ecfdc530155ef01579d487b8ed4))

## [6.3.2](https://github.com/first-fluke/oh-my-agent/compare/web-v6.3.1...web-v6.3.2) (2026-09-09)


### Documentation

* **web:** fix capability providers link ([855a578](https://github.com/first-fluke/oh-my-agent/commit/855a57836907bc90efc9e181e894a4109d527c7e))

## [6.3.1](https://github.com/first-fluke/oh-my-agent/compare/web-v6.3.0...web-v6.3.1) (2026-09-08)


### Documentation

* **i18n:** refine awkward literal translation of axis and dimension in Korean docs ([a9e8156](https://github.com/first-fluke/oh-my-agent/commit/a9e8156e58e4f6e3fd173152608d923262c46153))
* update code-intelligence providers, cue config, and vendor matrix ([3c18f72](https://github.com/first-fluke/oh-my-agent/commit/3c18f72eddef40a6f797e8240e52622dec48a092))

## [6.3.0](https://github.com/first-fluke/oh-my-agent/compare/web-v6.2.0...web-v6.3.0) (2026-09-08)


### Features

* **cli:** add free provider routing and local config overrides ([7ae1ad1](https://github.com/first-fluke/oh-my-agent/commit/7ae1ad1c84882a83710b70d12b2b94a4d51caf78))

## [6.2.0](https://github.com/first-fluke/oh-my-agent/compare/web-v6.1.0...web-v6.2.0) (2026-09-08)


### Features

* **agent:** add checkpoint-gated vendor failover ([8a16eb3](https://github.com/first-fluke/oh-my-agent/commit/8a16eb384e70550691028603e00d7a7bce315988))
* **state:** add global session discovery and profile commands ([8e48491](https://github.com/first-fluke/oh-my-agent/commit/8e484916fd0172513d61ccccfa7e718a01288792))

## [6.1.0](https://github.com/first-fluke/oh-my-agent/compare/web-v6.0.1...web-v6.1.0) (2026-09-06)


### Features

* **config:** add CUE support and automatic vendor model selection ([b3e38e9](https://github.com/first-fluke/oh-my-agent/commit/b3e38e9d3802211c00b73f16b90264b578e81fb4))

## [6.0.1](https://github.com/first-fluke/oh-my-agent/compare/web-v6.0.0...web-v6.0.1) (2026-09-06)


### Documentation

* **workflows:** clarify selection guidance across all locales ([161e24f](https://github.com/first-fluke/oh-my-agent/commit/161e24f99dd0e13dd59a742353c5fb19ec915238)), closes [#665](https://github.com/first-fluke/oh-my-agent/issues/665)

## [6.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v5.1.1...web-v6.0.0) (2026-09-05)


### ⚠ BREAKING CHANGES

* **cli:** Colon commands, former command aliases and renamed option spellings are removed. Use the command mapping in docs/cli-command-standardization.md. The describe command reports canonical paths only. After upgrading, run oma schedule sync to rewrite OS jobs and oma link or oma update to refresh project hook wrappers.

### Features

* **cli:** standardize command paths and remove legacy syntax ([43b3fc7](https://github.com/first-fluke/oh-my-agent/commit/43b3fc71c15ddbc2228e85df1e1a977fb2cd44ca))

## [5.1.1](https://github.com/first-fluke/oh-my-agent/compare/web-v5.1.0...web-v5.1.1) (2026-09-05)


### Documentation

* remove playwright references from markdown guidance ([2ffa537](https://github.com/first-fluke/oh-my-agent/commit/2ffa5374f726f58ce81aa588d8252001f27eea26))

## [5.1.0](https://github.com/first-fluke/oh-my-agent/compare/web-v5.0.0...web-v5.1.0) (2026-08-30)


### Features

* **skills:** add persistent WikiSkill evolution ([f437140](https://github.com/first-fluke/oh-my-agent/commit/f437140ef8491270edabb63692dd49743c20f46d))


### Documentation

* **skills:** document WikiSkill evolution ([9f2c331](https://github.com/first-fluke/oh-my-agent/commit/9f2c331b388a387f11d4047c55a2b260df00a4c6))

## [5.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v4.2.5...web-v5.0.0) (2026-08-30)


### ⚠ BREAKING CHANGES

* **market:** `oma market harvest|score|fuse|cluster|render| discover-competitors` and OMA_MARKET_MOCK fixture replay are removed; use `oma market run` (last30days flags, `--mock` for offline runs).

### Features

* **diagram:** add archify diagram engine with always-latest managed install ([5da4b9e](https://github.com/first-fluke/oh-my-agent/commit/5da4b9e3be800c98931a00a3adfb3def3733f1ff))
* **market:** run research on the always-latest last30days engine ([8bc9e91](https://github.com/first-fluke/oh-my-agent/commit/8bc9e91fe9d9d40b78c20c8435891fe5690f2741))
* **video:** author Remotion compositions per run on the latest Remotion ([88eb9b0](https://github.com/first-fluke/oh-my-agent/commit/88eb9b0d81773aa34992e383b8f49bc4c6825bd0))

## [4.2.5](https://github.com/first-fluke/oh-my-agent/compare/web-v4.2.4...web-v4.2.5) (2026-08-27)


### Bug Fixes

* **hooks:** stop writing Grok state rules files ([37bf25d](https://github.com/first-fluke/oh-my-agent/commit/37bf25d644e6bb44cfc4e982d0bc6f1985e52be4))

## [4.2.4](https://github.com/first-fluke/oh-my-agent/compare/web-v4.2.3...web-v4.2.4) (2026-08-23)


### Refactoring

* **skills:** standardize capability-based skill names ([b35d07c](https://github.com/first-fluke/oh-my-agent/commit/b35d07c403e191fa8b933807dda75ce2bf38ef85))

## [4.2.3](https://github.com/first-fluke/oh-my-agent/compare/web-v4.2.2...web-v4.2.3) (2026-08-20)


### Documentation

* **i18n:** fix corrupted model_preset key across locales ([0b9e53e](https://github.com/first-fluke/oh-my-agent/commit/0b9e53e763c7616ef56d4ce225fad74c878c61e5))
* **i18n:** review korean docs and sync with english source ([8a93dd8](https://github.com/first-fluke/oh-my-agent/commit/8a93dd8d451668aea897e1ba467e238a678946b6))
* reference oma-translator language profiles ([d5063fe](https://github.com/first-fluke/oh-my-agent/commit/d5063feb895b89df3168457312ba45cf11a9aa63))

## [4.2.2](https://github.com/first-fluke/oh-my-agent/compare/web-v4.2.1...web-v4.2.2) (2026-08-16)


### Bug Fixes

* **vendors:** treat opencode as authed when any provider has a credential ([0ac6762](https://github.com/first-fluke/oh-my-agent/commit/0ac6762448c19131a23dda307c9eff78ee83946c))

## [4.2.1](https://github.com/first-fluke/oh-my-agent/compare/web-v4.2.0...web-v4.2.1) (2026-08-16)


### Bug Fixes

* **doctor:** check the row's opencode provider in --profile ([1f3bd1b](https://github.com/first-fluke/oh-my-agent/commit/1f3bd1b25d538a2d513e04c9a2cd66029fd60910)), closes [#699](https://github.com/first-fluke/oh-my-agent/issues/699)

## [4.2.0](https://github.com/first-fluke/oh-my-agent/compare/web-v4.1.3...web-v4.2.0) (2026-08-14)


### Features

* **harness:** add isolated harness evaluation ([f3f4393](https://github.com/first-fluke/oh-my-agent/commit/f3f43930917cbf2f103108af0a903133a88c81b8))

## [4.1.3](https://github.com/first-fluke/oh-my-agent/compare/web-v4.1.2...web-v4.1.3) (2026-08-13)


### Bug Fixes

* **skills:** reject stale rollout replay in skill eval ([0356e5d](https://github.com/first-fluke/oh-my-agent/commit/0356e5df21fb0502270e4f5706268037c682c41d))


### Documentation

* replace the token-savings claim with measured, reproducible numbers ([1661967](https://github.com/first-fluke/oh-my-agent/commit/166196759c01d2591141e67c5fb9c83dcd95a78f))
* **skills:** point the loading policy at resources that exist ([74e0aac](https://github.com/first-fluke/oh-my-agent/commit/74e0aac464222ee63d5e21a621d94d7994abb670))
* **skills:** replace unreachable context budget with measured costs ([87e77ee](https://github.com/first-fluke/oh-my-agent/commit/87e77ee08e233eac7ffa8a294a018fc2d3b6ba34))
* state token savings as overhead reduction, not total tokens ([62de0cf](https://github.com/first-fluke/oh-my-agent/commit/62de0cfb02a660d8e8a7162f33e988dacae84612))

## [4.1.2](https://github.com/first-fluke/oh-my-agent/compare/web-v4.1.1...web-v4.1.2) (2026-08-12)


### Documentation

* reposition readme around mechanical verification ([1894e3a](https://github.com/first-fluke/oh-my-agent/commit/1894e3a7359506e17c42498056fb33278794efbe))

## [4.1.1](https://github.com/first-fluke/oh-my-agent/compare/web-v4.1.0...web-v4.1.1) (2026-08-06)


### Documentation

* **cli:** document goal:set, spawn exit 3, and stop-gate integration ([b74514a](https://github.com/first-fluke/oh-my-agent/commit/b74514ac4756b8785f1599fcdd42d62779833576))

## [4.1.0](https://github.com/first-fluke/oh-my-agent/compare/web-v4.0.3...web-v4.1.0) (2026-08-01)


### Features

* **orchestrate:** create a plan inline when none is usable ([faaab26](https://github.com/first-fluke/oh-my-agent/commit/faaab26d6c1a94d8f28c76dcb1811230f4352513)), closes [#665](https://github.com/first-fluke/oh-my-agent/issues/665)

## [4.0.3](https://github.com/first-fluke/oh-my-agent/compare/web-v4.0.2...web-v4.0.3) (2026-07-30)


### Bug Fixes

* **cli:** resolve install root in link instead of process.cwd() ([ee52eb5](https://github.com/first-fluke/oh-my-agent/commit/ee52eb57a371aefc2ef3fcba878edc7172a4777e)), closes [#658](https://github.com/first-fluke/oh-my-agent/issues/658)


### Documentation

* use relative paths for global-install cross-links ([0b82227](https://github.com/first-fluke/oh-my-agent/commit/0b8222763c554c5bae5bb3b8f6941d35f06cf938))

## [4.0.2](https://github.com/first-fluke/oh-my-agent/compare/web-v4.0.1...web-v4.0.2) (2026-07-27)


### Documentation

* sync skill docs with removed shared resources ([1d539be](https://github.com/first-fluke/oh-my-agent/commit/1d539bef72fc1074c7bc5afca58e91e74f2c2d4b))

## [4.0.1](https://github.com/first-fluke/oh-my-agent/compare/web-v4.0.0...web-v4.0.1) (2026-07-25)


### Bug Fixes

* **hooks:** stop baking an install-time oma path into oma-hook.sh ([10754d4](https://github.com/first-fluke/oh-my-agent/commit/10754d4838e96f7fdee30c8036aaca0c4f33b146))

## [4.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.20.1...web-v4.0.0) (2026-07-25)


### ⚠ BREAKING CHANGES

* **mcp:** `serena.mode` now defaults to `bridge` (shared per-project daemon); set `serena.mode: stdio` to restore one serena per session. `serena.bridge_host` / `serena.bridge_url` are removed. chrome-devtools is no longer wired by default — set `mcp.devtools_browsers: [chrome]` to keep it. context7 entries are rewritten from npx to https://mcp.context7.com/mcp.

### Features

* **mcp:** share one serena per project and trim per-session cost ([b9e5a99](https://github.com/first-fluke/oh-my-agent/commit/b9e5a99a6e888b4c7dd18d625f54cd70c65ccbad))

## [3.20.1](https://github.com/first-fluke/oh-my-agent/compare/web-v3.20.0...web-v3.20.1) (2026-07-19)


### Documentation

* add code-explainer guide and sync workflow references ([0fbafcd](https://github.com/first-fluke/oh-my-agent/commit/0fbafcdf124241ec5fc9259d32ea60bd8db39e6b))

## [3.20.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.19.0...web-v3.20.0) (2026-07-18)


### Features

* **cli:** add docs/plans to managed gitignore patterns ([876d881](https://github.com/first-fluke/oh-my-agent/commit/876d881b0b241b37b5470b56fd1b2a43ba2a2645))


### Documentation

* **workflows:** align workflow specs with audit findings ([d75672e](https://github.com/first-fluke/oh-my-agent/commit/d75672eb531b7487f761da25406944857a0564e9))

## [3.19.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.18.3...web-v3.19.0) (2026-07-17)


### Features

* **agents:** register refactor as canonical agent id ([22b8ff1](https://github.com/first-fluke/oh-my-agent/commit/22b8ff173483d1c55c5971a247093d286bb63743))


### Documentation

* **web:** sync ultrawork refine agent naming to refactor agent ([5ea2256](https://github.com/first-fluke/oh-my-agent/commit/5ea2256e6a52574ee7f377518c49d591b4ab3e37))

## [3.18.3](https://github.com/first-fluke/oh-my-agent/compare/web-v3.18.2...web-v3.18.3) (2026-07-17)


### Documentation

* **market:** fix phantom commands and sync skill docs with CLI ([32c3c86](https://github.com/first-fluke/oh-my-agent/commit/32c3c868b0bfb8640172a96c2f24bfd82eb9741b))

## [3.18.2](https://github.com/first-fluke/oh-my-agent/compare/web-v3.18.1...web-v3.18.2) (2026-07-17)


### Documentation

* **web:** drop oma-design examples references across locales ([f89cd12](https://github.com/first-fluke/oh-my-agent/commit/f89cd12a187dcdba0725fa911f9a68043466ede9))

## [3.18.1](https://github.com/first-fluke/oh-my-agent/compare/web-v3.18.0...web-v3.18.1) (2026-07-17)


### Documentation

* **video:** align skill docs with implementation, add script schema ([0ebb332](https://github.com/first-fluke/oh-my-agent/commit/0ebb332cb5a61bb9f4891f64cc1df6b5aaa2284d))
* **web:** propagate skill guidance sweep to docs and translations ([307e20a](https://github.com/first-fluke/oh-my-agent/commit/307e20a71bbeccc07b2630f4fd37bb0859137448))

## [3.18.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.17.8...web-v3.18.0) (2026-07-15)


### Features

* **install:** restore opt-in global git config for rerere and defaultBranch ([7da2c7d](https://github.com/first-fluke/oh-my-agent/commit/7da2c7d28a60871885a357289f305b20f7306528))

## [3.17.8](https://github.com/first-fluke/oh-my-agent/compare/web-v3.17.7...web-v3.17.8) (2026-07-12)


### Documentation

* document skills lint and cite anatomy-to-smells ([e4a6f74](https://github.com/first-fluke/oh-my-agent/commit/e4a6f74b75a7cea7a3a7080e0732acbb2b3147fe))
* resolve all 84 broken refs flagged by oma docs verify ([2bf619a](https://github.com/first-fluke/oh-my-agent/commit/2bf619a126181304f53d4577a77be67109f6cb13))
* **web:** retarget memory store paths to .agents/state/memories ([29f27e1](https://github.com/first-fluke/oh-my-agent/commit/29f27e1598e1ff580da0f63197ef608111599dc3))
* **web:** sync video guide with doctor install flags and --script ([c4443d5](https://github.com/first-fluke/oh-my-agent/commit/c4443d589bb79571e38463edb947c627a85a7ed6))

## [3.17.7](https://github.com/first-fluke/oh-my-agent/compare/web-v3.17.6...web-v3.17.7) (2026-07-11)


### Documentation

* **web:** document codex hook trust (TOFU) and the one-time /hooks step ([97bcb25](https://github.com/first-fluke/oh-my-agent/commit/97bcb25509371168302a1df055bb5211a69dfe8a))

## [3.17.6](https://github.com/first-fluke/oh-my-agent/compare/web-v3.17.5...web-v3.17.6) (2026-07-10)


### Bug Fixes

* **web:** inline docusaurus tsconfig to drop removed baseUrl ([160afe8](https://github.com/first-fluke/oh-my-agent/commit/160afe865889d7d5c259de31c4ae84bbfd54420d))

## [3.17.5](https://github.com/first-fluke/oh-my-agent/compare/web-v3.17.4...web-v3.17.5) (2026-07-07)


### Documentation

* **schedule:** fix rounding example and document windows cron shapes ([a1f00bd](https://github.com/first-fluke/oh-my-agent/commit/a1f00bd08af8057851006bed0467f077f4916ae4))

## [3.17.4](https://github.com/first-fluke/oh-my-agent/compare/web-v3.17.3...web-v3.17.4) (2026-07-04)


### Documentation

* **web:** add pi extension recipe for unregistered zai GLM models ([a7dae2c](https://github.com/first-fluke/oh-my-agent/commit/a7dae2c87dc3efa14fcd1348ed341a2fb953150f))

## [3.17.3](https://github.com/first-fluke/oh-my-agent/compare/web-v3.17.2...web-v3.17.3) (2026-07-04)


### Documentation

* **web:** document serena.auto_update in config semantics ([2fba9ac](https://github.com/first-fluke/oh-my-agent/commit/2fba9aca5fa45a14077929fb9c1fa0cf183e65b7))

## [3.17.2](https://github.com/first-fluke/oh-my-agent/compare/web-v3.17.1...web-v3.17.2) (2026-07-04)


### Documentation

* **web:** drop evaluator-tuning references from skills docs ([9a228cb](https://github.com/first-fluke/oh-my-agent/commit/9a228cbaf39ef458a01c87a6703f59b5a5e43232))

## [3.17.1](https://github.com/first-fluke/oh-my-agent/compare/web-v3.17.0...web-v3.17.1) (2026-06-22)


### Refactoring

* **contracts:** relocate generated API contracts out of skill SSOT ([275a475](https://github.com/first-fluke/oh-my-agent/commit/275a475cbc1602bf8a548e264287d4fdfdde932a))


### Documentation

* **guide:** document ZCode vendor integration ([3f2b85d](https://github.com/first-fluke/oh-my-agent/commit/3f2b85d4ce645ba1b8be43b6541ea4034eab56e0))

## [3.17.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.16.0...web-v3.17.0) (2026-06-18)


### Features

* **workflows:** replace pdf workflow with category-routed convert ([e3dca07](https://github.com/first-fluke/oh-my-agent/commit/e3dca0770441f22f7e2567b4066776c40fa96ae8))

## [3.16.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.15.0...web-v3.16.0) (2026-06-17)


### Features

* **kimi:** integrate Kimi Code CLI as a first-class vendor ([cb5561a](https://github.com/first-fluke/oh-my-agent/commit/cb5561af9cf0d83da39e71ac52f84863258bc1cf))

## [3.15.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.14.1...web-v3.15.0) (2026-06-16)


### Features

* **schedule:** add cross-vendor OS-level scheduler ([14eaa55](https://github.com/first-fluke/oh-my-agent/commit/14eaa550f8ad6b3fb2aaa1e6df1fc517e0dcfdc9))

## [3.14.1](https://github.com/first-fluke/oh-my-agent/compare/web-v3.14.0...web-v3.14.1) (2026-06-16)


### Documentation

* **cli:** document serena reaper commands and config ([605634c](https://github.com/first-fluke/oh-my-agent/commit/605634c6a1b3bb68f5e60862aa20ede64b132591))

## [3.14.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.13.1...web-v3.14.0) (2026-06-15)


### Features

* add OpenCode vendor support for subagent dispatch ([#544](https://github.com/first-fluke/oh-my-agent/issues/544)) ([fa224ac](https://github.com/first-fluke/oh-my-agent/commit/fa224ace76d3d7a6be9b7392ee820cfc05f3a7c2))


### Documentation

* document OpenCode per-agent model routing ([a8009f6](https://github.com/first-fluke/oh-my-agent/commit/a8009f67ea59c71ba8d6e799224eb334cca97230))
* **i18n:** sync OpenCode docs across 11 locales ([c10007a](https://github.com/first-fluke/oh-my-agent/commit/c10007a9990836dbb63c0c4fc8d08739d9e7523c))

## [3.13.1](https://github.com/first-fluke/oh-my-agent/compare/web-v3.13.0...web-v3.13.1) (2026-06-13)


### Documentation

* sync README and web/docs with actual CLI and skill/workflow surface ([5de4fc3](https://github.com/first-fluke/oh-my-agent/commit/5de4fc3ea700b17c92f7ba6bfa8861c943ec9a71))

## [3.13.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.12.0...web-v3.13.0) (2026-06-12)


### Features

* **update:** append missing template config keys to oma-config.yaml ([424fd9e](https://github.com/first-fluke/oh-my-agent/commit/424fd9e8f7755b334caf6c195fedb64e88a71105))

## [3.12.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.11.2...web-v3.12.0) (2026-06-11)


### Features

* **agents:** rename canonical agent id retrieval to explore ([3a26950](https://github.com/first-fluke/oh-my-agent/commit/3a2695019a34125e36f2efc86662d7c31e59e38e))

## [3.11.2](https://github.com/first-fluke/oh-my-agent/compare/web-v3.11.1...web-v3.11.2) (2026-06-11)


### Bug Fixes

* **install:** stop writing project-level .gemini/antigravity-cli ([dce2373](https://github.com/first-fluke/oh-my-agent/commit/dce237312b0642b72b37548141857586989af962))

## [3.11.1](https://github.com/first-fluke/oh-my-agent/compare/web-v3.11.0...web-v3.11.1) (2026-06-10)


### Documentation

* record per-vendor hook materialization and dispatch architecture ([65cf5a7](https://github.com/first-fluke/oh-my-agent/commit/65cf5a7a2e24f66732a7b7e24f6c64a3e8d893b4))

## [3.11.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.10.3...web-v3.11.0) (2026-06-08)


### Features

* **agent:** add pi as a per-agent dispatch vendor ([319bafe](https://github.com/first-fluke/oh-my-agent/commit/319bafe69137ebe5a7a4a1e1de908a849ad5e85f))

## [3.10.3](https://github.com/first-fluke/oh-my-agent/compare/web-v3.10.2...web-v3.10.3) (2026-06-07)


### Documentation

* document oma hook abi, debug path, and migration ([4ae137d](https://github.com/first-fluke/oh-my-agent/commit/4ae137df077266f429a0f8255507e28cadd9fd75))

## [3.10.2](https://github.com/first-fluke/oh-my-agent/compare/web-v3.10.1...web-v3.10.2) (2026-06-05)


### Bug Fixes

* **skills:** isolate eval baseline so utility lift is honest ([54e8b2a](https://github.com/first-fluke/oh-my-agent/commit/54e8b2a10aa05556a4dd4a7a37ea94105d5164fb))

## [3.10.1](https://github.com/first-fluke/oh-my-agent/compare/web-v3.10.0...web-v3.10.1) (2026-06-05)


### Bug Fixes

* **docs:** pin pattern-field anchor slug across locales ([6e0dea3](https://github.com/first-fluke/oh-my-agent/commit/6e0dea39c1d55ea9d7c0ae83d254c562c3a62d8b))

## [3.10.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.9.1...web-v3.10.0) (2026-06-05)


### Features

* **antigravity:** disable agy telemetry by default ([9f35a37](https://github.com/first-fluke/oh-my-agent/commit/9f35a37075cab46a5ec83c0e0125683d2251f3bf))


### Bug Fixes

* **docs:** use absolute doc links so the ko build passes ([a66ec28](https://github.com/first-fluke/oh-my-agent/commit/a66ec28a7f9f3e76c91752e36537fd01f589c0d8))

## [3.9.1](https://github.com/first-fluke/oh-my-agent/compare/web-v3.9.0...web-v3.9.1) (2026-06-04)


### Documentation

* document oma skills opt ([2d10f3e](https://github.com/first-fluke/oh-my-agent/commit/2d10f3e1f8e1c730b8e13fcf61c30788db6e412f))

## [3.9.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.8.2...web-v3.9.0) (2026-06-04)


### Features

* **video:** oma-video skill, /video workflow, and key-optional CLI ([#482](https://github.com/first-fluke/oh-my-agent/issues/482)) ([846f0c1](https://github.com/first-fluke/oh-my-agent/commit/846f0c1347d7879b429c47450d85652a248513c3))

## [3.8.2](https://github.com/first-fluke/oh-my-agent/compare/web-v3.8.1...web-v3.8.2) (2026-06-04)


### Documentation

* document oma skills eval and eval fixture convention ([7633ee9](https://github.com/first-fluke/oh-my-agent/commit/7633ee90a1b1c2d5682936fc47b075e019df2030))

## [3.8.1](https://github.com/first-fluke/oh-my-agent/compare/web-v3.8.0...web-v3.8.1) (2026-06-04)


### Documentation

* document Swift native iOS support across en and i18n ([fc0cbb0](https://github.com/first-fluke/oh-my-agent/commit/fc0cbb01d6ed2b2f59a2ef4329069c79b3e047d1))

## [3.8.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.7.1...web-v3.8.0) (2026-06-01)


### Features

* **web:** add copy markdown plugin to docs site ([4f26f22](https://github.com/first-fluke/oh-my-agent/commit/4f26f2230a5de85139ea197eb444ee25d1a9ed86))

## [3.7.1](https://github.com/first-fluke/oh-my-agent/compare/web-v3.7.0...web-v3.7.1) (2026-05-30)


### Documentation

* **i18n:** refine korean docs for natural phrasing ([fc4112f](https://github.com/first-fluke/oh-my-agent/commit/fc4112f0c06b3fea801ce0e613ce0bcc542d56d3))

## [3.7.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.6.0...web-v3.7.0) (2026-05-27)


### Features

* add first-class Grok support ([cb57928](https://github.com/first-fluke/oh-my-agent/commit/cb5792813c34c799455fa37bb0e97088cd8ee889))

## [3.6.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.5.6...web-v3.6.0) (2026-05-25)


### Features

* **recap:** add antigravity parser and extract shared parser utils ([d314a20](https://github.com/first-fluke/oh-my-agent/commit/d314a20dc0d5e5145649c78dd12413865965e690))

## [3.5.6](https://github.com/first-fluke/oh-my-agent/compare/web-v3.5.5...web-v3.5.6) (2026-05-25)


### Documentation

* humanize tone across all locales ([3a3acd0](https://github.com/first-fluke/oh-my-agent/commit/3a3acd0505ab9c3340543de9b8821009ef8eb20d))

## [3.5.5](https://github.com/first-fluke/oh-my-agent/compare/web-v3.5.4...web-v3.5.5) (2026-05-24)


### Documentation

* global-install + oma-config-semantics guides with 10-locale i18n ([b618fc5](https://github.com/first-fluke/oh-my-agent/commit/b618fc52a9d467699f9a7cf052343e4c9a804eb0))

## [3.5.4](https://github.com/first-fluke/oh-my-agent/compare/web-v3.5.3...web-v3.5.4) (2026-05-22)


### Documentation

* remove deprecated gemini from vendor and preset listings ([71915ff](https://github.com/first-fluke/oh-my-agent/commit/71915ff65a064730a7cdc753625f6c028ed662e6))

## [3.5.3](https://github.com/first-fluke/oh-my-agent/compare/web-v3.5.2...web-v3.5.3) (2026-05-20)


### Documentation

* sync quick start + installation docs for serena bootstrap ([80be2a2](https://github.com/first-fluke/oh-my-agent/commit/80be2a2e7228bfb9008c5237091f88d6c91065b4))

## [3.5.2](https://github.com/first-fluke/oh-my-agent/compare/web-v3.5.1...web-v3.5.2) (2026-05-20)


### Documentation

* document antigravity (agy) CLI as first-class vendor ([0703e91](https://github.com/first-fluke/oh-my-agent/commit/0703e91988ee008c6c79a54ff67d35b70d956b40))
* **i18n:** sync antigravity (agy) CLI to 11 locales ([f15ee2d](https://github.com/first-fluke/oh-my-agent/commit/f15ee2d2dfb6b0ec98f741577d573fef60e9b18c))

## [3.5.1](https://github.com/first-fluke/oh-my-agent/compare/web-v3.5.0...web-v3.5.1) (2026-05-19)


### Bug Fixes

* **i18n:** use 'AI 네이티브 개발' in Korean docs ([dcf2ca6](https://github.com/first-fluke/oh-my-agent/commit/dcf2ca6ea5e1dc7c3661b7fa0d812655b43d9480))
* **repo:** force LF line endings to unblock Windows CI lint ([78e83a4](https://github.com/first-fluke/oh-my-agent/commit/78e83a48d6c267a94cec0c673713ceb9ea33f173))

## [3.5.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.4.1...web-v3.5.0) (2026-05-19)


### Features

* **cli:** align Cursor Agent auth, models, and dispatch ([bb37391](https://github.com/first-fluke/oh-my-agent/commit/bb3739150f8ed1d9f9d42e65090d04a56220a45c))

## [3.4.1](https://github.com/first-fluke/oh-my-agent/compare/web-v3.4.0...web-v3.4.1) (2026-05-17)


### Documentation

* update preset name references to new vendor scheme ([2f49afb](https://github.com/first-fluke/oh-my-agent/commit/2f49afbab98e733fccef180cd43e1b25d46c4487))

## [3.4.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.3.0...web-v3.4.0) (2026-05-17)


### Features

* **serena:** migrate to uv tool install with per-vendor MCP contexts ([d79e51d](https://github.com/first-fluke/oh-my-agent/commit/d79e51dbd44362f18bd7e2978a163e026cfa94b6))


### Bug Fixes

* **web:** satisfy PWA install criteria with maskable icons and screenshots ([b154cde](https://github.com/first-fluke/oh-my-agent/commit/b154cdea0a115fea9792f3d7e2bf1b129f6bb52e))

## [3.3.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.2.0...web-v3.3.0) (2026-05-17)


### Features

* **web:** enable PWA via @docusaurus/plugin-pwa ([da1362e](https://github.com/first-fluke/oh-my-agent/commit/da1362e39423de6998ec85272c5975fcea859762))


### Refactoring

* **web:** drop "make engineer great again" motto from landing ([c4d39d5](https://github.com/first-fluke/oh-my-agent/commit/c4d39d57fbd25de713a2663539183bcb7f0b1b4d))

## [3.2.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.1.3...web-v3.2.0) (2026-05-17)


### Features

* **web:** replace favicons and icons with oma mascot ([b65d220](https://github.com/first-fluke/oh-my-agent/commit/b65d220c64be5c5658ac0e6ea6998fbd394dc58b))

## [3.1.3](https://github.com/first-fluke/oh-my-agent/compare/web-v3.1.2...web-v3.1.3) (2026-05-17)


### Documentation

* **i18n:** translate Why oh-my-agent to 11 locales ([eef50e2](https://github.com/first-fluke/oh-my-agent/commit/eef50e2ca17fff461aca8537ef6b5311f3eac804))
* **web:** add Why oh-my-agent positioning page ([d29f9dd](https://github.com/first-fluke/oh-my-agent/commit/d29f9ddfc38120e98dd86cae9b45772d51234120))
* **web:** document oma vault, --isolation=worktree, and stats cost telemetry ([8f63c07](https://github.com/first-fluke/oh-my-agent/commit/8f63c077d5e8a694a11ae3a9bf9729c3937251c9))

## [3.1.2](https://github.com/first-fluke/oh-my-agent/compare/web-v3.1.1...web-v3.1.2) (2026-05-16)


### Performance

* **web:** enable Docusaurus Faster (Rspack/SWC) and drop webpack override ([139378f](https://github.com/first-fluke/oh-my-agent/commit/139378f497531c677a8e62136c445a59bb4e5881))

## [3.1.1](https://github.com/first-fluke/oh-my-agent/compare/web-v3.1.0...web-v3.1.1) (2026-05-15)


### Documentation

* **oma-pm:** unify plan secondary output to result-pm.md ([f797932](https://github.com/first-fluke/oh-my-agent/commit/f797932fcb9ff85bccbd5dfef0489310b1a2fe27))

## [3.1.0](https://github.com/first-fluke/oh-my-agent/compare/web-v3.0.6...web-v3.1.0) (2026-05-12)


### Features

* add telemetry opt-in to oma-config for all vendors ([22265cd](https://github.com/first-fluke/oh-my-agent/commit/22265cd913310693418cfb1d04cdeaf04f00ecd5))

## [3.0.6](https://github.com/first-fluke/oh-my-agent/compare/web-v3.0.5...web-v3.0.6) (2026-05-11)


### Documentation

* **benchmarks:** sync oma score to 80.6 across all locales ([fd66b76](https://github.com/first-fluke/oh-my-agent/commit/fd66b76b9408df36aebd15898bbdcc644f5f60a1))

## [3.0.5](https://github.com/first-fluke/oh-my-agent/compare/web-v3.0.4...web-v3.0.5) (2026-05-11)


### Documentation

* **workflows:** document /deepsec across all locales ([41a68df](https://github.com/first-fluke/oh-my-agent/commit/41a68dff35ace3cd6143d6727e507de7498e022f))

## [3.0.4](https://github.com/first-fluke/oh-my-agent/compare/web-v3.0.3...web-v3.0.4) (2026-05-09)


### Documentation

* list cursor-only preset across guides and i18n locales ([afe62b4](https://github.com/first-fluke/oh-my-agent/commit/afe62b481a2b75f0bfe2e4a14aaa6660ab1dbedc))
* **web:** add benchmarks page with 11 locale translations ([ce62a09](https://github.com/first-fluke/oh-my-agent/commit/ce62a09efd7ca3e1e64ddab05f74180b4a8378ff))

## [3.0.3](https://github.com/first-fluke/oh-my-agent/compare/web-v3.0.2...web-v3.0.3) (2026-05-09)


### Documentation

* **i18n:** restructure em-dashes in CJK locales (ko/ja/zh) ([8d426d5](https://github.com/first-fluke/oh-my-agent/commit/8d426d5c3e2f968a97e3034a2f75aa73da29aaa5))
* **i18n:** translate per-agent-models.md into 11 locales ([d8331b5](https://github.com/first-fluke/oh-my-agent/commit/d8331b5e307e9358fd1adb54c73e7db9cc363ff7))
* **image-generation:** add 'Use as a Skill' section in 12 languages ([cfbc97f](https://github.com/first-fluke/oh-my-agent/commit/cfbc97f0caa5edc1b20f4b52910d89cb71adfa24))

## [3.0.2](https://github.com/first-fluke/oh-my-agent/compare/web-v3.0.1...web-v3.0.2) (2026-05-09)


### Documentation

* **i18n:** catch up 11 locales with current English source ([9b52e69](https://github.com/first-fluke/oh-my-agent/commit/9b52e694a0c6395d7200d58c78d17bf595c6197a))

## [3.0.1](https://github.com/first-fluke/oh-my-agent/compare/web-v3.0.0...web-v3.0.1) (2026-05-09)


### Documentation

* **i18n:** sync 11 locales with auto-detection updates ([e08b953](https://github.com/first-fluke/oh-my-agent/commit/e08b95316bd8250a350288d860b0156e06d389a2))
* **workflows:** document patterns field and language convention ([977457f](https://github.com/first-fluke/oh-my-agent/commit/977457f1da99c3e2b5ec5012b9593266435e82b6))

## [3.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v2.1.1...web-v3.0.0) (2026-05-09)


### ⚠ BREAKING CHANGES

* **cli:** remove oma export command

### Refactoring

* **cli:** remove oma export command ([f2cb7a7](https://github.com/first-fluke/oh-my-agent/commit/f2cb7a75d8b06009743b0422685a1e57de8c3b05))

## [2.1.1](https://github.com/first-fluke/oh-my-agent/compare/web-v2.1.0...web-v2.1.1) (2026-05-08)


### Documentation

* **web:** correct project-structure for Docusaurus and workspace commands ([4823a3b](https://github.com/first-fluke/oh-my-agent/commit/4823a3b6a02278cd240e736b7a0a179edd1440f2))

## [2.1.0](https://github.com/first-fluke/oh-my-agent/compare/web-v2.0.2...web-v2.1.0) (2026-05-04)


### Features

* **models:** upgrade default models to gpt-5.5 and qwen3.6-plus ([bbcd072](https://github.com/first-fluke/oh-my-agent/commit/bbcd07273fd817083d8d86a7021b5efd7ef9c34f))

## [2.0.2](https://github.com/first-fluke/oh-my-agent/compare/web-v2.0.1...web-v2.0.2) (2026-04-30)


### Refactoring

* **workflows:** merge /exec-plan into /plan with structured docs/plans/ layout ([e634da3](https://github.com/first-fluke/oh-my-agent/commit/e634da3b8d55bd7d5f4815b2a4742f9d8561f929))

## [2.0.1](https://github.com/first-fluke/oh-my-agent/compare/web-v2.0.0...web-v2.0.1) (2026-04-25)


### Documentation

* **web:** add oma-image generation guide in 12 languages ([e8d51c0](https://github.com/first-fluke/oh-my-agent/commit/e8d51c0420422bc573a2ea1d6d89f6982c524387))

## [2.0.0](https://github.com/first-fluke/oh-my-agent/compare/web-v1.2.1...web-v2.0.0) (2026-04-25)


### ⚠ BREAKING CHANGES

* **config:** agent_cli_mapping removed, replaced by model_preset + agents in .agents/oma-config.yaml. .agents/config/defaults.yaml and .agents/config/models.yaml no longer exist (built-in presets ship in the CLI package; user models inline in oma-config.yaml). The --update-defaults flag is removed. Migration 008 auto-converts legacy projects on oma install / oma update.

### Features

* **config:** consolidate to model_preset single-file config ([294b8df](https://github.com/first-fluke/oh-my-agent/commit/294b8df23b1dc3b9407f64041d0d421aa1caec5a))

## [1.2.1](https://github.com/first-fluke/oh-my-agent/compare/web-v1.2.0...web-v1.2.1) (2026-04-24)


### Bug Fixes

* **image:** distribute auto-forward reference mandate in skill bundle ([d2e5ff9](https://github.com/first-fluke/oh-my-agent/commit/d2e5ff9fefcd045c9bc34e497932151e02688ccf))
* **image:** distribute auto-forward reference mandate in skill bundle ([b9b7287](https://github.com/first-fluke/oh-my-agent/commit/b9b72874a9bedb0bfeed7c73e67c4d4df14557e9))

## [1.2.0](https://github.com/first-fluke/oh-my-agent/compare/web-v1.1.3...web-v1.2.0) (2026-04-24)


### Features

* **image:** add --reference flag with sanitized unique filenames ([0f0031b](https://github.com/first-fluke/oh-my-agent/commit/0f0031b4ed69e4fce9e972895f2b9359f5a7d4e6))


### Documentation

* **image:** document -r/--reference flag in web CLI reference ([d3c1878](https://github.com/first-fluke/oh-my-agent/commit/d3c1878cc7bbd5d33ae4893952b2a47c9276f56a))
* sync README and web docs with current CLI surface ([34c9f52](https://github.com/first-fluke/oh-my-agent/commit/34c9f521de0ba96770434456d0c332993aebcaa8))

## [1.1.3](https://github.com/first-fluke/oh-my-agent/compare/web-v1.1.2...web-v1.1.3) (2026-04-24)


### Bug Fixes

* **typecheck,biome:** resolve pre-existing errors ([9948947](https://github.com/first-fluke/oh-my-agent/commit/99489478debdc274decf04102fddea0b5ee0d24e))

## [1.1.2](https://github.com/first-fluke/oh-my-agent/compare/web-v1.1.1...web-v1.1.2) (2026-04-24)


### Documentation

* **per-agent-models:** fix installer claim and doctor sample output ([c92a1f4](https://github.com/first-fluke/oh-my-agent/commit/c92a1f43946fc82179ab54f5f3c55330121d4cfc))
* **per-agent-models:** sync EN source + 11 locales to oma-config.yaml ([6adada3](https://github.com/first-fluke/oh-my-agent/commit/6adada36f5eec1c6c55cad885c6feb7c16831fb5))
* **per-agent-models:** sync EN source + 11 locales to oma-config.yaml ([680968f](https://github.com/first-fluke/oh-my-agent/commit/680968f01fa0ce240d0eef533c2ac0f7aeff63de))

## [1.1.1](https://github.com/first-fluke/oh-my-agent/compare/web-v1.1.0...web-v1.1.1) (2026-04-24)


### Bug Fixes

* address code review on PR [#270](https://github.com/first-fluke/oh-my-agent/issues/270) ([a9d22d5](https://github.com/first-fluke/oh-my-agent/commit/a9d22d5d265027ddc5c879f4cd823bee7c1a130a))
* **io:** honor oma-config.yaml for per-agent dispatch and quota cap ([bbe96b3](https://github.com/first-fluke/oh-my-agent/commit/bbe96b3dd5afdcc16f6f69055874aa54f97afd98))
* **io:** honor oma-config.yaml in resolveAgentPlan and loadQuotaCap ([15ea4d9](https://github.com/first-fluke/oh-my-agent/commit/15ea4d9305f8b6c7b386c291d17ab6fa327326c4))


### Documentation

* drop RARDO codename, fix slug bugs, consolidate oma-config.yaml references ([ef6630e](https://github.com/first-fluke/oh-my-agent/commit/ef6630ef13f4ce470e3db41cd6f0085ab881f02e))

## [1.1.0](https://github.com/first-fluke/oh-my-agent/compare/web-v1.0.1...web-v1.1.0) (2026-04-23)


### Features

* **install:** version-gated defaults.yaml upgrades ([94299e6](https://github.com/first-fluke/oh-my-agent/commit/94299e62055d61aff33fda4e5a8e0de8883af4bf))
* P0 — Registry + Config + Dispatch + Doctor ([4f89b8a](https://github.com/first-fluke/oh-my-agent/commit/4f89b8a90b8a338f6972e8c3416f0a6820498e19))


### Documentation

* **web:** add per-agent models guide across 12 locales ([aae25bd](https://github.com/first-fluke/oh-my-agent/commit/aae25bdfb579e8a0438fee0f7a6a2329cf1e25cb))

## [1.0.1](https://github.com/first-fluke/oh-my-agent/compare/web-v1.0.0...web-v1.0.1) (2026-04-21)


### Documentation

* reflect oma-observability + 5 missing agents and fix counts ([67e9da0](https://github.com/first-fluke/oh-my-agent/commit/67e9da03000a84636872a88c5315e33361941442))
