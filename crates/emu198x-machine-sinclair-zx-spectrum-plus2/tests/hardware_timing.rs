//! 128-class timing, against Chris Smith's *The ZX Spectrum ULA* and the
//! published readings of the 128's PAL.
//!
//! The expected times, page references and what is not covered are in the
//! shared support module. Smith does not give this ULA's interrupt timing, so
//! the waits are placed against the picture and the /INT lead is not checked.

// Counting coverage makes these take many minutes, so CI runs them in a job of
// their own, in a release build.
#![cfg(not(coverage))]

#[path = "../../emu198x-common-sinclair-zx-spectrum/tests/hardware_timing_support/mod.rs"]
mod support;

use emu198x_common_sinclair_zx_spectrum::memory::MemoryBus;
use emu198x_machine_sinclair_zx_spectrum_plus2::SpectrumPlus2 as Machine;
use support::{Map, Model, contended_128k};

const MODEL: Model = support::model_128k("plus2");
const MAP: Map = bank_map(0);

const fn bank_map(bank: u8) -> Map {
    const LABELS: [&str; 8] = [
        "bank 0", "bank 1", "bank 2", "bank 3", "bank 4", "bank 5", "bank 6", "bank 7",
    ];
    Map::normal(LABELS[bank as usize], bank, contended_128k(bank))
}

support::rig!(
    Machine,
    |m| cpu = &m.z80,
    cpu_mut = m.z80,
    picture = &m.framebuffer,
    poke(addr, value) = m.memory.write(addr, value),
    page(port_7ffd, _1ffd) = m.memory.write_7ffd(port_7ffd)
);

/// The frame length.
#[test]
fn frame_length() {
    support::frame_length::<Machine>(&MODEL);
}

/// Memory waits for every instruction shape, code and data contended or not.
#[test]
fn memory_waits() {
    support::memory_waits::<Machine>(&MODEL, MAP);
}

/// Memory waits in every RAM bank at $C000.
#[test]
fn bank_waits() {
    let maps: Vec<Map> = (0..8).map(bank_map).collect();
    support::paged_memory_waits::<Machine>(&MODEL, &maps);
}

/// The clock is held before /MREQ falls, until C2 and C3 are low.
#[test]
fn clock_hold_position() {
    support::clock_hold_position::<Machine>(&MODEL, MAP);
}

/// A contended refresh address adds nothing.
#[test]
fn refresh_adds_no_wait() {
    support::refresh_adds_no_wait::<Machine>(&MODEL, MAP);
}

/// The four classes of port, and $C0xx with an even and an odd bank paged in.
#[test]
fn port_waits() {
    let (even, odd) = (bank_map(0), bank_map(1));
    support::port_waits::<Machine>(
        &MODEL,
        &[
            (even, 0x00fe),
            (even, 0x00ff),
            (even, 0x40fe),
            (even, 0x40ff),
            (even, 0xc0fe),
            (even, 0xc0ff),
            (odd, 0xc0fe),
            (odd, 0xc0ff),
        ],
    );
}

/// The byte an unattached port returns, for both screens.
#[test]
fn floating_bus() {
    let mut second = bank_map(7);
    second.ports.0 |= 0x08; // $7FFD bit 3 shows bank 7
    second.filler_ports = second.ports;
    support::floating_bus::<Machine>(&MODEL, &[(MAP, 0x4000), (second, 0xc000)]);
}

/// Repeated fetches in HALT wait like NOPs.
#[test]
fn halted_fetches_wait() {
    support::halted_fetches_wait::<Machine>(&MODEL, MAP);
}

/// When an interrupt is taken, and how long the response lasts.
#[test]
fn halt_and_interrupt() {
    support::halt_and_interrupt::<Machine>(&MODEL, MAP);
}

/// A one-T-state error does not pass.
#[test]
fn comparison_is_sensitive() {
    support::comparison_is_sensitive::<Machine>(&MODEL, MAP);
}
