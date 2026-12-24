//! Shared harness for the `hardware_timing` tests of the Spectrum machines.
//!
//! Each test runs the real machine, places a short program in its memory,
//! and times it on the CPU's own pins. The expected times are worked out here
//! from hardware sources; nothing is read from the production timing tables,
//! the ULA crates or `MemoryBus::is_contended`.
//!
//! # Sources
//!
//! - "Smith": Chris Smith, *The ZX Spectrum ULA: How to design a
//!   microcomputer* (ZX Design and Media). Page numbers are the printed ones.
//! - "Zilog": *Z80 CPU User Manual* (UM0080), the machine-cycle timing
//!   diagrams and the per-instruction M-cycle and T-state tables.
//! - "Timing Test": Patrik Rak's Timing Test v0.3 (2013), test 0, as run on a
//!   real +2A (Ricardo Martínez Cantero) and a real +3 (Guesser).
//! - "+3 manual": Amstrad, *ZX Spectrum +3* manual, on contended pages.
//! - "PAL": two readings of the 128's HAL10H8, by Velesoft and by JL (2006).
//!
//! # Counting time
//!
//! One T-state is one period of the ULA's C0, or two counts of the horizontal
//! counter (Smith ch. 18, pp. 190-191). The counter moves on falling edges and
//! CPUCLK follows C0, so a T-state's first (high) half falls on an odd count
//! and its second (low) half on the even count after it. "T-state 0" below is
//! the one whose halves are counts 1 and 2 of display line 0.
//!
//! # Not covered
//!
//! - The 16K machine: it has the same circuit but no uncontended RAM.
//! - Refresh addresses in contended RAM during the extra T-states of a long
//!   opcode fetch: Zilog does not say what the address bus holds there.
//! - Contended refresh on the +2A and +3: the hardware runs do not vary I.
//! - NMI, and an interrupt acknowledge while the display is being fetched. No
//!   stock machine can produce the second: /INT lasts 32 T-states and falls
//!   in the border (Smith ch. 21, p. 226).

// Each machine crate compiles its own copy and uses only the parts it needs.
#![allow(dead_code)]

use emu198x_common_sinclair_zx_spectrum::driver::SpectrumDriver;
use std::fmt::Write as _;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

// ---------------------------------------------------------------------------
// The machine, seen from its pins
// ---------------------------------------------------------------------------

/// The CPU pins the tests watch.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pins {
    pub addr: u16,
    pub m1: bool,
    pub mreq: bool,
    pub iorq: bool,
    pub wr: bool,
    pub irq: bool,
}

/// Registers a test program starts with. Interrupts are off unless `iff` is set.
#[derive(Clone, Copy, Debug, Default)]
pub struct Regs {
    pub pc: u16,
    pub sp: u16,
    pub af: u16,
    pub bc: u16,
    pub de: u16,
    pub hl: u16,
    pub ix: u16,
    pub i: u8,
    pub im: u8,
    pub iff: bool,
}

/// What the harness needs from a machine. Implemented by [`rig!`].
pub trait Rig: SpectrumDriver {
    fn power_on() -> Self;
    fn pins(&self) -> Pins;
    /// The next CPU edge is the first of a new instruction.
    fn at_boundary(&self) -> bool;
    fn set_regs(&mut self, regs: &Regs);
    fn accumulator(&self) -> u8;
    fn poke(&mut self, addr: u16, value: u8);
    /// Write ports $7FFD and $1FFD, where the machine has them.
    fn page(&mut self, port_7ffd: u8, port_1ffd: u8);
    fn picture(&self) -> &[u8];
}

macro_rules! rig {
    ($ty:ty, |$m:ident| cpu = $cpu:expr, cpu_mut = $cpu_mut:expr, picture = $picture:expr,
     poke($a:ident, $v:ident) = $poke:expr, page($p7:ident, $p1:ident) = $page:expr) => {
        impl $crate::support::Rig for $ty {
            fn power_on() -> Self {
                <$ty>::new()
            }
            fn pins(&self) -> $crate::support::Pins {
                let $m = self;
                let cpu = $cpu;
                $crate::support::Pins {
                    addr: cpu.addr,
                    m1: cpu.m1,
                    mreq: cpu.mreq,
                    iorq: cpu.iorq,
                    wr: cpu.wr,
                    irq: cpu.irq,
                }
            }
            fn at_boundary(&self) -> bool {
                let $m = self;
                $cpu.at_execution_boundary()
            }
            fn set_regs(&mut self, r: &$crate::support::Regs) {
                let $m = self;
                let regs = &mut $cpu_mut.regs;
                regs.pc = r.pc;
                regs.sp = r.sp;
                regs.af = r.af;
                regs.bc = r.bc;
                regs.de = r.de;
                regs.hl = r.hl;
                regs.ix = r.ix;
                regs.i = r.i;
                regs.im = r.im;
                regs.iff1 = r.iff;
                regs.iff2 = r.iff;
            }
            fn accumulator(&self) -> u8 {
                let $m = self;
                $cpu.regs.a()
            }
            fn poke(&mut self, $a: u16, $v: u8) {
                let $m = self;
                $poke;
            }
            fn page(&mut self, $p7: u8, $p1: u8) {
                let $m = self;
                $page;
            }
            fn picture(&self) -> &[u8] {
                let $m = self;
                $picture
            }
        }
    };
}
pub(crate) use rig;

/// A machine and a clock that counts CPU half T-states from power-on.
///
/// Half `2n` is the high half of the machine's T-state `n`, `2n + 1` its low
/// half. The driver steps the CPU on two of every four or five master ticks.
struct Bench<M: Rig> {
    m: M,
    /// Halves completed; also the index of the next one.
    half: u64,
    frame: u64,
}

impl<M: Rig> Bench<M> {
    fn new(model: &Model) -> Self {
        Self {
            m: M::power_on(),
            half: 0,
            frame: u64::from(model.line * model.lines),
        }
    }

    fn step(&mut self) {
        let divisor = self.m.frame_timing().cpu_divisor;
        loop {
            self.m.advance_halfcycles(1);
            let phase = self.m.hc() % divisor;
            if phase == 0 || phase == divisor / 2 {
                break;
            }
        }
        self.half += 1;
    }

    fn poke_all(&mut self, addr: u16, bytes: &[u8]) {
        for (n, &byte) in (0u16..).zip(bytes) {
            self.m.poke(addr.wrapping_add(n), byte);
        }
    }

    /// Step to an instruction boundary that is also a T-state boundary.
    fn finish_instruction(&mut self) {
        while !self.m.at_boundary() {
            self.step();
        }
        assert_eq!(
            self.half % 2,
            0,
            "an instruction ended half way through a T-state"
        );
    }

    /// The number of the T-state about to start.
    fn now(&self) -> u64 {
        assert_eq!(self.half % 2, 0, "read the clock on a T-state boundary");
        self.half / 2
    }

