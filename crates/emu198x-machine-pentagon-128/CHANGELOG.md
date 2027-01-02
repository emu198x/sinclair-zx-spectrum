# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.53.13](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-pentagon-128-v0.53.12...emu198x-machine-pentagon-128-v0.53.13) - 2027-01-02

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum

## [0.53.12](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-pentagon-128-v0.53.11...emu198x-machine-pentagon-128-v0.53.12) - 2027-01-02

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum

## [0.53.11](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-pentagon-128-v0.53.10...emu198x-machine-pentagon-128-v0.53.11) - 2026-12-31

### Added

- *(runtime)* write to Beta disks and export them as TRD

## [0.53.10](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-pentagon-128-v0.53.9...emu198x-machine-pentagon-128-v0.53.10) - 2026-12-30

### Performance

- run the ZX Spectrum family with a third of the processor time

## [0.53.9](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-pentagon-128-v0.53.8...emu198x-machine-pentagon-128-v0.53.9) - 2026-12-29

### Performance

- draw the Spectrum's picture in runs, not dot by dot

## [0.53.8](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-pentagon-128-v0.53.7...emu198x-machine-pentagon-128-v0.53.8) - 2026-12-24

### Added

- offer the packages under MIT or Apache-2.0

## [0.53.7](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-pentagon-128-v0.53.6...emu198x-machine-pentagon-128-v0.53.7) - 2026-12-24

### Fixed

- *(spectrum)* move every model to the rewritten video and sound chips

## [0.53.6](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-pentagon-128-v0.53.5...emu198x-machine-pentagon-128-v0.53.6) - 2026-12-24

### Fixed

- *(spectrum)* use the current ULA and Z80 in every model

## [0.53.5](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-pentagon-128-v0.53.4...emu198x-machine-pentagon-128-v0.53.5) - 2026-12-22

### Added

- read paging state and RAM banks on the 128K machines

### Fixed

- put long BASIC programs in the bank BASIC runs with

## [0.53.4](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-machine-pentagon-128-v0.53.3...emu198x-machine-pentagon-128-v0.53.4) - 2026-12-12

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum

### Changed

- First release under the `emu198x-machine-pentagon-128` name. Until now the crate was
  `machine-pentagon-128`, versioned with the Emu198x suite and unpublished.

### Fixed

- Collapse held Z80 bus strobes so each Beta Disk or peripheral operation is
  dispatched once per guest transaction.

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/machine-pentagon-128-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- *(spectrum)* Pentagon boot golden + Scorpion FUSE-comparison notes
- port_read / port_write — direct bus-level Z80 I/O
- Open Emu198x for public release
- Tree housekeeping: project relocation paths + Cargo.lock
- Restore CI: cargo fmt + clippy --all-targets clean across the workspace
- Prepare Spectrum runtime for native-menu Phase 2 machine swap
- Lift Kempston joystick to a Peripheral, migrate all hosting machines
- Lock Spectrum SOLID criteria; extract SNA and snapshot crates
- Paging-aware glyph reader: 4 more Spectrum banners confirmed
- Run rustfmt across the workspace
- Consolidate Spectrum per-machine boilerplate
- Clean up Spectrum family architecture
- Wrap every Spectrum variant in a generic MachineCore runtime
- Factor SpectrumDriver trait + .z80 snapshot helpers across 7 machines
- Add Pentagon 128 and Scorpion ZS-256 machines + beta-disk-interface
