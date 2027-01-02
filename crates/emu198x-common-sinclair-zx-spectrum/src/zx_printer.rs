//! The Sinclair ZX Printer, which burns dots into aluminised paper.
//!
//! Two styli on a moving belt cross the paper one after the other, while a
//! roller feeds the paper past them. Where a stylus has power it evaporates
//! the coating, and the black backing shows. An encoder disc gives the
//! computer 256 pulses in each crossing, and the computer answers each pulse
//! by turning the power on or off for that dot.
//!
//! # Sources
//!
//! - *ZX Printer Operating Instructions* (Sinclair Research, 1981), technical
//!   appendix, for the port, its bits, its latches and the speeds.
//! - *ZX Printer Service Manual* (Sinclair Research; Spectrum For Everyone
//!   edition, revision 1.1), §2 and figures 6 and 7, for the mechanism. The
//!   printer has wires for D0, D1, D2, D6, D7, A2, `/RD`, `/WR` and `/IORQ`.
//!   It has none for `/RESET`.
//! - Syntax, March 1982, "Technical Details for ZX Printing", for the time a
//!   ZX81 takes to copy its screen.
//!
//! # Speed
//!
//! At full speed a stylus is on the paper for about 32 ms and off it for
//! about 16 ms, so a dot takes 125 µs. The same page of the instructions gives
//! about 60 µs between pulses, which doesn't fit its other two figures. Syntax
//! timed a ZX81 `COPY`, which is 192 rows, at 12 seconds. That is 62 ms a row,
//! against 48 ms from the first two figures and 23 ms from the third, so the
//! model uses the first two.
//!
//! No source gives the slow speed. The model halves the full one. Programs
//! wait for each pulse, so either speed prints the same dots.

/// Dots across the paper.
pub const DOTS_PER_ROW: usize = 256;
/// Bytes in a printed row: a bit for each dot, the leftmost in bit 7, set
/// where the paper is black.
pub const BYTES_PER_ROW: usize = DOTS_PER_ROW / 8;
/// The most rows kept, about 23 m of paper. The printer runs on after that,
/// but what it prints is lost. It bounds the memory that a program which
/// leaves the motor running can take.
pub const MAX_ROWS: usize = 65_536;

/// From one stylus meeting the paper to the next doing so, in dots: 32 ms on
/// the paper and 16 ms off it.
const DOTS_PER_SCAN: u16 = 384;
/// Where a stylus leaves the paper, and where the motor stops.
const PAPER_EDGE: u16 = DOTS_PER_ROW as u16;
const DOTS_PER_SECOND: u64 = 8_000;
const SLOW_DOTS_PER_SECOND: u64 = DOTS_PER_SECOND / 2;

/// D1, written: run the motor slowly.
const SLOW: u8 = 0x02;
/// D2, written: stop the motor.
const STOP: u8 = 0x04;
/// D7, written: put power on the stylus.
const POWER: u8 = 0x80;

/// D0, read: the encoder has given a pulse.
const ENCODER: u8 = 0x01;
/// D6, read: low because the printer is there.
const ABSENT: u8 = 0x40;
/// D7, read: a stylus has met the paper.
const PAPER: u8 = 0x80;
/// The bits that the printer drives. It has no wires for the others.
const DRIVEN: u8 = ENCODER | ABSENT | PAPER;

/// A ZX Printer and the paper that has come out of it.
///
/// It works out where the styli are from the machine's own clock, which the
/// owner passes as T-states into the frame, and which
/// [`end_frame`](Self::end_frame) winds back.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ZxPrinter {
    cpu_hz: u64,
    /// The T-state in the frame that the rest of the state is for.
    now: u32,
    /// The last byte written.
    control: u8,
    /// D0 and D7 stay high from the event until the next write.
    encoder: bool,
    paper: bool,
    /// Dots since a stylus last met the paper.
    dot: u16,
    /// The part of the next dot gone by, in 1/`cpu_hz` of a dot.
    part: u64,
    /// What the program wrote for this dot, if it has written.
    answer: Option<bool>,
    row: [u8; BYTES_PER_ROW],
    printout: Vec<u8>,
}