    /// Place instructions of 4, 5, 6 and 7 T-states at an uncontended address.
    fn place_fillers(&mut self, base: u16) {
        self.poke_all(base, &[0x00, 0x00]); // NOP: 4
        self.poke_all(base + 0x10, &[0xc0, 0x00]); // RET NZ, not taken: 5
        self.poke_all(base + 0x20, &[0x13, 0x00]); // INC DE: 6
        self.poke_all(base + 0x30, &[0x1a, 0x00]); // LD A,(DE): 7
    }

    /// Use the fillers to reach T-state `target`, 0 or at least 4 ahead.
    fn idle_until(&mut self, base: u16, target: u64) {
        while self.now() < target {
            let step = match target - self.now() {
                gap @ 5..=7 => gap as u16 - 4,
                _ => 0,
            };
            self.m.set_regs(&Regs {
                pc: base + 0x10 * step,
                sp: base + 0x80,
                af: 0x0040, // Z set, so RET NZ falls through
                de: base + 0x80,
                ..Regs::default()
            });
            self.step();
            self.finish_instruction();
        }
        assert_eq!(self.now(), target, "fillers missed their T-state");
    }
}

// ---------------------------------------------------------------------------
// The hardware model
// ---------------------------------------------------------------------------

/// How a machine makes the CPU wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waits {
    /// The Ferranti ULA and the 128's 7K010E hold CPUCLK high.
    ///
    /// `spider`: the board gates A0 with /IORQ, so the ULA sees only even
    /// ports. Without it "all I/O requests" are treated alike (Smith ch. 24,
    /// p. 250). The Issue 1 has no spider; it came with the Issue 2.
    ClockHold { spider: bool },
    /// The +2A and +3 gate array: memory cycles only, never I/O.
    GateArray,
}

/// The facts about one machine that the expected times depend on.
#[derive(Clone, Copy, Debug)]
pub struct Model {
    pub name: &'static str,
    /// T-states per line.
    pub line: u32,
    /// Lines per frame.
    pub lines: u32,
    pub waits: Waits,
}

/// 16K/48K: 448 counts a line and 312 lines (Smith ch. 11, Tables 11-1 and
/// 11-2, pp. 96-100; 69888 T-states, ch. 21, p. 225).
pub const fn model_48k(name: &'static str, spider: bool) -> Model {
    Model {
        name,
        line: 448 / 2,
        lines: 312,
        waits: Waits::ClockHold { spider },
    }
}

/// 128 and grey +2: 456 counts a line and 311 lines, still with the spider
/// (Smith ch. 24, pp. 253-254).
pub const fn model_128k(name: &'static str) -> Model {
    Model {
        name,
        line: 456 / 2,
        lines: 311,
        waits: Waits::ClockHold { spider: true },
    }
}

/// +2A, +2B and +3: the hardware runs give 70908 T-states a frame (Timing
/// Test), the same as the 128's 228 by 311.
pub const fn model_gate_array(name: &'static str) -> Model {
    Model {
        name,
        line: 228,
        lines: 311,
        waits: Waits::GateArray,
    }
}

/// Display lines, all machines (Smith ch. 11, Table 11-2, p. 100).
const DISPLAY_LINES: u32 = 192;

impl Model {
    fn frame(&self) -> u32 {
        self.line * self.lines
    }

    /// Extra T-states for an access whose T1 starts at T-state `t`.
    fn wait(&self, t: u32) -> u32 {
        let t = t % self.frame();
        match self.waits {
            Waits::ClockHold { .. } => self.clock_hold(t),
            Waits::GateArray => self.gate_array_wait(t),
        }
    }

    /// How long the ULA keeps CPUCLK high in T-state `t`.
    ///
    /// The clock would fall on the even count, but stays high while the wait
    /// signal is active: CLKWAIT = C3 + C2 (Smith ch. 18, p. 192) with Border
    /// low, which means lines 0-191 and C8 low (ch. 11, p. 100). It falls at
    /// the first even count with C2 and C3 both low.
    fn clock_hold(&self, t: u32) -> u32 {
        let waiting = |count: u32| {
            let line = count / (2 * self.line);
            let h = count % (2 * self.line);
            line < DISPLAY_LINES && h < 256 && h & 0b1100 != 0
        };
        let low_half = 2 * t + 2;
        (0..)
            .find(|n| !waiting(low_half + 2 * n))
            .expect("the wait ends")
    }

    /// The measured cost of a NOP in contended RAM, less its 4 T-states.
    ///
    /// These are the Timing Test's own rows for the first display line. The
    /// sources do not define its row labels; 14364 is 63 lines of 228, so
    /// T-state 0 here is taken as label 14364, counted from the first clock
    /// edge that sees /INT (see [`gate_array_origin`]).
    ///
    /// Two inferences go beyond the runs: each of the 192 display lines
    /// repeats the first, and a memory read or write waits like an opcode
    /// fetch, since Zilog samples /WAIT at the same point of T2 in all three.
    fn gate_array_wait(&self, t: u32) -> u32 {
        const FIRST_LINE: u32 = 14364;
        // Lead in from the end of the line before.
        let from_start = (t + 28) % self.frame();
        let line = from_start / self.line;
        if line >= DISPLAY_LINES {
            return 0;
        }
        let label = FIRST_LINE - 28 + from_start % self.line;
        let nop: [u32; 8] = match label & !7 {
            14360 => [4, 4, 5, 4, 11, 10, 9, 8],
            14368..=14480 => [7, 6, 5, 4, 11, 10, 9, 8],
            14488 => [7, 6, 5, 4, 4, 4, 4, 4],
            _ => [4; 8],
        };
        nop[(label % 8) as usize] - 4
    }

    /// The byte offset in the screen that the ULA has on the data bus when
    /// the CPU's clock falls in T-state `t`, if any.
    ///
    /// The latches open at C0 = 1, C1 = 0 (display) and C0 = 1, C1 = 1
    /// (attribute) while C3 is high and Border low (Smith ch. 14, pp. 132-133:
    /// counts 9, 11, 13 and 15 of 16), and the data lasts until /CAS is
    /// removed at the end of the count (ch. 13, p. 121). The falling edge of
    /// `t` ends an odd count, so it samples exactly those bytes. The addresses
    /// are Smith ch. 15, Figures 15-2 and 15-5 (pp. 140, 142).
    fn fetched(&self, t: u32) -> Option<u16> {
        let count = 2 * (t % self.frame()) + 1;
        let line = count / (2 * self.line);
        let h = count % (2 * self.line);
        if line >= DISPLAY_LINES || h >= 256 || h & 8 == 0 {
            return None;
        }
        // Two byte pairs are read in each 16 counts, the second with C2 high.
        // They belong to an even column and the odd one after it.
        let column = (h / 16) * 2 + (h >> 2 & 1);
        let v = line;
        let offset = if h & 2 == 0 {
            (v & 0xc0) << 5 | (v & 7) << 8 | (v & 0x38) << 2 | column
        } else {
            0x1800 | (v >> 3) << 5 | column
        };
        Some(offset as u16)
    }
}

