# Changelog

## [0.14.0](https://github.com/tolkee/doclick/compare/v0.13.1...v0.14.0) (2026-12-09)


### Features

* advance the Ganymède guide after the /travel shortcut ([a2d694c](https://github.com/tolkee/doclick/commit/a2d694c4646d6a8edda8135bdbcc381fce21670f))

## [0.13.1](https://github.com/tolkee/doclick/compare/v0.13.0...v0.13.1) (2026-12-09)


### Bug Fixes

* **deps:** sync Tauri npm packages with the Rust crates ([c06b260](https://github.com/tolkee/doclick/commit/c06b260990d24c10fda2582d7bcfb7436e6507eb))

## [0.13.0](https://github.com/tolkee/doclick/compare/v0.12.1...v0.13.0) (2026-12-09)


### Features

* broadcast every key while broadcast is on, gated by a settings toggle ([86b7d82](https://github.com/tolkee/doclick/commit/86b7d82d084b670f55894c168a90b3dd48535e18))
* event-driven tracking, dispatch speed presets, window organizer ([82aadb1](https://github.com/tolkee/doclick/commit/82aadb101a6cd661971ca5665fc9fbcb136f3884))
* prompt user to crown a meneur with a full-overlay CTA ([0863ac4](https://github.com/tolkee/doclick/commit/0863ac4aae6507b930ca90183c029b04f7f48478))
* stack-only organizer, two-speed dispatch, shortcut-aware key broadcast ([84a89e5](https://github.com/tolkee/doclick/commit/84a89e5cd93a4acea8d9acd1489c3b7b5175af75))


### Bug Fixes

* accept space-separated coordinates in the /travel clipboard shortcut ([40ac394](https://github.com/tolkee/doclick/commit/40ac394ee5c877f3d0254c74ec77cec01eb662d4))
* **deps:** refresh Cargo.lock to clear RUSTSEC advisories ([ff4f2f6](https://github.com/tolkee/doclick/commit/ff4f2f6999a18c740556fdc42086f7073705ef2d))
* gate first state snapshot on config load so the overlay never paints at default size ([52a99b9](https://github.com/tolkee/doclick/commit/52a99b962bc62cfc5f4b933901b7b313646f2ab8))
* never re-broadcast doclick-injected input; auto-stack on broadcast enable ([28f371d](https://github.com/tolkee/doclick/commit/28f371def2dbaab4732918273f2e728f1d53f53b))

## [0.12.1](https://github.com/tolkee/doclick/compare/v0.12.0...v0.12.1) (2026-05-14)


### Bug Fixes

* re-hydrate overlay 750ms after launch so initial state is correct ([5eb4825](https://github.com/tolkee/doclick/commit/5eb4825b47fb9d57113a3d8c96fc27ed0b509bd4))
* react to update events in the settings webview ([f341c0b](https://github.com/tolkee/doclick/commit/f341c0b2e3d839ad99a4c08ded4f19f0472305f6))

## [0.12.0](https://github.com/tolkee/doclick/compare/v0.11.0...v0.12.0) (2026-05-14)


### Features

* also close Ankama Launcher with the "tout fermer" shortcut ([6e422ba](https://github.com/tolkee/doclick/commit/6e422ba7d55f3c14e31347c58886d47a5c9fd2ac))


### Bug Fixes

* actually exit Doclick from the "tout fermer" shortcut ([5bfaf21](https://github.com/tolkee/doclick/commit/5bfaf210b368b3c7f491c1407dfe498446f24551))
* emit initial windows event so overlay populates on startup ([1390b83](https://github.com/tolkee/doclick/commit/1390b83588f9862943ef595901bcb7d849cad249))
* give overlay a Windows taskbar entry so users can restore it ([0134e8f](https://github.com/tolkee/doclick/commit/0134e8fdd6fd93479485b304ecf805be1a1d340d))
* make the whole overlay bar draggable except interactive controls ([24626cf](https://github.com/tolkee/doclick/commit/24626cfefc8c34224ba0e2fd7a1af0064c7d5a09))
* stop reverting user overlay resize when windows arrive late ([d21172c](https://github.com/tolkee/doclick/commit/d21172c4a4c6d5b9d5b7983a20dc91eccb93f9ee))

## [0.11.0](https://github.com/tolkee/doclick/compare/v0.10.0...v0.11.0) (2026-05-14)


### Features

* add "tout fermer" shortcut to close Dofus, Ganymede and Doclick ([618b714](https://github.com/tolkee/doclick/commit/618b7147ccaba6af296ad1c69d463ec0eafa047d))
* add overlay size presets (small/medium/large) ([#33](https://github.com/tolkee/doclick/issues/33)) ([439e838](https://github.com/tolkee/doclick/commit/439e83842aa73d11f252265e01edae2d3f002b75))
* persist settings window position ([48c3675](https://github.com/tolkee/doclick/commit/48c3675543b731b6c99beb53ddc1a21f9e64d250))
* split settings into a separate window ([9f3eb78](https://github.com/tolkee/doclick/commit/9f3eb788fd828f544892b4c105e74aa6ea76b929))


### Bug Fixes

* grant window capabilities to the settings window ([1e6fff5](https://github.com/tolkee/doclick/commit/1e6fff5995720ea4001128fb0de7b4ad9bbf3d26))

## [0.10.0](https://github.com/tolkee/doclick/compare/v0.9.1...v0.10.0) (2026-05-13)


### Features

* add in-app updater with check + install button ([aca7fc2](https://github.com/tolkee/doclick/commit/aca7fc23050ae2e6ac02cfd8bb06667d0e4d2fbd))
* pin updater public key ([f932544](https://github.com/tolkee/doclick/commit/f9325449d4871332ff57283e63171ea3db869477))

## [0.9.1](https://github.com/tolkee/doclick/compare/v0.9.0...v0.9.1) (2026-05-13)


### Bug Fixes

* detect Dofus windows opened before Doclick starts ([3ef0516](https://github.com/tolkee/doclick/commit/3ef05168505405955c32fc099cda5dc47fc8f69f))

## [0.9.0](https://github.com/tolkee/doclick/compare/v0.8.0...v0.9.0) (2026-05-10)


### Features

* add /travel-from-clipboard shortcut ([2f86cc1](https://github.com/tolkee/doclick/commit/2f86cc1f4ff61951f06a09281fde7e92a81ef200))
* widen shortcut gate for Ganymede, disable broadcast on /travel ([90ea4ae](https://github.com/tolkee/doclick/commit/90ea4aeeedf4c6e1d73f7908c4727279dd20b817))


### Bug Fixes

* **ci:** drop release-please draft mode ([aa9de78](https://github.com/tolkee/doclick/commit/aa9de787fd19e5a1c02245bc6c6653a870e05a76))

## [0.8.0](https://github.com/tolkee/doclick/compare/v0.7.0...v0.8.0) (2026-05-08)

_Maintenance release — production-readiness refactor ([c6910fa](https://github.com/tolkee/doclick/commit/c6910fa7da9365011fac70127c61813d9ac6fba8)), CI audit job rework ([a893a31](https://github.com/tolkee/doclick/commit/a893a31594b154af8653b0e68d5ace202c2ee809)), README/logo doc fixes. No user-facing feature or bug-fix changes._

## [0.7.0](https://github.com/tolkee/doclick/compare/v0.6.1...v0.7.0) (2026-05-08)


### Features

* detection-aware import CTAs and class subtitles ([4e06eea](https://github.com/tolkee/doclick/commit/4e06eea7fc61d61fef89ab00f8a5307466f17e7b))
* kebab menu, draggable surfaces, shared settings position ([#15](https://github.com/tolkee/doclick/issues/15)) ([51aa3f6](https://github.com/tolkee/doclick/commit/51aa3f6957ed0cd7088a8537f3dd67b74ede1d56))

## [0.6.1](https://github.com/tolkee/doclick/compare/v0.6.0...v0.6.1) (2026-05-08)


### Bug Fixes

* **ci:** use draft release + gh upload, replace tauri-action ([56acb45](https://github.com/tolkee/doclick/commit/56acb457140ff5bbacf4ed258f63d41ddf4cc0d6))

## [0.6.0](https://github.com/tolkee/doclick/compare/v0.5.0...v0.6.0) (2026-05-07)


### Features

* unify overlay and settings into a single window ([#10](https://github.com/tolkee/doclick/issues/10)) ([f71df49](https://github.com/tolkee/doclick/commit/f71df49cd59c4ea677c7fafe9b43fb839e9fc468))


### Bug Fixes

* **ci:** make tauri-action sole creator of the GitHub Release ([9653540](https://github.com/tolkee/doclick/commit/9653540203f035489ff8ea47500cf2d19c33aef0))

## [0.5.0](https://github.com/tolkee/doclick/compare/v0.4.0...v0.5.0) (2026-05-07)

_No code changes — version bump only._

## [0.4.0](https://github.com/tolkee/doclick/compare/v0.3.1...v0.4.0) (2026-05-07)

_No code changes — version bump only._

## [0.3.1](https://github.com/tolkee/doclick/compare/v0.3.0...v0.3.1) (2026-05-07)


### Bug Fixes

* grant capabilities to renamed main window ([bf670c9](https://github.com/tolkee/doclick/commit/bf670c96d091576471ec2f372c5f2b182e08dc86))
* rounded icon, branded installer, square in-app logo, no shadow ([46543b3](https://github.com/tolkee/doclick/commit/46543b3298d5b1c2d6b4bb406e08f73dec58d2b5))

## [0.3.0](https://github.com/tolkee/doclick/compare/v0.2.0...v0.3.0) (2026-05-07)


### Features

* branded app icon and Doclick product name ([9978d6e](https://github.com/tolkee/doclick/commit/9978d6e35cb998d1d4b49bb0b88f38de9d53f9a3))
* persistent main window, close to quit ([a570062](https://github.com/tolkee/doclick/commit/a57006232e1817d35028cbbb61f6b2fe05083c1e))

## [0.2.0](https://github.com/tolkee/doclick/compare/v0.1.0...v0.2.0) (2026-05-07)


### Features

* initial release of doclick ([96bf5bd](https://github.com/tolkee/doclick/commit/96bf5bda7c1ce32e9f5fcaedd32352a4501af75e))