impl ZxPrinter {
    /// A printer that has just been switched on, with its styli off the paper.
    /// `cpu_hz` is the rate of the T-states it is given, and `now` the T-state
    /// in the frame.
    #[must_use]
    pub const fn new(cpu_hz: u64, now: u32) -> Self {
        Self {
            cpu_hz,
            now,
            control: STOP,
            encoder: false,
            paper: false,
            dot: PAPER_EDGE,
            part: 0,
            answer: None,
            row: [0; BYTES_PER_ROW],
            printout: Vec::new(),
        }
    }

    /// Whether the printer answers this port. It decodes only A2, which must
    /// be low.
    #[must_use]
    pub const fn claims_port(port: u16) -> bool {
        port & 0x04 == 0
    }

    /// Whether this state, perhaps from a save, makes sense on a machine whose
    /// T-states run at `cpu_hz`.
    #[must_use]
    pub fn is_valid(&self, cpu_hz: u64) -> bool {
        self.cpu_hz == cpu_hz
            && self.dot < DOTS_PER_SCAN
            && self.part < cpu_hz
            && self.printout.len().is_multiple_of(BYTES_PER_ROW)
            && self.printout.len() <= MAX_ROWS * BYTES_PER_ROW
    }

    /// Everything printed so far, [`BYTES_PER_ROW`] bytes to a row, as of the
    /// last access or the end of the last frame. A row joins it when the
    /// stylus leaves the paper.
    #[must_use]
    pub fn printout(&self) -> &[u8] {
        &self.printout
    }

    /// What the computer reads at T-state `now`, if the bus holds `bus`
    /// without the printer.
    pub fn read(&mut self, now: u32, bus: u8) -> u8 {
        self.advance_to(now);
        let mut value = bus & !DRIVEN;
        if self.encoder {
            value |= ENCODER;
        }
        if self.paper || self.powered() {
            value |= PAPER;
        }
        value
    }

    /// The computer writes `value` at T-state `now`. Any write clears both
    /// latches.
    pub fn write(&mut self, now: u32, value: u8) {
        self.advance_to(now);
        self.control = value;
        self.encoder = false;
        self.paper = false;
        if self.dot < PAPER_EDGE {
            // The ROM turns the power off for the next row part-way through
            // the last dot of this one. The stylus has marked that dot by
            // then, so a later write doesn't take the mark away.
            self.answer = Some(self.powered() || self.answer == Some(true));
        }
    }

    /// The computer is switched off and on, and the printer, which takes its
    /// power from it, with it. The motor carries the stylus off the paper. The
    /// printout stays, and the frame starts again from T-state 0.
    pub fn restart(&mut self, now: u32) {
        self.write(now, STOP);
        self.now = 0;
    }

    /// The machine's frame, `tstates` long, has ended.
    pub fn end_frame(&mut self, tstates: u32) {
        self.advance_to(tstates);
        self.now -= tstates;
    }

    const fn powered(&self) -> bool {
        self.control & POWER != 0
    }

    /// Told to stop, the printer runs on until the stylus is off the paper.
    const fn motor_runs(&self) -> bool {
        self.control & STOP == 0 || self.dot < PAPER_EDGE
    }

    fn advance_to(&mut self, now: u32) {
        let mut tstates = u64::from(now.saturating_sub(self.now));
        self.now = self.now.max(now);
        let rate = if self.control & SLOW == 0 {
            DOTS_PER_SECOND
        } else {
            SLOW_DOTS_PER_SECOND
        };
        while tstates > 0 && self.motor_runs() {
            let step = (self.cpu_hz - self.part).div_ceil(rate).min(tstates);
            tstates -= step;
            self.part += step * rate;
            if self.part >= self.cpu_hz {
                self.part -= self.cpu_hz;
                self.next_dot();
            }
        }
    }

