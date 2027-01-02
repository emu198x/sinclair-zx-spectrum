# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.54.6](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-128k-class-v0.54.5...emu198x-common-sinclair-zx-spectrum-128k-class-v0.54.6) - 2027-01-02

### Added

- *(common-sinclair-zx-spectrum-128k-class)* let a host take a ULAplus out

## [0.54.5](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-128k-class-v0.54.4...emu198x-common-sinclair-zx-spectrum-128k-class-v0.54.5) - 2027-01-02

### Added

- *(common-sinclair-zx-spectrum-128k-class)* plug a ZX Printer into the 128K and +2

## [0.54.4](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-128k-class-v0.54.3...emu198x-common-sinclair-zx-spectrum-128k-class-v0.54.4) - 2027-01-02

### Added

- *(128k-class)* fit a ULAplus to the 128K and +2

## [0.54.3](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-128k-class-v0.54.2...emu198x-common-sinclair-zx-spectrum-128k-class-v0.54.3) - 2026-12-31

### Added

- *(runtime)* play Interface 2 ROM cartridges

## [0.54.2](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-128k-class-v0.54.1...emu198x-common-sinclair-zx-spectrum-128k-class-v0.54.2) - 2026-12-30

### Performance

- run the ZX Spectrum family with a third of the processor time

## [0.54.1](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-128k-class-v0.54.0...emu198x-common-sinclair-zx-spectrum-128k-class-v0.54.1) - 2026-12-29

### Performance

- draw the Spectrum's picture in runs, not dot by dot

## [0.54.0](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-128k-class-v0.53.9...emu198x-common-sinclair-zx-spectrum-128k-class-v0.54.0) - 2026-12-25

### Added

- *(spectrum)* [**breaking**] save each Microdrive's own fields

## [0.53.9](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-128k-class-v0.53.8...emu198x-common-sinclair-zx-spectrum-128k-class-v0.53.9) - 2026-12-24

### Added

- offer the packages under MIT or Apache-2.0

## [0.53.8](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-128k-class-v0.53.7...emu198x-common-sinclair-zx-spectrum-128k-class-v0.53.8) - 2026-12-24

### Fixed

- *(spectrum)* move every model to the rewritten video and sound chips

## [0.53.7](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-128k-class-v0.53.6...emu198x-common-sinclair-zx-spectrum-128k-class-v0.53.7) - 2026-12-24

### Fixed

- *(spectrum)* let a Multiface 3 button press wait for all-RAM mode to end

## [0.53.6](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-128k-class-v0.53.5...emu198x-common-sinclair-zx-spectrum-128k-class-v0.53.6) - 2026-12-24

### Fixed

- *(spectrum)* use the current ULA and Z80 in every model

## [0.53.5](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-128k-class-v0.53.4...emu198x-common-sinclair-zx-spectrum-128k-class-v0.53.5) - 2026-12-22

### Added

- read paging state and RAM banks on the 128K machines

## [0.53.4](https://github.com/emu198x/sinclair-zx-spectrum/compare/emu198x-common-sinclair-zx-spectrum-128k-class-v0.53.3...emu198x-common-sinclair-zx-spectrum-128k-class-v0.53.4) - 2026-12-12

### Dependencies

- updated the following local packages: emu198x-common-sinclair-zx-spectrum

### Changed

- First release under the `emu198x-common-sinclair-zx-spectrum-128k-class` name. Until now the crate was
  `common-sinclair-zx-spectrum-128k-class`, versioned with the Emu198x suite and unpublished.

### Fixed

- snow, through the Sinclair 7K010E ULA 0.3: a snowed fetch keeps its column and takes the refresh's row, and only the fetch pair a refresh lands on is hit
- derive tape, recorder, AY and audio cadence from the 128K divide-by-five timebase

## [0.2.0](https://github.com/emu198x/emu198x/releases/tag/common-sinclair-zx-spectrum-128k-class-v0.2.0) - 2026-06-04

### Other

- *(release)* independent per-machine versioning, baseline 0.2.0
- cargo fmt + clippy clean across the workspace
- watch_ay_* — AY register-write tracer
- port_read / port_write — direct bus-level Z80 I/O
- full-trace memory_read / poke / watch_memory tools
- cargo fmt --all across the workspace
- Open Emu198x for public release
- 7 new io_read / io_write / reset / audio tests
- Boot invariants: 4 new 128K-family waypoints (Seam 5 expansion)
- Kempston joystick input routing (Seam 2)
- AY R14 / R15: model the Sinclair 128K port-A pull (0xBF)
- Mix AY chip output into the 128K-family speaker
- +3 disk Loader now runs end-to-end (architecturally)
- Reattach Spectrum ULA timing config on snapshot restore
- Prepare Spectrum runtime for native-menu Phase 2 machine swap
- Fix new clippy lints introduced by Rust 1.95.0
- Apply cargo fmt updates from Rust toolchain 1.95.0
- Lift Kempston joystick to a Peripheral, migrate all hosting machines
- Complete Spectrum SOLID variant coverage via class layer crates
