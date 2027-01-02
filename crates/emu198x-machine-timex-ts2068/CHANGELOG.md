# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.53.12](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-timex-ts2068-v0.53.11...emu198x-machine-timex-ts2068-v0.53.12) - 2027-01-02

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-timex-2068

## [0.53.11](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-timex-ts2068-v0.53.10...emu198x-machine-timex-ts2068-v0.53.11) - 2027-01-02

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-timex-2068

## [0.53.10](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-timex-ts2068-v0.53.9...emu198x-machine-timex-ts2068-v0.53.10) - 2026-12-31

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-timex-2068

## [0.53.9](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-timex-ts2068-v0.53.8...emu198x-machine-timex-ts2068-v0.53.9) - 2026-12-30

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-timex-2068

## [0.53.8](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-timex-ts2068-v0.53.7...emu198x-machine-timex-ts2068-v0.53.8) - 2026-12-29

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-timex-2068

## [0.53.7](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-timex-ts2068-v0.53.6...emu198x-machine-timex-ts2068-v0.53.7) - 2026-12-24

### Added

- offer the packages under MIT or Apache-2.0

## [0.53.6](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-timex-ts2068-v0.53.5...emu198x-machine-timex-ts2068-v0.53.6) - 2026-12-24

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-timex-2068

## [0.53.5](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-timex-ts2068-v0.53.4...emu198x-machine-timex-ts2068-v0.53.5) - 2026-12-24

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-timex-2068

## [0.53.4](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-timex-ts2068-v0.53.3...emu198x-machine-timex-ts2068-v0.53.4) - 2026-12-12

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-timex-2068

### Changed

- First release under the `emu198x-machine-timex-ts2068` name. Until now the crate was
  `machine-timex-ts2068`, versioned with the Emu198x suite and unpublished.

### Fixed

- Collapse held Z80 bus strobes so stateful AY writes are dispatched once per
  guest transaction.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/machine-timex-ts2068-v0.2.0) - 2026-06-04

### Added

- *(spectrum)* wire Pentagon / Scorpion / Timex variant dispatch

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- *(timex)* boot golden screenshots for TC2048 and TS2068
- *(spectrum)* boot integration tests for Scorpion / TC2048 / TS2068
- port_read / port_write — direct bus-level Z80 I/O
- Open Emu198x for public release
- Tree housekeeping: project relocation paths + Cargo.lock
- Restore CI: cargo fmt + clippy --all-targets clean across the workspace
- Prepare Spectrum runtime for native-menu Phase 2 machine swap
- Lift Kempston joystick to a Peripheral, migrate all hosting machines
- Lock Spectrum SOLID criteria; extract SNA and snapshot crates
- commit mechanical cleanup across diagnostics
- Run rustfmt across the workspace
- Consolidate Spectrum per-machine boilerplate
- Clean up Spectrum family architecture
- Wrap every Spectrum variant in a generic MachineCore runtime
- Factor SpectrumDriver trait + .z80 snapshot helpers across 7 machines
- Add Timex TC2048 + TC2068/TS2068 machines, extend runtime catalogue