/// Which 16K quarters of the address space hold contended RAM.
pub type Contended = [bool; 4];

/// 48K: A14 high and A15 low (Smith ch. 18, p. 197; Table 17-1, p. 180).
pub const CONTENDED_48K: Contended = [false, true, false, false];

/// 128 and +2 with `bank` at $C000. The PAL sends $C000-$FFFF to the ULA's
/// RAM when B0 is set: ULA14 = !ZA15 & ZA14 | ZA15 & ZA14 & B0. The equation
/// has no /MREQ term, so it holds for port addresses too.
pub const fn contended_128k(bank: u8) -> Contended {
    [false, true, false, bank & 1 != 0]
}

/// +2A and +3 with `bank` at $C000: pages 4 to 7 (+3 manual).
pub const fn contended_plus(bank: u8) -> Contended {
    [false, true, false, bank >= 4]
}

/// The +2A and +3's four all-RAM maps (+3 manual), pages 4 to 7 contended.
pub const ALL_RAM: [[u8; 4]; 4] = [[0, 1, 2, 3], [4, 5, 6, 7], [4, 5, 6, 3], [4, 7, 6, 3]];

/// One Z80 machine cycle, as Zilog's tables divide instructions.
#[derive(Clone, Copy, Debug)]
pub enum Cycle {
    /// Opcode fetch, 4 T-states.
    Fetch(u16),
    /// Extra T-states of a long opcode fetch. I points at uncontended memory
    /// in every program here, so the address bus cannot cause a wait.
    FetchExtra(u32),
    Read(u16),
    Write(u16),
    /// Extra T-states after a read or write, with its address still out.
    Internal(u32, u16),
    Input(u16),
    Output(u16),
}

/// What the ULA tests in one T-state.
#[derive(Clone, Copy)]
enum Check {
    /// /MREQ and /IORQ have been high since the T-state began: the address
    /// alone decides.
    Address(u16),
    /// The first T-state with /IOREQ low at the ULA: always waits.
    Port,
    /// MREQT23 or IOREQTW3 has turned checking off.
    Off,
}

/// Where a falling strobe is expected, in halves after the cycle's T-state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Strobe {
    Mreq,
    Iorq,
    Wr,
}

type Strobes = Vec<(Strobe, u64)>;

/// The T-states of a cycle on a machine that holds the clock.
///
/// Memory (Smith ch. 18, pp. 192-193, 197): /MREQ falls half way through T1
/// and MREQT23 is high for T2 and T3, so only T1 is tested. In an opcode
/// fetch the refresh /MREQ then covers T4 (ch. 17, pp. 176-177).
///
/// I/O: /IORQ falls at the start of T2 (Zilog). The address is tested in T1.
/// If the ULA sees /IOREQ it waits in T2 (dead cockroach, p. 202; Figure
/// 18-15, p. 206) and IOREQTW3 stops it in TW and T3. If it does not, neither
/// latch is set and the address is tested in every T-state.
fn clock_hold_checks(cycle: Cycle, spider: bool) -> Vec<Check> {
    use Check::{Address, Off, Port};
    match cycle {
        Cycle::Fetch(a) => vec![Address(a), Off, Off, Off],
        Cycle::FetchExtra(n) => vec![Off; n as usize],
        Cycle::Read(a) | Cycle::Write(a) => vec![Address(a), Off, Off],
        Cycle::Internal(n, a) => vec![Address(a); n as usize],
        Cycle::Input(p) | Cycle::Output(p) if p & 1 == 0 || !spider => {
            vec![Address(p), Port, Off, Off]
        }
        Cycle::Input(p) | Cycle::Output(p) => vec![Address(p); 4],
    }
}

/// The same for the gate array, which waits only on /MREQ (the variant table
/// in the timing notes: "MREQ only", no I/O contention).
fn gate_array_checks(cycle: Cycle) -> Vec<Check> {
    use Check::{Address, Off};
    match cycle {
        Cycle::Fetch(a) => vec![Address(a), Off, Off, Off],
        Cycle::Read(a) | Cycle::Write(a) => vec![Address(a), Off, Off],
        Cycle::FetchExtra(n) | Cycle::Internal(n, _) => vec![Off; n as usize],
        Cycle::Input(_) | Cycle::Output(_) => vec![Off; 4],
    }
}

/// What a run of machine cycles should look like from a given arrival.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Timing {
    /// T-states from the first T1 to the next instruction's T1.
    pub cost: u64,
    /// Falling edges of /MREQ, /IORQ and /WR, in halves after the first T1.
    /// Empty for the gate array: the sources give its totals, not where in
    /// the cycle it waits.
    pub strobes: Strobes,
    /// The last T-state, counted from the first T1: where an input latches.
    last: u64,
}

fn expected(model: &Model, contended: Contended, cycles: &[Cycle], arrival: u32) -> Timing {
    let mut elapsed = 0u32;
    let mut strobes = Vec::new();
    for &cycle in cycles {
        let checks = match model.waits {
            Waits::ClockHold { spider } => clock_hold_checks(cycle, spider),
            Waits::GateArray => gate_array_checks(cycle),
        };
        for (n, check) in checks.into_iter().enumerate() {
            let high = u64::from(2 * elapsed);
            let wait = match check {
                Check::Address(a) if contended[usize::from(a >> 14)] => {
                    model.wait(arrival + elapsed)
                }
                Check::Port => model.wait(arrival + elapsed),
                Check::Address(_) | Check::Off => 0,
            };
            elapsed += wait + 1;
            // A held T-state keeps the clock high, so its low half is last.
            let low = u64::from(2 * elapsed - 1);
            // Zilog: /MREQ falls in the middle of T1 and, for refresh, of T3;
            // /WR in the middle of T2 for memory; /IORQ and an output's /WR
            // at the start of T2.
            match (cycle, n) {
                (Cycle::Fetch(_), 0 | 2) | (Cycle::Read(_) | Cycle::Write(_), 0) => {
                    strobes.push((Strobe::Mreq, low));
                }
                (Cycle::Write(_), 1) => strobes.push((Strobe::Wr, low)),
                (Cycle::Input(_), 1) => strobes.push((Strobe::Iorq, high)),
                (Cycle::Output(_), 1) => {
                    strobes.push((Strobe::Iorq, high));
                    strobes.push((Strobe::Wr, high));
                }
                _ => {}
            }
        }
    }
    if model.waits == Waits::GateArray {
        strobes.clear();
    }
    let cost = u64::from(elapsed);
    Timing {
        cost,
        strobes,
        last: cost - 1,
    }
}

// ---------------------------------------------------------------------------
// Finding T-state 0
// ---------------------------------------------------------------------------

