//! 48K timing on this board, against Chris Smith's *The ZX Spectrum ULA*.
//!
//! The expected times, page references and what is not covered are in the
//! shared support module.
//!
//! The Issue 1 has the dead cockroach but not the spider, so its ULA waits for
//! odd ports as well as even ones (Smith ch. 24, p. 250).

// Counting coverage makes these take many minutes, so CI runs them in a job of
// their own, in a release build.
#![cfg(not(coverage))]

#[path = "../../emu198x-common-sinclair-zx-spectrum/tests/hardware_timing_support/mod.rs"]
mod support;

use emu198x_common_sinclair_zx_spectrum::memory::MemoryBus;
use emu198x_machine_sinclair_zx_spectrum_issue1::SpectrumIssue1With48k as Machine;
use support::{CONTENDED_48K, Map, Model};

const MODEL: Model = support::model_48k("48K issue1", false);
const MAP: Map = Map::normal("48K map", 0, CONTENDED_48K);

support::rig!(
    Machine,
    |m| cpu = m.z80(),
    cpu_mut = m.z80_mut(),
    picture = m.framebuffer(),
    poke(addr, value) = m.write(addr, value),
    page(_7ffd, _1ffd) = {
        let _ = m;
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

/// The four classes of port.
#[test]
fn port_waits() {
    support::port_waits::<Machine>(
        &MODEL,
        &[(MAP, 0x00fe), (MAP, 0x00ff), (MAP, 0x40fe), (MAP, 0x40ff)],
    );
}

/// The byte an unattached port returns.
#[test]
fn floating_bus() {
    support::floating_bus::<Machine>(&MODEL, &[(MAP, 0x4000)]);
}

/// The /INT pulse and its distance from the display.
#[test]
fn interrupt_leads_display() {
    support::interrupt_leads_display::<Machine>(&MODEL);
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
