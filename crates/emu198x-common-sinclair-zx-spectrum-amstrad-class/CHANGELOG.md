# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.53.15](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.14...emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.15) - 2027-01-02

### Added

- *(common-sinclair-zx-spectrum-amstrad-class)* host a ULAplus

## [0.53.14](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.13...emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.14) - 2027-01-02

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum

## [0.53.13](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.12...emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.13) - 2026-12-31

### Fixed

- *(runtime)* make every +3 disk command wait for the disk to turn

## [0.53.12](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.11...emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.12) - 2026-12-31

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum

## [0.53.11](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.10...emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.11) - 2026-12-30

### Performance

- run the ZX Spectrum family with a third of the processor time

## [0.53.10](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.9...emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.10) - 2026-12-29

### Performance

- draw the Spectrum's picture in runs, not dot by dot

## [0.53.9](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.8...emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.9) - 2026-12-24

### Added

- offer the packages under MIT or Apache-2.0

## [0.53.8](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.7...emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.8) - 2026-12-24

### Fixed

- *(spectrum)* move every model to the rewritten video and sound chips

## [0.53.7](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.6...emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.7) - 2026-12-24

### Fixed

- *(spectrum)* let a Multiface 3 button press wait for all-RAM mode to end

## [0.53.6](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.5...emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.6) - 2026-12-24

### Fixed

- *(spectrum)* use the current ULA and Z80 in every model

## [0.53.5](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.4...emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.5) - 2026-12-22

### Added

- read paging state and RAM banks on the 128K machines

## [0.53.4](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.3...emu198x-common-sinclair-zx-spectrum-amstrad-class-v0.53.4) - 2026-12-12

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum

### Changed

- First release under the `emu198x-common-sinclair-zx-spectrum-amstrad-class` name. Until now the crate was
  `common-sinclair-zx-spectrum-amstrad-class`, versioned with the Emu198x suite and unpublished.

### Fixed

- derive tape, recorder, AY, FDC and audio cadence from the Amstrad divide-by-five timebase

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/common-sinclair-zx-spectrum-amstrad-class-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- cargo fmt + clippy clean across the workspace
- watch_ay_* — AY register-write tracer
- port_read / port_write — direct bus-level Z80 I/O
- full-trace memory_read / poke / watch_memory tools
- cargo fmt --all across the workspace
- Open Emu198x for public release
- 17 new unit tests (coverage push toward SOLID 90%)
- Boot invariants: 4 new 128K-family waypoints (Seam 5 expansion)
- AY R14 / R15: model the Sinclair 128K port-A pull (0xBF)
- Mix AY chip output into the 128K-family speaker
- +3 disk Loader now runs end-to-end (architecturally)
- Reattach Spectrum ULA timing config on snapshot restore
- Prepare Spectrum runtime for native-menu Phase 2 machine swap
- Fix new clippy lints introduced by Rust 1.95.0
- Lift Kempston joystick to a Peripheral, migrate all hosting machines
- Complete Spectrum SOLID variant coverage via class layer crates
