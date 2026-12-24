//! Gate-array timing, against runs of Patrik Rak's Timing Test on a real +2A
//! and +3.
//!
//! The expected times, sources and what is not covered are in the shared
//! support module. The sources give the total wait for an opcode fetch, not
//! where in the cycle it falls, so only totals are checked here.

// Counting coverage makes these take many minutes, so CI runs them in a job of
// their own, in a release build.
#![cfg(not(coverage))]

#[path = "../../emu198x-common-sinclair-zx-spectrum/tests/hardware_timing_support/mod.rs"]
mod support;

use emu198x_common_sinclair_zx_spectrum::memory::MemoryBus;
use emu198x_machine_sinclair_zx_spectrum_plus2a::SpectrumPlus2A as Machine;
use support::{Map, Model, contended_plus};

const MODEL: Model = support::model_gate_array("plus2a");
const MAP: Map = bank_map(0);

const fn bank_map(bank: u8) -> Map {
    const LABELS: [&str; 8] = [
        "bank 0", "bank 1", "bank 2", "bank 3", "bank 4", "bank 5", "bank 6", "bank 7",
    ];
    Map::normal(LABELS[bank as usize], bank, contended_plus(bank))
}

support::rig!(
    Machine,
    |m| cpu = &m.z80,
    cpu_mut = m.z80,
    picture = &m.framebuffer,
    poke(addr, value) = m.memory.write(addr, value),
    page(port_7ffd, port_1ffd) = {
        m.memory.write_7ffd(port_7ffd);
        m.memory.write_1ffd(port_1ffd);
    }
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

/// Memory waits in every bank of the all-RAM maps.
#[test]
fn all_ram_waits() {
    support::all_ram_waits::<Machine>(&MODEL);
}

/// Ports never wait, whatever their address.
#[test]
fn port_waits() {
    let high = bank_map(7);
    support::port_waits::<Machine>(
        &MODEL,
        &[
            (MAP, 0x00fe),
            (MAP, 0x00ff),
            (MAP, 0x40fe),
            (MAP, 0x40ff),
            (high, 0xc0fe),
            (high, 0xc0ff),
        ],
    );
}

/// An unattached port reads the same all through the frame.
#[test]
fn no_floating_bus() {
    support::no_floating_bus::<Machine>(&MODEL, MAP);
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