/// The half in which /INT falls, and how many halves it stays low.
fn interrupt_pulse<M: Rig>(model: &Model) -> (u64, u64) {
    let mut bench = Bench::<M>::new(model);
    let mut wait_for = |level: bool| {
        while bench.m.pins().irq != level {
            assert!(bench.half < 4 * bench.frame, "/INT never became {level}");
            bench.step();
        }
        bench.half - 1
    };
    let fall = wait_for(true);
    (fall, wait_for(false) - fall)
}

/// The first T-state, counted from power-on, whose opening clock edge sees
/// /INT low. The CPU samples /INT on that edge.
fn interrupt_tstate<M: Rig>(model: &Model) -> u64 {
    interrupt_pulse::<M>(model).0.div_ceil(2)
}

/// T-state 0 of a clock-holding machine, from its picture.
///
/// SLoad is high in the count with C0 = 0, C1 = 0, C2 = 1 once VidEN is up,
/// which is first count 12, and the shift register loads and shows its first
/// pixel at the next pixel clock, count 13 (Smith ch. 14, p. 134; ch. 12,
/// p. 115). Count 13 is the high half of T-state 6. The first wait is at count
/// 4 of the same line, so this fixes the waits against the picture without
/// asking the wait logic. Smith gives the interrupt-to-display distance for
/// the 48K only; `interrupt_leads_display` checks that separately.
fn picture_origin<M: Rig>(model: &Model) -> u64 {
    const OLD_INK: u8 = 4;
    const NEW_INK: u8 = 2;
    let mut bench = Bench::<M>::new(model);
    let fill = |bench: &mut Bench<M>, ink: u8| {
        for addr in 0x4000..0x5800 {
            bench.m.poke(addr, 0xff);
        }
        for addr in 0x5800..0x5b00 {
            bench.m.poke(addr, ink);
        }
    };
    fill(&mut bench, OLD_INK);
    // Stop in the bottom border, with a whole frame drawn.
    let stop = 2 * (2 * bench.frame + u64::from(200 * model.line));
    while bench.half < stop {
        bench.step();
    }
    let top_left = bench.m.picture().iter().position(|&p| p == OLD_INK);
    let top_left = top_left.expect("the picture shows the test ink");
    fill(&mut bench, NEW_INK);
    while bench.m.picture()[top_left] != NEW_INK {
        assert!(
            bench.half < stop + 2 * bench.frame,
            "the picture never changed"
        );
        bench.step();
    }
    let first_pixel = bench.half - 1;
    assert_eq!(
        first_pixel % 2,
        0,
        "pixel count 13 is the high half of a T-state"
    );
    (first_pixel / 2 - 6) % bench.frame
}

/// T-state 0 of the gate array: Timing Test label 14364, with label 0 taken
/// as the first clock edge that sees /INT. That reading of the labels is an
/// inference (14364 is 63 whole lines); the sources only say that the program
/// synchronises on the frame interrupt.
fn gate_array_origin<M: Rig>(model: &Model) -> u64 {
    (interrupt_tstate::<M>(model) + 14364) % u64::from(model.frame())
}

pub fn origin<M: Rig>(model: &Model) -> u64 {
    match model.waits {
        Waits::ClockHold { .. } => picture_origin::<M>(model),
        Waits::GateArray => gate_array_origin::<M>(model),
    }
}

// ---------------------------------------------------------------------------
// Programs
// ---------------------------------------------------------------------------

/// How to set the memory map, and which quarters are then contended.
#[derive(Clone, Copy, Debug)]
pub struct Map {
    pub label: &'static str,
    pub ports: (u8, u8),
    pub contended: Contended,
    /// Uncontended RAM for the filler instructions, and the ports to reach it.
    pub filler: u16,
    pub filler_ports: (u8, u8),
}

impl Map {
    /// The ordinary map, with fillers at $9000 (bank 2 on paged machines).
    pub const fn normal(label: &'static str, bank: u8, contended: Contended) -> Self {
        Self {
            label,
            ports: (bank, 0),
            contended,
            filler: 0x9000,
            filler_ports: (bank, 0),
        }
    }

    /// An all-RAM map of the +2A and +3. The fillers run from bank 3, which
    /// map 2 puts at $C000; map 1 has no uncontended RAM of its own.
    pub fn all_ram(config: u8) -> Self {
        let banks = ALL_RAM[usize::from(config)];
        Self {
            label: ["all-RAM 0", "all-RAM 1", "all-RAM 2", "all-RAM 3"][usize::from(config)],
            ports: (0, config << 1 | 1),
            contended: banks.map(|bank| bank >= 4),
            filler: 0xd000,
            filler_ports: (0, 0b101),
        }
    }
}

/// One instruction at a fixed place, with its machine cycles.
#[derive(Clone, Debug)]
pub struct Program {
    pub name: String,
    pub map: Map,
    pub code: Vec<u8>,
    pub regs: Regs,
    pub cycles: Vec<Cycle>,
}

