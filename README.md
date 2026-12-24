# sinclair-zx-spectrum

The Sinclair ZX Spectrum family: shared Spectrum wiring and the 48K, 128K and Amstrad classes, every Sinclair and Amstrad board from the Issue 1 to the +3, the Pentagon, Scorpion and Timex clones, and the headless runtime.

## Start with a green border

Use the Issue 3 board to run a 48K Spectrum headlessly from your own Rust
program. In a new Cargo binary, add this dependency:

```toml
[dependencies]
emu198x-machine-sinclair-zx-spectrum-issue3 = "=0.53.3"
```

Replace `src/main.rs` with:

```rust
use emu198x_machine_sinclair_zx_spectrum_issue3::SpectrumIssue3With48k;

fn main() {
    let mut rom = [0; 16 * 1024];
    // LD A,4; OUT ($FE),A; JR back to the JR.
    rom[..6].copy_from_slice(&[0x3e, 4, 0xd3, 0xfe, 0x18, 0xfe]);
    let mut spectrum = SpectrumIssue3With48k::with_board_rom(rom);
    spectrum.run_frame();
    assert_eq!(spectrum.border_color(), 4);
    println!("Green border: {}", spectrum.border_color());
}
```

`cargo run` prints `Green border: 4`. This example supplies its own ROM bytes;
it doesn't need Sinclair firmware or an Emu198x installation. The Z80 writes
colour 4 (green) to port `$FE`, then loops in place. For model selection and
media handling instead of a single board, start with the
[Spectrum runtime](crates/emu198x-runtime-sinclair-zx-spectrum).

The runtime recognises the ROMs in MAME's `spectrum`, `spec128`, `specpls2`,
`specpl2a`, `specpls3`, `pentagon`, `scorpio`, `tc2048` and `ts2068` sets by
checksum, so it finds them in the ROM directory as zips or loose files under any
name. The Pentagon's optional TR-DOS ROM is still found by name only.

## Crates

| Crate | Registry |
|---|---|
| [`emu198x-common-sinclair-zx-spectrum`](crates/emu198x-common-sinclair-zx-spectrum) | [crates.io](https://crates.io/crates/emu198x-common-sinclair-zx-spectrum) |
| [`emu198x-common-sinclair-zx-spectrum-48k-class`](crates/emu198x-common-sinclair-zx-spectrum-48k-class) | [crates.io](https://crates.io/crates/emu198x-common-sinclair-zx-spectrum-48k-class) |
| [`emu198x-common-sinclair-zx-spectrum-128k-class`](crates/emu198x-common-sinclair-zx-spectrum-128k-class) | [crates.io](https://crates.io/crates/emu198x-common-sinclair-zx-spectrum-128k-class) |
| [`emu198x-common-sinclair-zx-spectrum-amstrad-class`](crates/emu198x-common-sinclair-zx-spectrum-amstrad-class) | [crates.io](https://crates.io/crates/emu198x-common-sinclair-zx-spectrum-amstrad-class) |
| [`emu198x-common-timex-2068`](crates/emu198x-common-timex-2068) | [crates.io](https://crates.io/crates/emu198x-common-timex-2068) |
| [`emu198x-machine-sinclair-zx-spectrum-issue1`](crates/emu198x-machine-sinclair-zx-spectrum-issue1) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx-spectrum-issue1) |
| [`emu198x-machine-sinclair-zx-spectrum-issue2`](crates/emu198x-machine-sinclair-zx-spectrum-issue2) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx-spectrum-issue2) |
| [`emu198x-machine-sinclair-zx-spectrum-issue3`](crates/emu198x-machine-sinclair-zx-spectrum-issue3) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx-spectrum-issue3) |
| [`emu198x-machine-sinclair-zx-spectrum-issue3b`](crates/emu198x-machine-sinclair-zx-spectrum-issue3b) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx-spectrum-issue3b) |
| [`emu198x-machine-sinclair-zx-spectrum-issue4a`](crates/emu198x-machine-sinclair-zx-spectrum-issue4a) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx-spectrum-issue4a) |
| [`emu198x-machine-sinclair-zx-spectrum-issue4b`](crates/emu198x-machine-sinclair-zx-spectrum-issue4b) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx-spectrum-issue4b) |
| [`emu198x-machine-sinclair-zx-spectrum-issue5-6c001e6`](crates/emu198x-machine-sinclair-zx-spectrum-issue5-6c001e6) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx-spectrum-issue5-6c001e6) |
| [`emu198x-machine-sinclair-zx-spectrum-issue5-6c001e7`](crates/emu198x-machine-sinclair-zx-spectrum-issue5-6c001e7) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx-spectrum-issue5-6c001e7) |
| [`emu198x-machine-sinclair-zx-spectrum-issue6a`](crates/emu198x-machine-sinclair-zx-spectrum-issue6a) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx-spectrum-issue6a) |
| [`emu198x-machine-sinclair-zx-spectrum-128k`](crates/emu198x-machine-sinclair-zx-spectrum-128k) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx-spectrum-128k) |
| [`emu198x-machine-sinclair-zx-spectrum-plus2`](crates/emu198x-machine-sinclair-zx-spectrum-plus2) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx-spectrum-plus2) |
| [`emu198x-machine-sinclair-zx-spectrum-plus2a`](crates/emu198x-machine-sinclair-zx-spectrum-plus2a) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx-spectrum-plus2a) |
| [`emu198x-machine-sinclair-zx-spectrum-plus2b`](crates/emu198x-machine-sinclair-zx-spectrum-plus2b) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx-spectrum-plus2b) |
| [`emu198x-machine-sinclair-zx-spectrum-plus3`](crates/emu198x-machine-sinclair-zx-spectrum-plus3) | [crates.io](https://crates.io/crates/emu198x-machine-sinclair-zx-spectrum-plus3) |
| [`emu198x-machine-pentagon-128`](crates/emu198x-machine-pentagon-128) | [crates.io](https://crates.io/crates/emu198x-machine-pentagon-128) |
| [`emu198x-machine-scorpion-zs256`](crates/emu198x-machine-scorpion-zs256) | [crates.io](https://crates.io/crates/emu198x-machine-scorpion-zs256) |
| [`emu198x-machine-timex-tc2048`](crates/emu198x-machine-timex-tc2048) | [crates.io](https://crates.io/crates/emu198x-machine-timex-tc2048) |
| [`emu198x-machine-timex-tc2068`](crates/emu198x-machine-timex-tc2068) | [crates.io](https://crates.io/crates/emu198x-machine-timex-tc2068) |
| [`emu198x-machine-timex-ts2068`](crates/emu198x-machine-timex-ts2068) | [crates.io](https://crates.io/crates/emu198x-machine-timex-ts2068) |
| [`emu198x-runtime-sinclair-zx-spectrum`](crates/emu198x-runtime-sinclair-zx-spectrum) | [crates.io](https://crates.io/crates/emu198x-runtime-sinclair-zx-spectrum) |

Part of [Emu198x](https://github.com/emu198x/emu198x), a family of
cycle-accurate retro-computing emulators. Used by the Emu198x Spectrum binary, the Spectrum browser player, the catalogue and the browser fleet.

Each crate is versioned on its own and bumps only when it changes. Releases go
through release-plz: merging its release pull request tags the crate and
publishes it.

Licensed under MIT or Apache-2.0, whichever you prefer. The repository's
`docs/provenance.md` says how we checked the code.