    fn next_dot(&mut self) {
        if self.dot < PAPER_EDGE {
            let dot = usize::from(self.dot);
            if self.answer.take().unwrap_or(self.powered()) {
                self.row[dot / 8] |= 0x80 >> (dot % 8);
            }
        }
        self.dot = (self.dot + 1) % DOTS_PER_SCAN;
        if self.dot == PAPER_EDGE {
            let row = std::mem::take(&mut self.row);
            if self.printout.len() < MAX_ROWS * BYTES_PER_ROW {
                self.printout.extend_from_slice(&row);
            }
        }
        self.paper |= self.dot == 0;
        // The paper signal gates the encoder's (figure 6), and power on the
        // stylus raises that signal wherever the stylus is.
        self.encoder |= self.dot < PAPER_EDGE || self.powered();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ten T-states to a dot at full speed.
    const HZ: u64 = 80_000;
    const DOT: u32 = 10;
    const GAP: u32 = 128 * DOT;
    const SCAN: u32 = 384 * DOT;

    fn printer() -> ZxPrinter {
        ZxPrinter::new(HZ, 0)
    }

    fn rows(printer: &ZxPrinter) -> usize {
        printer.printout().len() / BYTES_PER_ROW
    }

    /// Answers each pulse of a row from `bits`, as the ROM does, and returns
    /// the time of the last answer.
    fn print_row(printer: &mut ZxPrinter, mut now: u32, speed: u8, bits: &[u8; 32]) -> u32 {
        printer.write(now, speed);
        while printer.read(now, 0) & PAPER == 0 {
            now += 1;
        }
        for dot in 0..DOTS_PER_ROW {
            while printer.read(now, 0) & ENCODER == 0 {
                now += 1;
            }
            let black = bits[dot / 8] << (dot % 8) & 0x80;
            now += 1;
            printer.write(now, speed | black);
        }
        now
    }

    #[test]
    fn only_a2_selects_it() {
        for port in 0..=u16::MAX {
            assert_eq!(ZxPrinter::claims_port(port), port & 4 == 0);
        }
        assert!(ZxPrinter::claims_port(0x00FB));
        assert!(!ZxPrinter::claims_port(0x00FE));
    }

    #[test]
    fn it_drives_three_bits_and_leaves_the_rest() {
        let mut printer = printer();
        assert_eq!(printer.read(0, 0xFF), 0x3E, "D6 is low: it is there");
        assert_eq!(printer.read(0, 0x00), 0x00);
        printer.write(0, 0);
        assert_eq!(printer.read(GAP, 0xFF), 0xBF, "stylus and encoder");
        assert_eq!(printer.read(GAP, 0x2A), 0xAB);
    }

    #[test]
    fn nothing_moves_until_the_motor_starts() {
        let mut printer = printer();
        let fresh = printer.read(0, 0);
        assert_eq!(printer.read(10 * SCAN, 0), fresh);
        printer.write(10 * SCAN, STOP | SLOW);
        assert_eq!(printer.read(20 * SCAN, 0), fresh, "stop beats slow");
        assert_eq!(rows(&printer), 0);
    }

    #[test]
    fn both_latches_hold_until_a_write() {
        let mut printer = printer();
        printer.write(0, 0);
        assert_eq!(printer.read(GAP - 1, 0), 0);
        assert_eq!(printer.read(GAP, 0), PAPER | ENCODER);
        assert_eq!(printer.read(GAP + 300 * DOT, 0), PAPER | ENCODER);
        // Back on the paper, part-way through the next row.
        let now = GAP + SCAN + 3 * DOT;
        printer.write(now, 0);
        assert_eq!(printer.read(now, 0), 0);
        assert_eq!(printer.read(now + DOT - 1, 0), 0);
        assert_eq!(
            printer.read(now + DOT, 0),
            ENCODER,
            "met the paper long ago"
        );
    }

    #[test]
    fn there_are_256_pulses_to_a_row_at_either_speed() {
        for (speed, dot) in [(0, DOT), (SLOW, 2 * DOT)] {
            let mut printer = printer();
            printer.write(0, speed);
            let mut pulses = Vec::new();
            for now in 0..384 * dot + 128 * dot {
                if printer.read(now, 0) & ENCODER != 0 {
                    pulses.push(now);
                    printer.write(now, speed);
                }
            }
            let expected: Vec<u32> = (0..256).map(|n| (128 + n) * dot).collect();
            assert_eq!(pulses, expected);
        }
    }

    #[test]
    fn power_on_the_stylus_hides_the_edge_of_the_paper() {
        let mut printer = printer();
        printer.write(0, POWER);
        assert_eq!(printer.read(0, 0) & PAPER, PAPER, "off the paper");
        printer.write(1, 0);
        assert_eq!(printer.read(1, 0) & PAPER, 0);
    }

    #[test]
    fn each_answer_prints_its_own_dot() {
        let mut bits = [0; 32];
        for (n, byte) in bits.iter_mut().enumerate() {
            *byte = (n as u8).wrapping_mul(37) | 1;
        }
        for speed in [0, SLOW] {
            let mut printer = printer();
            let now = print_row(&mut printer, 0, speed, &bits);
            // The ROM starts the next row before this one's last dot is over.
            let now = print_row(&mut printer, now + 2, speed, &[0; 32]);
            printer.write(now + 2, STOP);
            printer.read(now + SCAN, 0);
            assert_eq!(printer.printout(), [bits, [0; 32]].concat());
        }
    }

    #[test]
    fn stopped_on_the_paper_it_finishes_the_row() {
        let mut printer = printer();
        printer.write(0, 0);
        printer.write(GAP + 10 * DOT, POWER);
        printer.write(GAP + 20 * DOT, STOP);
        assert_eq!(rows(&printer), 0);
        printer.read(GAP + 256 * DOT, 0);
        let mut expected = [0; 32];
        // Dots 10 to 19. The write in dot 20 takes the power off.
        expected[1] = 0b0011_1111;
        expected[2] = 0b1111_0000;
        assert_eq!(printer.printout(), expected);
        // And there it stays, a gap short of the next row.
        printer.write(50 * SCAN, 0);
        assert_eq!(printer.read(50 * SCAN + GAP - 1, 0) & PAPER, 0);
        assert_eq!(printer.read(50 * SCAN + GAP, 0) & PAPER, PAPER);
        assert_eq!(rows(&printer), 1);
    }

    #[test]
    fn a_motor_left_running_feeds_paper() {
        let mut printer = printer();
        printer.write(0, 0);
        printer.read(GAP + 9 * SCAN + 256 * DOT, 0);
        assert_eq!(printer.printout(), [0; 10 * BYTES_PER_ROW]);
        printer.write(GAP + 10 * SCAN - 1, POWER);
        printer.read(GAP + 10 * SCAN + 256 * DOT, 0);
        assert_eq!(printer.printout()[10 * BYTES_PER_ROW..], [0xFF; 32]);
    }

    #[test]
    fn the_end_of_a_frame_is_not_a_step_in_time() {
        let (mut whole, mut split) = (printer(), printer());
        whole.write(7, 0);
        split.write(7, 0);
        let frame = 997;
        for now in 0..=3 * SCAN {
            if now > 0 && now % frame == 0 {
                split.end_frame(frame);
            }
            if now % 13 == 0 {
                assert_eq!(whole.read(now, 0), split.read(now % frame, 0), "{now}");
            }
            if now % 31 == 0 {
                let value = if now % 62 == 0 { POWER } else { 0 };
                whole.write(now, value);
                split.write(now % frame, value);
            }
        }
        let now = 3 * SCAN + 7;
        assert_eq!(whole.read(now, 0), split.read(now % frame, 0));
        assert_eq!(rows(&whole), 3);
        assert_eq!(whole.printout(), split.printout());
    }

    #[test]
    fn a_restart_stops_it_and_keeps_the_printout() {
        let mut printer = printer();
        printer.write(0, POWER);
        printer.restart(GAP + SCAN);
        printer.end_frame(20 * SCAN);
        assert_eq!(rows(&printer), 2);
        assert_eq!(printer.printout()[..32], [0xFF; 32]);
        printer.end_frame(20 * SCAN);
        assert_eq!(rows(&printer), 2);
        assert_eq!(printer.read(0, 0) & PAPER, 0);
    }

    #[test]
    fn it_keeps_only_so_much_paper() {
        let mut printer = printer();
        printer.write(0, 0);
        printer.printout = vec![0; (MAX_ROWS - 1) * BYTES_PER_ROW];
        printer.read(5 * SCAN, 0);
        assert_eq!(rows(&printer), MAX_ROWS);
        assert!(printer.is_valid(HZ));
    }

    #[test]
    fn a_state_that_makes_no_sense_is_not_valid() {
        let good = printer();
        assert!(good.is_valid(HZ));
        assert!(!good.is_valid(HZ + 1));
        let mut bad = good.clone();
        bad.dot = DOTS_PER_SCAN;
        assert!(!bad.is_valid(HZ));
        let mut bad = good.clone();
        bad.part = HZ;
        assert!(!bad.is_valid(HZ));
        let mut bad = good;
        bad.printout = vec![0; 33];
        assert!(!bad.is_valid(HZ));
    }
}