type Instruction = (&'static str, Vec<u8>, Vec<Cycle>);

/// Instructions of one to six machine cycles, from Zilog's tables, with code
/// at `c`, and data, stack and IX at `d`.
fn instructions(c: u16, d: u16) -> Vec<Instruction> {
    use Cycle::{Fetch, FetchExtra, Internal, Read, Write};
    let [lo, hi] = d.to_le_bytes();
    vec![
        ("NOP", vec![0x00], vec![Fetch(c)]),
        ("INC HL", vec![0x23], vec![Fetch(c), FetchExtra(2)]),
        ("LD A,(HL)", vec![0x7e], vec![Fetch(c), Read(d)]),
        ("LD (HL),A", vec![0x77], vec![Fetch(c), Write(d)]),
        (
            "INC (HL)",
            vec![0x34],
            vec![Fetch(c), Read(d), Internal(1, d), Write(d)],
        ),
        (
            "JR e",
            vec![0x18, 0x00],
            vec![Fetch(c), Read(c + 1), Internal(5, c + 1)],
        ),
        (
            "PUSH HL",
            vec![0xe5],
            vec![Fetch(c), FetchExtra(1), Write(d - 1), Write(d - 2)],
        ),
        (
            "LD A,(nn)",
            vec![0x3a, lo, hi],
            vec![Fetch(c), Read(c + 1), Read(c + 2), Read(d)],
        ),
        (
            "LD (nn),A",
            vec![0x32, lo, hi],
            vec![Fetch(c), Read(c + 1), Read(c + 2), Write(d)],
        ),
        (
            "LDI",
            vec![0xed, 0xa0],
            vec![
                Fetch(c),
                Fetch(c + 1),
                Read(d),
                Write(d + 1),
                Internal(2, d + 1),
            ],
        ),
        (
            "EX (SP),HL",
            vec![0xe3],
            vec![
                Fetch(c),
                Read(d),
                Read(d + 1),
                Internal(1, d + 1),
                Write(d + 1),
                Write(d),
                Internal(2, d),
            ],
        ),
        (
            "LD IX,(nn)",
            vec![0xdd, 0x2a, lo, hi],
            vec![
                Fetch(c),
                Fetch(c + 1),
                Read(c + 2),
                Read(c + 3),
                Read(d),
                Read(d + 1),
            ],
        ),
        (
            "INC (IX+0)",
            vec![0xdd, 0x34, 0x00],
            vec![
                Fetch(c),
                Fetch(c + 1),
                Read(c + 2),
                Internal(5, c + 2),
                Read(d),
                Internal(1, d),
                Write(d),
            ],
        ),
    ]
}

fn memory_program(map: Map, instruction: Instruction, c: u16, d: u16) -> Program {
    let (name, code, cycles) = instruction;
    Program {
        name: format!("{name} at ${c:04X}, data at ${d:04X}, {}", map.label),
        map,
        code,
        regs: Regs {
            pc: c,
            sp: d,
            de: d + 1,
            hl: d,
            ix: d,
            bc: 0x0101,
            ..Regs::default()
        },
        cycles,
    }
}

/// Every instruction with code and data each contended and not.
fn all_instructions(map: Map) -> Vec<Program> {
    let mut programs = Vec::new();
    for c in [0x9100, 0x6100] {
        for d in [0xa100, 0x7100] {
            for instruction in instructions(c, d) {
                programs.push(memory_program(map, instruction, c, d));
            }
        }
    }
    // ROM is never contended, and reads as whatever the empty socket holds.
    let read_rom = instructions(0x9100, 0x0100).swap_remove(2);
    programs.push(memory_program(map, read_rom, 0x9100, 0x0100));
    programs
}

/// A few instructions with code, then data, in the 16K at `base`.
fn quarter_instructions(map: Map, base: u16) -> Vec<Program> {
    let mut programs = Vec::new();
    let here = base + 0x2100;
    let elsewhere = map.filler + 0x100;
    for index in [0, 5] {
        let instruction = instructions(here, here + 0x80).swap_remove(index);
        programs.push(memory_program(map, instruction, here, here + 0x80));
    }
    // Code outside the quarter needs the filler RAM to be in this map.
    if map.ports == map.filler_ports {
        for index in [2, 4] {
            let instruction = instructions(elsewhere, here).swap_remove(index);
            programs.push(memory_program(map, instruction, elsewhere, here));
        }
    }
    programs
}

/// IN and OUT through (C) and through (n), to one port.
fn port_programs(map: Map, port: u16) -> Vec<Program> {
    use Cycle::{Fetch, Input, Output, Read};
    let c = 0x9100;
    let [lo, hi] = port.to_le_bytes();
    let program = |name: &str, code: Vec<u8>, cycles: Vec<Cycle>| Program {
        name: format!("{name} port ${port:04X}, {}", map.label),
        map,
        code,
        regs: Regs {
            pc: c,
            sp: 0xa100,
            af: u16::from(hi) << 8,
            bc: port,
            ..Regs::default()
        },
        cycles,
    };
    vec![
        program(
            "IN A,(C)",
            vec![0xed, 0x78],
            vec![Fetch(c), Fetch(c + 1), Input(port)],
        ),
        program(
            "OUT (C),A",
            vec![0xed, 0x79],
            vec![Fetch(c), Fetch(c + 1), Output(port)],
        ),
        program(
            "IN A,(n)",
            vec![0xdb, lo],
            vec![Fetch(c), Read(c + 1), Input(port)],
        ),
        program(
            "OUT (n),A",
            vec![0xd3, lo],
            vec![Fetch(c), Read(c + 1), Output(port)],
        ),
    ]
}

// ---------------------------------------------------------------------------
// Measuring and comparing
// ---------------------------------------------------------------------------

/// One run of a program.
#[derive(Clone, Debug)]
struct Sample {
    arrival: u32,
    cost: u64,
    strobes: Strobes,
    accumulator: u8,
}

/// Release builds try every arrival. Debug builds keep the lines around each
/// edge of the display, and a scattering of the rest.
fn wanted(model: &Model, t: u32) -> bool {
    let line = t / model.line;
    !cfg!(debug_assertions)
        || matches!(line, 0 | 191 | 192)
        || line == model.lines - 1
        || t.is_multiple_of(61)
}

/// Run a program from each wanted arrival, on one continuously running
/// machine. `t0` is T-state 0; `prepare` fills memory first.
fn measure<M: Rig>(
    model: &Model,
    t0: u64,
    program: &Program,
    prepare: impl Fn(&mut M),
) -> Vec<Sample> {
    let map = program.map;
    let mut bench = Bench::<M>::new(model);
    let frame = bench.frame;
    prepare(&mut bench.m);
    bench.m.page(map.ports.0, map.ports.1);
    bench.poke_all(program.regs.pc, &program.code);
    bench.m.page(map.filler_ports.0, map.filler_ports.1);
    bench.place_fillers(map.filler);
    // Let the CPU leave whatever it was doing for the fillers.
    bench.idle_until(map.filler, 16);

    let mut todo: Vec<bool> = (0..model.frame()).map(|t| wanted(model, t)).collect();
    let mut left = todo.iter().filter(|&&t| t).count();
    let mut samples = Vec::with_capacity(left);
    let arrival_at = |now: u64| ((now + frame - t0) % frame) as usize;
    while left > 0 {
        let now = bench.now();
        let gap = (0..frame + 4)
            .find(|&gap| (gap == 0 || gap >= 4) && todo[arrival_at(now + gap)])
            .expect("an arrival is left within a frame");
        bench.idle_until(map.filler, now + gap);

        let arrival = arrival_at(bench.now());
        if map.ports != map.filler_ports {
            bench.m.page(map.ports.0, map.ports.1);
        }
        bench.m.set_regs(&program.regs);
        let start = bench.half;
        let mut strobes = Vec::new();
        let mut old = Pins::default();
        loop {
            bench.step();
            let pins = bench.m.pins();
            let offset = bench.half - 1 - start;
            for (strobe, before, after) in [
                (Strobe::Mreq, old.mreq, pins.mreq),
                (Strobe::Iorq, old.iorq, pins.iorq),
                (Strobe::Wr, old.wr, pins.wr),
            ] {
                if after && !before {
                    strobes.push((strobe, offset));
                }
            }
            if offset == 0 {
                assert!(pins.m1 && pins.addr == program.regs.pc, "not a fresh fetch");
            }
            old = pins;
            if bench.m.at_boundary() {
                break;
            }
        }
        if map.ports != map.filler_ports {
            bench.m.page(map.filler_ports.0, map.filler_ports.1);
        }
        samples.push(Sample {
            arrival: arrival as u32,
            cost: bench.now() - start / 2,
            strobes,
            accumulator: bench.m.accumulator(),
        });
        todo[arrival] = false;
        left -= 1;
    }
    samples
}

/// Where an arrival falls, for messages.
fn describe(model: &Model, t: u32) -> String {
    format!(
        "T-state {t} (line {}, T {})",
        t / model.line,
        t % model.line
    )
}

/// Compare a program's runs with the sources. Returns the number of arrivals
/// that disagree and a description of the earliest.
fn compare(model: &Model, program: &Program, samples: &[Sample]) -> Result<(), (usize, String)> {
    let mut wrong: Vec<(&Sample, Timing)> = samples
        .iter()
        .map(|s| {
            (
                s,
                expected(model, program.map.contended, &program.cycles, s.arrival),
            )
        })
        .filter(|(s, want)| {
            s.cost != want.cost || (!want.strobes.is_empty() && s.strobes != want.strobes)
        })
        .collect();
    wrong.sort_by_key(|(s, _)| s.arrival);
    let Some((sample, want)) = wrong.first() else {
        return Ok(());
    };
    let mut text = format!(
        "{}: {}: expected {} T-states, took {}",
        program.name,
        describe(model, sample.arrival),
        want.cost,
        sample.cost
    );
    if sample.cost == want.cost {
        write!(
            text,
            "; strobes in half T-states expected {:?}, seen {:?}",
            want.strobes, sample.strobes
        )
        .expect("writing to a String");
    }
    write!(
        text,
        " ({} of {} arrivals differ)",
        wrong.len(),
        samples.len()
    )
    .expect("writing to a String");
    Err((wrong.len(), text))
}

/// Run a job for every item, across the available processors.
fn in_parallel<T: Sync>(items: &[T], job: impl Fn(&T) -> Option<String> + Sync) -> Vec<String> {
    let next = AtomicUsize::new(0);
    let failures = Mutex::new(Vec::new());
    let workers = std::thread::available_parallelism().map_or(2, usize::from);
    std::thread::scope(|scope| {
        for _ in 0..workers.min(items.len()) {
            scope.spawn(|| {
                while let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if let Some(failure) = job(item) {
                        failures.lock().expect("no worker panicked").push(failure);
                    }
                }
            });
        }
    });
    let mut failures = failures.into_inner().expect("no worker panicked");
    failures.sort();
    failures
}

