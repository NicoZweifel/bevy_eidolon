# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.6.1](https://github.com/NicoZweifel/bevy_eidolon/compare/v0.6.0...v0.6.1) - 2026-12-16

### Fixed

- harden ci, snapshots, renovate min age ([#30](https://github.com/NicoZweifel/bevy_eidolon/pull/30))

### Other

- fix ci warnings / dprint ([#32](https://github.com/NicoZweifel/bevy_eidolon/pull/32))

## [0.6.0](https://github.com/NicoZweifel/bevy_eidolon/compare/v0.5.1...v0.6.0) - 2026-12-10

### Added

- support bevy 0.20

### Fixed

- *(prepass)* add missing unclipped_depth output field

### Other

- *(ci)* adopt cargo-make, nextest, fast test profile, and split CI jobs
- Merge remote-tracking branch 'pr/20' into bevy-0.20
- Update to bevy 0.20

## [0.5.1](https://github.com/NicoZweifel/bevy_eidolon/compare/v0.5.0...v0.5.1) - 2026-12-10

### Other

- CI/release workflow
- update batch_id for `CollectOutputContext` ([#15](https://github.com/NicoZweifel/bevy_eidolon/pull/15))
- wait for pipeline readiness ([#18](https://github.com/NicoZweifel/bevy_eidolon/pull/18))
- add ExtractComponentPlugin::<CullComputeCamera> once ([#17](https://github.com/NicoZweifel/bevy_eidolon/pull/17))
