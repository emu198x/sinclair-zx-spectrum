# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.55.6](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-sinclair-zx-spectrum-128k-v0.55.5...emu198x-machine-sinclair-zx-spectrum-128k-v0.55.6) - 2027-01-02

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-sinclair-zx-spectrum-128k-class

## [0.55.5](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-sinclair-zx-spectrum-128k-v0.55.4...emu198x-machine-sinclair-zx-spectrum-128k-v0.55.5) - 2027-01-02

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-sinclair-zx-spectrum-128k-class

## [0.55.4](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-sinclair-zx-spectrum-128k-v0.55.3...emu198x-machine-sinclair-zx-spectrum-128k-v0.55.4) - 2027-01-02

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum-128k-class

## [0.55.3](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-sinclair-zx-spectrum-128k-v0.55.2...emu198x-machine-sinclair-zx-spectrum-128k-v0.55.3) - 2026-12-31

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-sinclair-zx-spectrum-128k-class

## [0.55.2](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-sinclair-zx-spectrum-128k-v0.55.1...emu198x-machine-sinclair-zx-spectrum-128k-v0.55.2) - 2026-12-30

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-sinclair-zx-spectrum-128k-class

## [0.55.1](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-sinclair-zx-spectrum-128k-v0.55.0...emu198x-machine-sinclair-zx-spectrum-128k-v0.55.1) - 2026-12-29

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-sinclair-zx-spectrum-128k-class

## [0.55.0](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-sinclair-zx-spectrum-128k-v0.54.4...emu198x-machine-sinclair-zx-spectrum-128k-v0.55.0) - 2026-12-25

### Dependencies

- [**breaking**] updated the following local packages: emu198x-common-sinclair-zx-spectrum-128k-class

## [0.54.4](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-sinclair-zx-spectrum-128k-v0.54.3...emu198x-machine-sinclair-zx-spectrum-128k-v0.54.4) - 2026-12-24

### Added

- offer the packages under MIT or Apache-2.0

## [0.54.3](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-sinclair-zx-spectrum-128k-v0.54.2...emu198x-machine-sinclair-zx-spectrum-128k-v0.54.3) - 2026-12-24

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-sinclair-zx-spectrum-128k-class

## [0.54.2](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-sinclair-zx-spectrum-128k-v0.54.1...emu198x-machine-sinclair-zx-spectrum-128k-v0.54.2) - 2026-12-24

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum-128k-class

## [0.54.1](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-sinclair-zx-spectrum-128k-v0.54.0...emu198x-machine-sinclair-zx-spectrum-128k-v0.54.1) - 2026-12-24

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-sinclair-zx-spectrum-128k-class

## [0.54.0](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-sinclair-zx-spectrum-128k-v0.53.5...emu198x-machine-sinclair-zx-spectrum-128k-v0.54.0) - 2026-12-23

### Dependencies

- The tests use `format198x-sinclair-zx-spectrum-tap` 0.4.0. The crate itself
  has not changed.

## [0.53.5](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-sinclair-zx-spectrum-128k-v0.53.4...emu198x-machine-sinclair-zx-spectrum-128k-v0.53.5) - 2026-12-22

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum-128k-class

## [0.53.4](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-sinclair-zx-spectrum-128k-v0.53.3...emu198x-machine-sinclair-zx-spectrum-128k-v0.53.4) - 2026-12-12

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum, emu198x-common-sinclair-zx-spectrum-128k-class

### Changed

- First release under the `emu198x-machine-sinclair-zx-spectrum-128k` name. Until now the crate was
  `machine-sinclair-zx-spectrum-128k`, versioned with the Emu198x suite and unpublished.

### Fixed

- require HALT2INT128's complete source-defined `HALT: Early` classification instead of the obsolete self-golden
- make Float128K assert the first non-`0xFF` result rather than accepting a matching T-state label with an idle value
- refresh the Super HALT Invaders golden at the corrected frame cadence

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/machine-sinclair-zx-spectrum-128k-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- rustfmt the workspace clean
- *(spectrum)* lock golden screenshots for 6 ULA / contention TAPs
- *(spectrum)* wire the remaining 5 ULA / contention TAPs as smokes
- Open Emu198x for public release
- Float128K harness landed and strict-asserted (Seam 5)
- Fix new clippy lints introduced by Rust 1.95.0
- Gate Spectrum-side line coverage at 90% in CI
- Complete Spectrum SOLID variant coverage via class layer crates
- Lock Spectrum SOLID criteria; extract SNA and snapshot crates
- Paging-aware glyph reader: 4 more Spectrum banners confirmed
- Run rustfmt across the workspace
- Consolidate Spectrum per-machine boilerplate
- Clean up Spectrum family architecture
- Wrap every Spectrum variant in a generic MachineCore runtime
- Factor SpectrumDriver trait + .z80 snapshot helpers across 7 machines
- Add ZX Spectrum 128K + Sinclair 7K010E ULA + AY-3-8912