fn check_programs<M: Rig>(model: &Model, programs: &[Program]) {
    assert!(!programs.is_empty());
    let t0 = origin::<M>(model);
    let failures = in_parallel(programs, |program| {
        let samples = measure::<M>(model, t0, program, |_| {});
        compare(model, program, &samples)
            .err()
            .map(|(_, text)| text)
    });
    assert!(
        failures.is_empty(),
        "{}: {} of {} programs disagree with the hardware sources:\n{}",
        model.name,
        failures.len(),
        programs.len(),
        failures.join("\n")
    );
}

// ---------------------------------------------------------------------------
// Checks shared by the machines
// ---------------------------------------------------------------------------

/// The frame is as long as the sources say.
pub fn frame_length<M: Rig>(model: &Model) {
    let mut bench = Bench::<M>::new(model);
    let mut falls = Vec::new();
    let mut low = false;
    while falls.len() < 3 {
        bench.step();
        let now = bench.m.pins().irq;
        if now && !low {
            falls.push(bench.half);
        }
        low = now;
        assert!(bench.half < 8 * bench.frame, "/INT did not repeat");
    }
    for pair in falls.windows(2) {
        assert_eq!(
            pair[1] - pair[0],
            2 * bench.frame,
            "{}: frame length",
            model.name
        );
    }
}

/// Memory waits: instructions of one to six machine cycles, at every arrival.
/// On a clock-holding machine this also checks where /MREQ and /WR fall.
pub fn memory_waits<M: Rig>(model: &Model, map: Map) {
    check_programs::<M>(model, &all_instructions(map));
}

/// Memory waits in the 16K at $C000, under each of several maps.
pub fn paged_memory_waits<M: Rig>(model: &Model, maps: &[Map]) {
    let programs: Vec<Program> = maps
        .iter()
        .flat_map(|&map| quarter_instructions(map, 0xc000))
        .collect();
    check_programs::<M>(model, &programs);
}

/// Memory waits in every quarter of the +2A and +3's all-RAM maps.
pub fn all_ram_waits<M: Rig>(model: &Model) {
    let programs: Vec<Program> = (0..4)
        .map(Map::all_ram)
        .flat_map(|map| {
            [0x0000, 0x4000, 0x8000, 0xc000]
                .into_iter()
                .flat_map(move |base| quarter_instructions(map, base))
        })
        .collect();
    check_programs::<M>(model, &programs);
}

/// Port waits: IN and OUT, for each port and map given. Every port has A1
/// high, so that none of them reaches a paging register.
pub fn port_waits<M: Rig>(model: &Model, ports: &[(Map, u16)]) {
    let programs: Vec<Program> = ports
        .iter()
        .flat_map(|&(map, port)| {
            assert!(port & 2 != 0, "port ${port:04X} could page memory");
            port_programs(map, port)
        })
        .collect();
    check_programs::<M>(model, &programs);
}

/// Refresh addresses in contended RAM do not add a wait to a NOP: MREQT23
/// "goes high for T-states T2 and T3, disabling contention checking" (Smith
/// ch. 18, pp. 192-193), and the refresh /MREQ then covers T4.
pub fn refresh_adds_no_wait<M: Rig>(model: &Model, map: Map) {
    let programs: Vec<Program> = [0x9100, 0x6100]
        .into_iter()
        .map(|c| {
            let mut program = memory_program(map, instructions(c, c).swap_remove(0), c, c);
            program.name += ", I = $40";
            program.regs.i = 0x40;
            program
        })
        .collect();
    check_programs::<M>(model, &programs);
}

/// Where the clock is held (Smith ch. 18, pp. 190-192).
///
/// The address is out and /MREQ still high throughout: "the downward clock
/// transition does not occur and the Z80 memory control signals remain
/// inactive". The hold ends when C2 and C3 are both low, which puts the
/// falling /MREQ of every held access at a count divisible by 16.
pub fn clock_hold_position<M: Rig>(model: &Model, map: Map) {
    let t0 = origin::<M>(model);
    let mut bench = Bench::<M>::new(model);
    let (code, filler) = (0x9100, map.filler);
    bench.poke_all(code, &[0x7e]); // LD A,(HL)
    bench.place_fillers(filler);
    bench.idle_until(filler, 16);
    let line = u64::from(model.line);
    let mut held = 0;
    for n in 0..128u64 {
        // Lines 0, 3, 6, ... with a read whose T1 starts at T `n` of each.
        let target = t0 + 2 * bench.frame + (n * 3 % 192) * line + n;
        // Visit the lines in order: one frame for each run through them.
        let target = target + (n * 3 / 192) * bench.frame;
        bench.idle_until(filler, target - 4);
        bench.m.set_regs(&Regs {
            pc: code,
            hl: 0x7100,
            sp: 0xa100,
            ..Regs::default()
        });
        // The opcode fetch.
        for _ in 0..8 {
            bench.step();
        }
        assert_eq!(bench.now(), target, "an uncontended fetch takes 4 T-states");
        let start = bench.half;
        loop {
            bench.step();
            let pins = bench.m.pins();
            assert_eq!(pins.addr, 0x7100, "the address is out for the whole of T1");
            if pins.mreq {
                break;
            }
        }
        let fall = bench.half - 1;
        let count = 2 * (target - t0) + 1 + (fall - start);
        let count = count % (2 * bench.frame) % (2 * line);
        if fall - start > 1 {
            held += 1;
            assert_eq!(
                count % 16,
                0,
                "{}: LD A,(HL) read at line {}, T {n}: expected /MREQ at a count \
                 divisible by 16, fell at count {count}",
                model.name,
                n * 3 % 192
            );
        } else {
            // Not held: the low half was one of the counts with C2 = C3 = 0.
            assert_eq!(
                count & 0b1100,
                0,
                "{}: LD A,(HL) read at line {}, T {n}: expected a hold, /MREQ fell \
                 at count {count}",
                model.name,
                n * 3 % 192
            );
        }
        bench.finish_instruction();
    }
    // Six arrivals in eight wait.
    assert_eq!(held, 96, "{}: held reads out of 128", model.name);
}

