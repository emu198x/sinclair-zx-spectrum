//! When each ULA raises and drops /INT, to the master tick, and that a machine
//! runs the same however it is stepped.
//!
//! The positions are regression pins: they record where our machines put the
//! interrupt now. The 48K's 32 T-states are Chris Smith's (*The ZX Spectrum
//! ULA*, p. 226). We have no hardware document for the other widths. The timing
//! surveys and the tape tests compare the result with real machines.
//!
//! What an instruction costs, and when an interrupt is taken, is in each
//! machine crate's `hardware_timing` test.
//!
//! A T-state is four master ticks on the 48K and five on the 128K and +2A.

use emu198x_common_sinclair_zx_spectrum::ula::Ula;
use emu198x_machine_sinclair_zx_spectrum_128k::Spectrum128K;
use emu198x_machine_sinclair_zx_spectrum_issue3::SpectrumIssue3With48k;
use emu198x_machine_sinclair_zx_spectrum_plus2a::SpectrumPlus2A;

/// Every change of /INT in a frame, as `(master tick, active)`.
macro_rules! edges {
    ($machine:expr, $ula:expr, $ticks:expr) => {{
        let mut machine = $machine;
        let mut edges = Vec::new();
        let mut previous = false;
        for tick in 0..$ticks {
            machine.advance_halfcycles(1);
            let active = $ula(&machine);
            if active != previous {
                edges.push((tick, active));
            }
            previous = active;
        }
        edges
    }};
}

#[test]
fn the_48k_holds_int_for_32_tstates() {
    let edges = edges!(
        SpectrumIssue3With48k::new(),
        |m: &SpectrumIssue3With48k| m.ula().interrupt_active(),
        69_888 * 4
    );
    assert_eq!(edges, [(55_552 * 4 + 2, true), (55_584 * 4 + 2, false)]);
}

#[test]
fn the_128k_holds_int_for_36_tstates() {
    let edges = edges!(
        Spectrum128K::new(),
        |m: &Spectrum128K| m.ula.interrupt_active(),
        70_908 * 5
    );
    assert_eq!(edges, [(56_546 * 5 + 2, true), (56_582 * 5 + 2, false)]);
}

#[test]
fn the_plus2a_holds_int_for_32_tstates() {
    let edges = edges!(
        SpectrumPlus2A::new(),
        |m: &SpectrumPlus2A| m.ula.interrupt_active(),
        70_908 * 5
    );
    assert_eq!(edges, [(56_544 * 5, true), (56_576 * 5, false)]);
}

/// Blank RAM and ROM read as `NOP`, so the CPU crosses contended memory, the
/// display and the interrupt.
#[test]
fn stepping_one_tick_at_a_time_matches_one_long_advance() {
    macro_rules! check {
        ($make:expr, $frame:expr) => {{
            let (mut bulk, mut stepped) = ($make, $make);
            let ticks = $frame + 3;
            bulk.advance_halfcycles(ticks);
            for _ in 0..ticks {
                stepped.advance_halfcycles(1);
            }
            assert_eq!(
                serde_json::to_value(&bulk).expect("bulk state"),
                serde_json::to_value(&stepped).expect("stepped state")
            );
        }};
    }
    check!(SpectrumIssue3With48k::new(), 69_888 * 4);
    check!(Spectrum128K::new(), 70_908 * 5);
    check!(SpectrumPlus2A::new(), 70_908 * 5);
}