/// A HALT in contended RAM waits like a NOP in every repeated fetch. Zilog:
/// the halted CPU executes NOPs, each a normal M1 cycle.
pub fn halted_fetches_wait<M: Rig>(model: &Model, map: Map) {
    let t0 = origin::<M>(model);
    let code = 0x6100;
    for phase in 0..8 {
        let mut bench = Bench::<M>::new(model);
        bench.poke_all(code, &[0x76, 0x00]);
        bench.place_fillers(map.filler);
        let mut t = u32::try_from(bench.frame).expect("fits") - 40 + phase;
        bench.idle_until(map.filler, t0 + bench.frame + u64::from(t));
        bench.m.set_regs(&Regs {
            pc: code,
            ..Regs::default()
        });
        for fetch in 0..200 {
            let start = bench.now();
            bench.step();
            bench.finish_instruction();
            let taken = bench.now() - start;
            let want = expected(model, map.contended, &[Cycle::Fetch(code)], t).cost;
            assert_eq!(
                taken,
                want,
                "{}: halted fetch {fetch} at {}: expected {want} T-states, took {taken}",
                model.name,
                describe(model, t % model.frame())
            );
            t += want as u32;
        }
    }
}

/// The floating bus: what `IN A,(n)` from an unattached port returns, for
/// every T-state in which the CPU can latch it.
///
/// Zilog: an input latches the data on the falling clock edge of its last
/// T-state. [`Model::fetched`] gives the byte that is then on the bus. The
/// screen is filled twice, with the low and then the high seven bits of each
/// byte's offset, so that together the two readings name the address.
///
/// The sources do not say what the CPU reads between fetches, so the test
/// asks only that it is always the same value and not a screen byte.
pub fn floating_bus<M: Rig>(model: &Model, screens: &[(Map, u16)]) {
    let t0 = origin::<M>(model);
    let mut jobs = Vec::new();
    for &(map, screen) in screens {
        // Contended high bytes too: the waits move the latching T-state.
        for port in [0x00ff, 0x40ff] {
            for shift in [0, 7] {
                jobs.push((port_programs(map, port).swap_remove(2), screen, shift));
            }
        }
    }
    let failures = in_parallel(&jobs, |(program, screen, shift)| {
        let map = program.map;
        let pattern = |offset: u16| (offset >> shift & 0x7f) as u8;
        let samples = measure::<M>(model, t0, program, |m| {
            m.page(map.ports.0, map.ports.1);
            for offset in 0..0x1b00 {
                // The other screen gets different bytes, where there is one.
                m.poke(0x4000 + offset, pattern(offset) ^ 0x2a);
                m.poke(screen + offset, pattern(offset));
            }
        });
        let latch = |s: &Sample| {
            s.arrival + expected(model, map.contended, &program.cycles, s.arrival).last as u32
        };
        let border = samples.iter().find(|s| latch(s) / model.line == 250);
        let idle = border.expect("a sample in the border").accumulator;
        let mut wrong: Vec<_> = samples
            .iter()
            .filter_map(|s| {
                let want = model.fetched(latch(s)).map_or(idle, pattern);
                (s.accumulator != want).then_some((latch(s) % model.frame(), s, want))
            })
            .collect();
        wrong.sort_by_key(|(t, ..)| *t);
        if idle < 0x80 {
            return Some(format!("{}: reads ${idle:02X} in the border", program.name));
        }
        let &(t, sample, want) = wrong.first()?;
        Some(format!(
            "{}, screen at ${screen:04X}, offset bits {shift}-{}: started at {}, \
             latched at {}: expected ${want:02X}, read ${:02X} ({} of {} differ)",
            program.name,
            shift + 6,
            describe(model, sample.arrival),
            describe(model, t),
            sample.accumulator,
            wrong.len(),
            samples.len()
        ))
    });
    assert!(
        failures.is_empty(),
        "{}:\n{}",
        model.name,
        failures.join("\n")
    );
}

/// The +2A and +3 have no floating bus (the variant table in the timing
/// notes): an unattached port reads the same all through the frame.
pub fn no_floating_bus<M: Rig>(model: &Model, map: Map) {
    let t0 = origin::<M>(model);
    for port in [0x00ff, 0x40ff] {
        let program = port_programs(map, port).swap_remove(2);
        let samples = measure::<M>(model, t0, &program, |m| {
            for offset in 0..0x1b00u16 {
                m.poke(0x4000 + offset, offset as u8 & 0x7f);
            }
        });
        let first = &samples[0];
        for s in &samples {
            assert_eq!(
                s.accumulator,
                first.accumulator,
                "{}: {}: started at {}, read ${:02X}; at {} it read ${:02X}",
                model.name,
                program.name,
                describe(model, s.arrival),
                s.accumulator,
                describe(model, first.arrival),
                first.accumulator
            );
        }
    }
}

/// How long /INT lasts, and how far it leads the display, on the 48K.
///
/// Smith ch. 21: the pulse is "active for exactly 32 T-states" (p. 226) and
/// comes 64 lines, or 14336 T-states, before the first pixel (p. 227). He
/// also records machines with a "late timing" of 14335, whose Z80 misses the
/// first clock edge after /INT falls (pp. 227-228). Both are real 48Ks, so
/// both pass; nothing else does.
///
/// Not asserted: the count on which the pin itself falls. Smith's equation
/// (p. 226) puts it at count 0 of line 248. A machine can only show the late
/// timing here by moving the pin, since the CPU model has no set-up time.
pub fn interrupt_leads_display<M: Rig>(model: &Model) {
    let (_, width) = interrupt_pulse::<M>(model);
    assert_eq!(width, 2 * 32, "{}: /INT width in half T-states", model.name);
    let frame = u64::from(model.frame());
    let lead = (origin::<M>(model) + 2 * frame - interrupt_tstate::<M>(model)) % frame;
    println!(
        "{}: /INT is first seen {lead} T-states before the display",
        model.name
    );
    assert!(
        lead == 14336 || lead == 14335,
        "{}: expected /INT 14336 (or, late, 14335) T-states before the display, got {lead}",
        model.name
    );
}

/// What happened after an interrupt program started.
struct Response {
    /// T-state at which the acknowledge cycle began, if one did.
    taken: Option<u64>,
    /// T-states from there to the handler's first fetch.
    length: u64,
}

/// Run a program that enables interrupts, from T-state `start`, for up to
/// `limit` T-states.
fn interrupt_run<M: Rig>(
    model: &Model,
    map: Map,
    start: u64,
    limit: u64,
    code: &[u8],
    regs: Regs,
    handler: u16,
) -> Response {
    let mut bench = Bench::<M>::new(model);
    bench.poke_all(regs.pc, code);
    // The IM 2 vector: the undriven bus reads $FF in the acknowledge.
    let vector = u16::from(regs.i) << 8 | 0xff;
    let [lo, hi] = 0x9300u16.to_le_bytes();
    bench.poke_all(vector, &[lo, hi]);
    bench.place_fillers(map.filler);
    bench.idle_until(map.filler, start);
    bench.m.set_regs(&regs);
    let mut fetch = bench.half;
    let mut taken = None;
    let mut old = Pins::default();
    while bench.half < 2 * (start + limit) {
        bench.step();
        let pins = bench.m.pins();
        if pins.m1 && !old.m1 {
            fetch = bench.half - 1;
            if let Some(taken) = taken {
                assert_eq!(pins.addr, handler, "the response ends at the handler");
                return Response {
                    taken: Some(taken),
                    length: fetch / 2 - taken,
                };
            }
        }
        // /M1 with /IORQ is the acknowledge; it began when /M1 fell.
        if pins.m1 && pins.iorq && taken.is_none() {
            assert_eq!(fetch % 2, 0, "the acknowledge starts on a T-state");
            taken = Some(fetch / 2);
        }
        old = pins;
    }
    assert!(taken.is_none(), "the response never reached the handler");
    Response { taken, length: 0 }
}

/// Interrupts are taken at the first instruction boundary whose sample point
/// sees /INT, and the response takes 13 T-states in IM 1 and 19 in IM 2.
///
/// Zilog: /INT is sampled on the rising edge of the last clock of an
/// instruction (Smith agrees, ch. 21), the halted CPU runs 4-T-state NOPs,
/// and the two response times are in the interrupt-mode descriptions.
///
/// /INT falls in the border on every machine, so these times also hold with
/// PC and the stack in contended RAM. Smith's equations do say what would
/// happen if /INT came during the display: with PC contended and /MREQ high,
/// MREQT23 never rises, so the acknowledge would be tested in T1, T2 and the
/// first wait state at least. No stock machine can show it.
///
/// The pulse width comes from Smith for the 48K, and is checked in
/// [`interrupt_leads_display`]. Elsewhere the sources give none, so the end
/// of the window is taken from the pin.
pub fn halt_and_interrupt<M: Rig>(model: &Model, map: Map) {
    let int = interrupt_tstate::<M>(model);
    let (fall, width) = interrupt_pulse::<M>(model);
    // The first T-state whose opening edge no longer sees /INT.
    let end = (fall + width).div_ceil(2);
    let seen = |t: u64| (int..end).contains(&t);

    for (im, handler, length) in [(1, 0x0038, 13), (2, 0x9300, 19)] {
        for (pc, sp) in [(0x9100, 0xa100), (0x6100, 0x7100), (0x6101, 0x7101)] {
            let regs = |iff| Regs {
                pc,
                sp,
                i: 0x92,
                im,
                iff,
                ..Regs::default()
            };
            let check = |what: &str, start: u64, boundaries: &[u64], response: &Response| {
                let want = boundaries.iter().copied().find(|&b| seen(b - 1));
                let show = |t: Option<u64>| t.map(|t| t as i64 - int as i64);
                assert_eq!(
                    show(response.taken),
                    show(want),
                    "{}: {what} at ${pc:04X}, IM {im}, started {} T-states from the first \
                     edge that sees /INT: acknowledge (left) should start at (right)",
                    model.name,
                    start as i64 - int as i64
                );
                if want.is_some() {
                    assert_eq!(
                        response.length, length,
                        "{}: {what} at ${pc:04X}: IM {im} response length",
                        model.name
                    );
                }
            };
            // HALT, in each phase of its loop.
            for phase in 0..4 {
                let start = int - 24 - phase;
                let boundaries: Vec<u64> = (1..=16).map(|n| start + 4 * n).collect();
                let run =
                    interrupt_run::<M>(model, map, start, 100, &[0x76, 0x00], regs(true), handler);
                check("HALT", start, &boundaries, &run);
            }
            // EI and NOPs, from before the pulse until after it. EI puts off
            // the first test to the end of the NOP that follows it.
            for start in int - 12..end + 4 {
                let boundaries: Vec<u64> = (2..=12).map(|n| start + 4 * n).collect();
                let mut code = [0x00; 32];
                code[0] = 0xfb;
                let run = interrupt_run::<M>(model, map, start, 48, &code, regs(false), handler);
                check("EI, NOPs", start, &boundaries, &run);
            }
        }
    }
}

/// The comparison must notice an error of one T-state, in the origin, in a
/// single measured cost, and in a single strobe.
pub fn comparison_is_sensitive<M: Rig>(model: &Model, map: Map) {
    let program = memory_program(
        map,
        instructions(0x9100, 0x7100).swap_remove(2),
        0x9100,
        0x7100,
    );
    let t0 = origin::<M>(model);
    let samples = measure::<M>(model, t0, &program, |_| {});
    assert_eq!(compare(model, &program, &samples), Ok(()));

    for shift in [1, u64::from(model.frame()) - 1] {
        let shifted = measure::<M>(model, t0 + shift, &program, |_| {});
        let (count, _) = compare(model, &program, &shifted).expect_err("a shifted origin");
        assert!(
            count > samples.len() / 8,
            "only {count} arrivals noticed the shift"
        );
    }

    let victim = samples
        .iter()
        .position(|s| s.arrival == 5)
        .expect("arrival 5");
    for change in [1i64, -1] {
        let mut doctored = samples.clone();
        doctored[victim].cost = doctored[victim].cost.wrapping_add_signed(change);
        let (count, text) = compare(model, &program, &doctored).expect_err("a wrong cost");
        assert_eq!(count, 1);
        assert!(
            text.contains("LD A,(HL)")
                && text.contains("T-state 5 (line 0, T 5)")
                && text.contains(&format!("expected {}", samples[victim].cost))
                && text.contains(&format!("took {}", doctored[victim].cost)),
            "{text}"
        );
    }

    if model.waits != Waits::GateArray {
        let mut doctored = samples.clone();
        doctored[victim].strobes[2].1 += 1;
        let (count, _) = compare(model, &program, &doctored).expect_err("a late strobe");
        assert_eq!(count, 1);
    }
}
