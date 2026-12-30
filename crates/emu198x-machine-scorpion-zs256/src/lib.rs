//! Scorpion ZS-256 machine.
//!
//! Source references:
//! - `knowledge/systems/spectrum/variants.md`
//!
//! Hardware:
//! - Z80 @ 3.5 MHz (master / 4) — same crystal as the 48K
//! - Scorpion ULA — no contention, 48K-style geometry
//! - 256 KB RAM in 16 × 16 KB banks (paged via `$7FFD` + `$1FFD`)
//! - 4 × 16 KB ROMs (128 editor / 48 BASIC / Service monitor / TR-DOS overlay)
//! - General Instrument AY-3-8912 PSG
//! - Beta 128 disk interface

pub mod memory;

use emu198x_common_sinclair_zx_spectrum::SpectrumTapePlayer;
use emu198x_common_sinclair_zx_spectrum::audio::{BeeperAudio, SpeakerMixer};
use emu198x_common_sinclair_zx_spectrum::driver::SpectrumDriver;
use emu198x_common_sinclair_zx_spectrum::io_trace::{IoEvent, IoTrace};
use emu198x_common_sinclair_zx_spectrum::memory::MemoryBus;
use emu198x_common_sinclair_zx_spectrum::peripheral::Peripheral;
use emu198x_common_sinclair_zx_spectrum::snapshot::{
    Snapshot, apply_128k_bank_pages, apply_ay_registers, apply_z80_registers,
};
use emu198x_common_sinclair_zx_spectrum::tape::{StopRelease, TapeBlock, TapePlayer, TapeSpan};
use emu198x_common_sinclair_zx_spectrum::tape_recorder::TapeRecorder;
use emu198x_common_sinclair_zx_spectrum::timing::{SCREEN_HEIGHT, SCREEN_WIDTH, TIMING_SCORPION};
use emu198x_common_sinclair_zx_spectrum::ula::Ula;
use emu198x_gi_ay_3_8912::Ay3_8912;
use emu198x_peripheral_kempston_sinclair_zx_spectrum_joystick::KempstonJoystick;
use emu198x_peripheral_sinclair_zx_spectrum_beta_disk::BetaDisk;
use emu198x_scorpion_ula::ScorpionUla;
use emu198x_zilog_z80::{BusOp, BusRun, Z80};

use crate::memory::MemoryScorpion;

const AUDIO_SAMPLE_RATE: u32 = 44_100;
const AUDIO_SAMPLES_PER_FRAME: usize = 882;

/// Address lines the board decodes for the paging and AY ports: A0, A1, A2,
/// A5, A12, A14 and A15 (Scorpion yellow-board circuit, D53 with D55 on its
/// enable). The Scorpion ZS 256 Turbo user guide gives the same lines for
/// `$7FFD` and `$1FFD`, and only the full addresses for the AY.
const D53_PORT_MASK: u16 = 0xD027;
/// `$7FFD`: A0, A2, A5, A12 and A14 high, A1 and A15 low.
const PORT_7FFD: u16 = 0x7FFD & D53_PORT_MASK;
/// `$1FFD`: A0, A2, A5 and A12 high, A1, A14 and A15 low.
const PORT_1FFD: u16 = 0x1FFD & D53_PORT_MASK;
/// `$FFFD`, AY register select and read: all but A1 high.
const PORT_FFFD: u16 = 0xFFFD & D53_PORT_MASK;
/// `$BFFD`, AY data write: all but A1 and A14 high.
const PORT_BFFD: u16 = 0xBFFD & D53_PORT_MASK;

/// Address lines D55 decodes for the joystick port: A0, A1 and A2 high and A5
/// low (Scorpion yellow-board circuit).
const JOYSTICK_PORT_MASK: u16 = 0x0027;
const JOYSTICK_PORT: u16 = 0x001F & JOYSTICK_PORT_MASK;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct ScorpionZS256 {
    pub z80: Z80,
    /// Host-side capture of `IN`/`OUT` traffic, off unless a debugger
    /// turns it on. Outside the snapshot: a saved state carries the
    /// machine, not what a debugger happened to be collecting.
    #[serde(skip)]
    io_trace: IoTrace,
    pub ula: ScorpionUla,
    pub memory: MemoryScorpion,
    pub framebuffer: Vec<u8>,
    pub keyboard: [u8; 8],
    /// Kempston Interface joystick. Defaults to unattached.
    pub kempston: KempstonJoystick,
    pub tape: TapePlayer,
    /// Holds the tape input for one frame after playback stops, then
    /// releases it to low, as FUSE's `tape_stop_mic_off` does.
    tape_release: StopRelease,
    /// Captures the MIC line during a SAVE for tape write-back (mirrors the 48K
    /// class). `#[serde(default)]` keeps pre-SAVE snapshots loadable.
    #[serde(default)]
    recorder: TapeRecorder,
    pub ay: Ay3_8912,
    pub beta: BetaDisk,
    pub audio: BeeperAudio,
    pub audio_frame: Vec<f32>,

    pub(crate) hc: u32,
    speaker: SpeakerMixer,
}

impl ScorpionZS256 {
    #[must_use]
    pub fn new() -> Self {
        let cpu_hz = (TIMING_SCORPION.master_hz / u64::from(TIMING_SCORPION.cpu_divisor)) as u32;
        let ay_hz = cpu_hz / 2;
        Self {
            z80: Z80::new(),
            io_trace: IoTrace::default(),
            ula: ScorpionUla::new(),
            memory: MemoryScorpion::new(),
            framebuffer: vec![0u8; SCREEN_WIDTH * SCREEN_HEIGHT],
            keyboard: [0xFF; 8],
            kempston: KempstonJoystick::new(),
            tape: TapePlayer::new(),
            tape_release: StopRelease::new(),
            recorder: TapeRecorder::new(),
            ay: Ay3_8912::new(ay_hz, AUDIO_SAMPLE_RATE, AUDIO_SAMPLES_PER_FRAME),
            beta: BetaDisk::new(),
            audio: BeeperAudio::new(AUDIO_SAMPLE_RATE, TIMING_SCORPION.tstates_per_frame, cpu_hz),
            audio_frame: vec![0.0; AUDIO_SAMPLES_PER_FRAME],
            hc: 0,
            speaker: SpeakerMixer::default(),
        }
    }

    /// Decodes any captured tape `SAVE` signal into standard-speed blocks.
    #[must_use]
    pub fn recorded_tape_blocks(&self) -> Vec<TapeBlock> {
        self.recorder.decode()
    }

    /// Discards captured `SAVE` signal (e.g. after flushing it to a file).
    pub fn clear_tape_recording(&mut self) {
        self.recorder.clear();
    }

    #[must_use]
    pub fn model_id(&self) -> &'static str {
        "scorpion-zs256"
    }
    pub fn load_tape_blocks(&mut self, blocks: Vec<TapeBlock>) {
        self.tape.load_blocks(blocks);
    }
    pub fn load_tape_pulses(&mut self, pulses: Vec<u32>) {
        self.tape.load_pulses(pulses);
    }
    pub fn load_tape_stream(&mut self, stream: Vec<TapeSpan>) {
        self.tape.load_stream(stream);
    }
    pub fn tape_play(&mut self) {
        self.tape.play();
    }
    pub fn tape_stop(&mut self) {
        self.tape.stop();
    }
    /// Rewinds the tape to its start and stops it.
    pub fn tape_rewind(&mut self) {
        self.tape.rewind();
    }
    /// Moves the tape to the previous or next block; returns whether it moved.
    pub fn tape_seek_block(
        &mut self,
        direction: emu198x_common_sinclair_zx_spectrum::BlockSeek,
    ) -> bool {
        self.tape.seek_spectrum_block(direction)
    }

    /// Reset the CPU, paging, timing, and audio state. Keeps ROMs and RAM
    /// intact.
    pub fn reset(&mut self) {
        self.z80 = Z80::new();
        self.memory.reset_paging();
        self.beta.reset();
        self.hc = 0;
        self.speaker = SpeakerMixer::default();
    }

    /// Reattach `&'static` references that don't survive serde's
    /// `#[serde(skip)]` round-trip, and rehydrate the Z80 walker
    /// sequence. Call once after restoring a postcard snapshot — the
    /// runtime wires this through `after_restore`. The Scorpion shares
    /// 48K timing, so the reattach is a structural mirror, but it keeps
    /// every variant on the same explicit-reattach contract.
    pub fn restore_volatile_refs(&mut self) {
        self.z80.rehydrate_walker_sequence();
        self.ula.reattach_config();
    }

    /// Apply a parsed `.z80` snapshot. Scorpion uses 128K-style page-to-bank
    /// routing; only the first 8 banks are addressable through a snapshot.
    pub fn apply_snapshot(&mut self, snap: &Snapshot) {
        apply_z80_registers(&mut self.z80, snap);
        self.ula.write_fe(snap.border);
        apply_128k_bank_pages(snap, &mut self.memory);
        self.memory.write_7ffd(snap.port_7ffd);
        apply_ay_registers(snap, &mut self.ay);
    }
    pub fn run_frame(&mut self) {
        <Self as SpectrumDriver>::run_frame(self);
    }
    pub fn advance_halfcycles(&mut self, halfcycles: u32) {
        <Self as SpectrumDriver>::advance_halfcycles(self, halfcycles);
    }
    pub fn advance_tstates(&mut self, tstates: u32) {
        <Self as SpectrumDriver>::advance_tstates(self, tstates);
    }

    fn handle_bus(&mut self) {
        if let Some(op) = self.z80.bus_request() {
            self.serve(op);
        }
    }

    fn serve(&mut self, op: BusOp) {
        // Z80 strobes remain asserted across several half-cycles. Collapse
        // them to one host transaction so stateful Beta-disk reads advance
        // once per IN rather than once per asserted phase.
        match op {
            BusOp::MemRead => {
                if self.z80.m1 {
                    self.notify_beta_of_fetch(self.z80.addr);
                }
                if self.trdos_rom_visible(self.z80.addr) {
                    self.z80.data_in = self.memory.read_trdos_rom(self.z80.addr);
                } else {
                    self.z80.data_in = self.memory.read(self.z80.addr);
                }
            }
            BusOp::MemWrite => {
                self.settle_before_write(self.z80.addr);
                self.memory.write(self.z80.addr, self.z80.data);
            }
            BusOp::IoRead => self.z80.data_in = self.io_read(self.z80.addr),
            BusOp::IoWrite => self.io_write(self.z80.addr, self.z80.data),
            BusOp::IntAck => self.z80.data_in = 0xFF,
        }
    }

    /// Tells the Beta interface about the opcode fetches that can switch
    /// TR-DOS (Scorpion yellow-board circuit).
    ///
    /// - In: D64 and D66.3 set the flip-flop D59.1 for a fetch at
    ///   `$3D00`-`$3DFF`, only with `$7FFD` bit 4 set and the ROM enabled. The
    ///   set input acts at once, so that opcode already comes from TR-DOS.
    /// - Out: a fetch from RAM starts the wait flip-flop D9.1, which clocks
    ///   D59.1 clear. That is any fetch at `$4000` or above, and any below it
    ///   while `$1FFD` bit 0 maps RAM page 0 there.
    ///
    /// The drawing labels D59.1 as a second "D58.1", and swaps the output names
    /// on D59.2. The pin numbers give the behaviour above.
    fn notify_beta_of_fetch(&mut self, addr: u16) {
        if addr < 0x4000 && self.memory.ram_at_zero() {
            // The Beta interface only knows `$4000` and above as RAM.
            self.beta.trdos_paged = false;
        } else if addr >= 0x4000 || self.memory.trdos_entry_enabled() {
            self.beta.on_m1(addr);
        }
    }

    /// Whether a read comes from the ROM page TR-DOS selects. `$1FFD` bit 0
    /// turns every ROM page off, that one included, and leaves RAM page 0
    /// there (Scorpion yellow-board circuit, D66.2 and D12.1).
    fn trdos_rom_visible(&self, addr: u16) -> bool {
        self.beta.trdos_paged && addr < 0x4000 && !self.memory.ram_at_zero()
    }

    /// Reads the joystick port, whose eight bits come from D36 and D37
    /// (Scorpion yellow-board circuit).
    ///
    /// - Bits 0-4: the joystick contacts. Resistors pull them low, so they
    ///   read 0 with no joystick attached.
    /// - Bit 5: D36 pin 6, which is unconnected. An open input on this TTL
    ///   family reads high, so it is modelled as 1.
    /// - Bits 6 and 7: the disk controller's DRQ and INTRQ.
    fn read_joystick_port(&mut self) -> u8 {
        let contacts = if self.kempston.attached {
            self.kempston.state & 0x1F
        } else {
            0
        };
        // The Beta's port $FF carries the same two signals in the same bits,
        // and reading it has no side effects.
        let disk_signals = self.beta.read(0x00FF) & 0xC0;
        contacts | 0x20 | disk_signals
    }

    fn io_read(&mut self, port: u16) -> u8 {
        let value = self.io_read_untraced(port);
        let pc = self.z80.regs.pc;
        self.io_trace.record(pc, port, value, false);
        value
    }

    fn io_read_untraced(&mut self, port: u16) -> u8 {
        if self.beta.claims_port(port) {
            return self.beta.read(port);
        }
        // D32.3 turns this decode off while TR-DOS is switched in. The chips
        // are on the board, so they answer with or without a joystick.
        if !self.beta.trdos_paged && port & JOYSTICK_PORT_MASK == JOYSTICK_PORT {
            return self.read_joystick_port();
        }
        if port & 0x0001 == 0 {
            let mut val = self.ula.read_fe(port, &self.keyboard);
            if self.tape.is_playing() || self.tape_release.pending() {
                val = (val & !0x40) | if self.tape.ear_level() { 0x40 } else { 0x00 };
            }
            val
        } else if port & D53_PORT_MASK == PORT_FFFD {
            // D53 leaves the output for reading $BFFD unconnected.
            self.ay.read_data()
        } else {
            0xFF
        }
    }

    fn io_write(&mut self, port: u16, data: u8) {
        let pc = self.z80.regs.pc;
        self.io_trace.record(pc, port, data, true);
        self.io_write_untraced(port, data);
    }

    fn io_write_untraced(&mut self, port: u16, data: u8) {
        if self.beta.claims_port(port) {
            self.beta.write(port, data);
            return;
        }
        if port & 0x0001 == 0 {
            if data & 0x07 != self.ula.border_color() {
                self.settle();
            }
            self.ula.write_fe(data);
            let beeper = data & 0x10 != 0;
            if beeper != self.speaker.beeper {
                self.speaker.beeper = beeper;
                let tstate = emu198x_common_sinclair_zx_spectrum::timing::FramePosition::new(
                    self.hc,
                    &TIMING_SCORPION,
                )
                .tstate(&TIMING_SCORPION);
                self.audio.set_level(tstate, self.speaker.level());
            }
            // MIC (bit 3) carries the tape SAVE signal.
            self.recorder.set_mic_level(data & 0x08 != 0);
        }
        // All four have A1 low, so they stay reachable while TR-DOS is
        // switched in (D32.3 on the yellow-board circuit).
        match port & D53_PORT_MASK {
            PORT_7FFD => {
                // Bit 3 chooses which screen the ULA fetches.
                self.settle();
                self.memory.write_7ffd(data);
            }
            PORT_1FFD => self.memory.write_1ffd(data),
            PORT_FFFD => self.ay.select_register(data),
            PORT_BFFD => self.ay.write_data(data),
            _ => {}
        }
    }
    pub fn audio_frame(&self) -> &[f32] {
        &self.audio_frame
    }

    /// Current host-side speaker audio controls.
    #[must_use]
    pub fn audio_controls(&self) -> emu198x_common_sinclair_zx_spectrum::audio::AudioControls {
        self.audio.audio_controls()
    }

    /// Replaces the host-side speaker audio controls wholesale.
    pub fn set_audio_controls(
        &mut self,
        controls: emu198x_common_sinclair_zx_spectrum::audio::AudioControls,
    ) {
        self.audio.set_audio_controls(controls);
    }

    /// Enables or disables one host-side audio channel.
    pub fn set_audio_channel_enabled(
        &mut self,
        channel: emu198x_common_sinclair_zx_spectrum::audio::SpeakerChannel,
        enabled: bool,
    ) {
        self.audio.set_audio_channel_enabled(channel, enabled);
    }

    /// Sets the host-side gain for one audio channel.
    pub fn set_audio_channel_gain(
        &mut self,
        channel: emu198x_common_sinclair_zx_spectrum::audio::SpeakerChannel,
        gain: f32,
    ) {
        self.audio.set_audio_channel_gain(channel, gain);
    }

    /// Start, or restart, capturing `IN`/`OUT` traffic.
    pub fn start_io_trace(&mut self) {
        self.io_trace.start();
    }

    /// Stop capturing and take the events collected since
    /// [`start_io_trace`](Self::start_io_trace).
    pub fn take_io_trace(&mut self) -> Vec<IoEvent> {
        self.io_trace.take()
    }

    /// Bus-level port read.
    pub fn port_read(&mut self, port: u16) -> u8 {
        self.io_read(port)
    }

    /// Bus-level port write.
    pub fn port_write(&mut self, port: u16, value: u8) {
        self.io_write(port, value);
    }
}

impl Default for ScorpionZS256 {
    fn default() -> Self {
        Self::new()
    }
}

impl SpectrumDriver for ScorpionZS256 {
    fn frame_timing(&self) -> &emu198x_common_sinclair_zx_spectrum::timing::FrameTiming {
        &TIMING_SCORPION
    }
    #[inline(always)]
    fn hc(&self) -> u32 {
        self.hc
    }
    #[inline(always)]
    fn hc_mut(&mut self) -> &mut u32 {
        &mut self.hc
    }
    /// Scorpion has no memory contention.
    #[inline(always)]
    fn contended(&self) -> bool {
        false
    }

    #[inline(always)]
    fn tick_ula(&mut self) {
        self.ula.tick_owing(
            &self.memory,
            self.z80.addr,
            self.z80.mreq,
            self.z80.iorq,
            self.z80.rfsh,
            &mut self.framebuffer,
        );
    }

    #[inline(always)]
    fn tick_cpu_and_bus(&mut self) {
        self.z80.tick();
        self.handle_bus();
    }

    #[inline(always)]
    fn feed_irq(&mut self) {
        self.z80.irq = self.ula.interrupt_active();
    }

    #[inline(always)]
    fn free_run(&self) -> (u32, bool) {
        let ear = self.tape_release.input_level(&self.tape);
        if self.z80.iorq
            || self.tape.is_playing()
            || self.tape_release.pending()
            || ear != self.speaker.ear
        {
            return (0, false);
        }
        (self.ula.free_half_cycles(), false)
    }

    #[inline(always)]
    fn run_cpu(&mut self, half_cycles: u32, _contended: bool) -> BusRun {
        self.z80.irq = self.ula.interrupt_active();
        self.z80.run_to_bus_or(half_cycles, |_| false)
    }

    #[inline(always)]
    fn serve_bus(&mut self, op: BusOp) {
        self.serve(op);
    }

    #[inline(always)]
    fn pass_ula(&mut self, run: BusRun) {
        self.ula.pass(run.half_cycles, run.iorq_before);
    }

    #[inline(always)]
    fn pass_tstates(&mut self, tstates: u32, end: u32) {
        for _ in 0..tstates {
            self.beta.tick_tstate();
        }
        // The first T-state after a tape stops starts its release.
        let release_after = TIMING_SCORPION.tstates_per_frame;
        self.tape_release.advance(&mut self.tape, 1, release_after);
        self.tape_release
            .advance(&mut self.tape, tstates - 1, release_after);
        self.recorder.advance(tstates);
        // The AY's clock is every other T-state, the even ones.
        self.ay.run(end.div_ceil(2) - (end - tstates).div_ceil(2));
    }

    #[inline(always)]
    fn on_tstate(&mut self, position: emu198x_common_sinclair_zx_spectrum::timing::FramePosition) {
        self.beta.tick_tstate();
        let release_after = TIMING_SCORPION.tstates_per_frame;
        self.tape_release.advance(&mut self.tape, 1, release_after);
        self.recorder.advance(1);
        if position.halfcycles() % 8 == 2 {
            self.ay.tick();
        }
        let ear = self.tape_release.input_level(&self.tape);
        if ear != self.speaker.ear {
            self.speaker.ear = ear;
            let tstate = position.tstate(&TIMING_SCORPION);
            self.audio.set_level(tstate, self.speaker.level());
        }
    }

    #[inline(always)]
    fn settle(&mut self) {
        self.ula.settle(&self.memory, &mut self.framebuffer);
    }

    #[inline(always)]
    fn end_frame_ula(&mut self) {
        self.ula.end_frame();
    }

    #[inline(always)]
    fn on_end_frame(&mut self) {
        self.audio.end_frame(&mut self.audio_frame);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #1633: a tape that ends with its input high must not leave the
    /// speaker's EAR input, or port `$FE` bit 6, latched there. FUSE's
    /// `tape_stop_mic_off` releases it one frame after the tape stops.
    #[test]
    fn tape_input_is_released_one_frame_after_the_tape_stops() {
        let idle_fe = ScorpionZS256::new().port_read(0x00FE) & 0x40;
        let mut m = ScorpionZS256::new();
        let frame = TIMING_SCORPION.tstates_per_frame;
        m.load_tape_pulses(vec![1_000]);
        m.tape_play();
        m.advance_tstates(1_010);
        assert!(
            m.speaker.ear,
            "the single pulse drained the tape and left the input high"
        );
        let held_fe = m.port_read(0x00FE) & 0x40;

        m.advance_tstates(frame - 20);
        assert!(
            m.speaker.ear,
            "the input is held for a frame after the stop"
        );
        assert_eq!(
            m.port_read(0x00FE) & 0x40,
            held_fe,
            "and so is port $FE bit 6"
        );

        m.advance_tstates(20);
        assert!(!m.speaker.ear, "one frame after the stop it is released");
        assert_eq!(
            m.port_read(0x00FE) & 0x40,
            idle_fe,
            "and port $FE bit 6 reads as it does with no tape"
        );
    }

    /// #1637: port `$FE` bit 6 reads the tape input as it is, 1 while the
    /// input is high and 0 while it is low, as the 48K's ULA does (Smith
    /// ch. 20 p. 222). Checked with the MIC bit both ways and the speaker
    /// bit clear, as the ROM loader writes them.
    #[test]
    fn port_fe_bit_6_follows_the_tape_input() {
        macro_rules! check_tape {
            ($make:expr) => {
                for written in [0x00, 0x08] {
                    let mut m = $make;
                    m.port_write(0x00FE, written);
                    m.load_tape_pulses(vec![1_000, 1_000_000]);
                    m.tape_play();
                    m.advance_tstates(500);
                    assert_eq!(
                        m.port_read(0x00FE) & 0x40,
                        0x00,
                        "{}, wrote {written:#04x}: the tape is low, so is bit 6",
                        stringify!($make)
                    );
                    m.advance_tstates(1_000);
                    assert_eq!(
                        m.port_read(0x00FE) & 0x40,
                        0x40,
                        "{}, wrote {written:#04x}: the tape is high, so is bit 6",
                        stringify!($make)
                    );
                }
            };
        }
        check_tape!(ScorpionZS256::new());
    }

    /// #1637: with no tape signal, bit 6 reads back the last speaker bit
    /// written, as on an Issue 3 48K. FUSE and ZEsarUX both do this; no
    /// primary source for the Scorpion's tape input is held. A tape that
    /// is loaded but not playing reads the same.
    #[test]
    fn port_fe_bit_6_with_no_tape_signal() {
        // (written to `$FE`, bit 6 read back)
        const IDLE: [(u8, u8); 4] = [(0x00, 0x00), (0x08, 0x00), (0x10, 0x40), (0x18, 0x40)];
        macro_rules! check_idle {
            ($make:expr) => {
                for (written, expected) in IDLE {
                    let mut m = $make;
                    m.port_write(0x00FE, written);
                    assert_eq!(
                        m.port_read(0x00FE) & 0x40,
                        expected,
                        "{}, no tape, wrote {written:#04x}",
                        stringify!($make)
                    );
                    m.load_tape_pulses(vec![1_000]);
                    m.advance_tstates(2_000);
                    assert_eq!(
                        m.port_read(0x00FE) & 0x40,
                        expected,
                        "{}, stopped tape, wrote {written:#04x}",
                        stringify!($make)
                    );
                }
            };
        }
        check_idle!(ScorpionZS256::new());
    }

    #[test]
    fn defaults_are_sane() {
        let m = ScorpionZS256::new();
        assert_eq!(m.model_id(), "scorpion-zs256");
        assert_eq!(m.framebuffer.len(), SCREEN_WIDTH * SCREEN_HEIGHT);
    }

    #[test]
    fn run_frame_returns_to_origin() {
        let mut m = ScorpionZS256::new();
        m.run_frame();
        assert_eq!(m.hc, 0);
    }

    #[test]
    fn held_io_read_advances_beta_disk_once() {
        let mut m = ScorpionZS256::new();
        let mut disk = vec![0; 80 * 2 * 16 * 256];
        disk[..3].copy_from_slice(&[0xAB, 0xCD, 0xEF]);
        m.beta.insert_disk(0, disk);
        m.beta.trdos_paged = true;
        m.beta.write(0x5F, 1);
        m.beta.write(0x1F, 0x80);

        m.z80.addr = 0x007F;
        m.z80.iorq = true;
        m.z80.rd = true;
        m.z80.m1 = false;
        m.handle_bus();
        assert_eq!(m.z80.data_in, 0xAB);

        m.handle_bus();
        m.handle_bus();
        assert_eq!(m.z80.data_in, 0xAB);

        m.z80.iorq = false;
        m.z80.rd = false;
        m.handle_bus();
        m.z80.iorq = true;
        m.z80.rd = true;
        m.handle_bus();
        assert_eq!(m.z80.data_in, 0xCD);
    }

    #[test]
    fn port_1ffd_write_does_not_reach_7ffd() {
        let mut m = ScorpionZS256::new();
        m.port_write(0x1FFD, 0x12);
        // $1FFD = $12 selects ROM 2 and the high bank bit; $7FFD stays 0.
        assert_eq!(m.memory.current_rom(), 2);
        assert_eq!(m.memory.current_bank(), 8);
        assert_eq!(m.memory.screen_bank(), 5);

        m.port_write(0x7FFD, 0x13);
        assert_eq!(m.memory.current_bank(), 11);
    }

    fn fetch_m1(m: &mut ScorpionZS256, addr: u16) -> u8 {
        m.z80.addr = addr;
        m.z80.mreq = true;
        m.z80.rd = true;
        m.z80.m1 = true;
        m.handle_bus();
        m.z80.mreq = false;
        m.z80.rd = false;
        m.z80.m1 = false;
        m.handle_bus();
        m.z80.data_in
    }

    fn read_mem(m: &mut ScorpionZS256, addr: u16) -> u8 {
        m.z80.addr = addr;
        m.z80.mreq = true;
        m.z80.rd = true;
        m.handle_bus();
        m.z80.mreq = false;
        m.z80.rd = false;
        m.handle_bus();
        m.z80.data_in
    }

    fn write_mem(m: &mut ScorpionZS256, addr: u16, value: u8) {
        m.z80.addr = addr;
        m.z80.data = value;
        m.z80.mreq = true;
        m.z80.wr = true;
        m.handle_bus();
        m.z80.mreq = false;
        m.z80.wr = false;
        m.handle_bus();
    }

    #[test]
    fn beta_trap_pages_rom_3_only_outside_rom_0() {
        let mut m = ScorpionZS256::new();
        let roms: [Vec<u8>; 4] = std::array::from_fn(|i| vec![0x10 * i as u8 + 1; 16384]);
        m.memory.load_roms(&roms[0], &roms[1], &roms[2], &roms[3]);

        // ROM 0 (128 Editor): $3D00 is ordinary code, no trap.
        assert_eq!(fetch_m1(&mut m, 0x3D00), 0x01);
        assert!(!m.beta.trdos_paged);

        // ROM 1 (48 BASIC): the trap pages TR-DOS from ROM 3.
        m.port_write(0x7FFD, 0x10);
        assert_eq!(fetch_m1(&mut m, 0x3D00), 0x31);
        assert!(m.beta.trdos_paged);

        // It is ROM, so writes below $4000 land nowhere.
        write_mem(&mut m, 0x0100, 0xAA);
        assert_eq!(fetch_m1(&mut m, 0x0100), 0x31);
        assert!(m.beta.trdos_paged);

        // Leaving ROM space unpages it, exposing 48 BASIC again.
        fetch_m1(&mut m, 0x8000);
        assert!(!m.beta.trdos_paged);
        assert_eq!(fetch_m1(&mut m, 0x0100), 0x11);
    }

    /// D66.2 turns every ROM page off while `$1FFD` bit 0 is set, so RAM page
    /// 0 shows through TR-DOS too (Scorpion yellow-board circuit).
    #[test]
    fn ram_at_zero_shows_through_trdos() {
        let mut m = ScorpionZS256::new();
        let rom = vec![0x31; 16384];
        m.memory.load_roms(&rom, &rom, &rom, &rom);
        m.port_write(0x7FFD, 0x10);
        fetch_m1(&mut m, 0x3D00);
        m.port_write(0x1FFD, 0x01);

        write_mem(&mut m, 0x0100, 0xAA);
        assert_eq!(read_mem(&mut m, 0x0100), 0xAA);
        assert!(m.beta.trdos_paged, "data accesses leave TR-DOS in");
        m.port_write(0x1FFD, 0x00);
        assert_eq!(read_mem(&mut m, 0x0100), 0x31, "its ROM returns");

        // An opcode fetch there is a fetch from RAM and switches it out, even
        // at the address that would switch it in from ROM.
        for addr in [0x0100, 0x3D00] {
            m.beta.trdos_paged = true;
            m.port_write(0x1FFD, 0x01);
            assert_eq!(fetch_m1(&mut m, addr), m.memory.read(addr));
            assert!(!m.beta.trdos_paged, "{addr:#06x}");
        }
    }

    #[test]
    fn reset_clears_the_paging_and_its_lock_but_not_ram() {
        let mut m = ScorpionZS256::new();
        m.port_write(0x1FFD, 0x11);
        m.port_write(0x7FFD, 0x3B);
        write_mem(&mut m, 0x0000, 0x5A);
        write_mem(&mut m, 0xC000, 0xA5);

        m.reset();
        assert_eq!(m.memory.current_bank(), 0);
        assert_eq!(m.memory.current_rom(), 0);
        assert_eq!(m.memory.screen_bank(), 5);
        assert!(!m.memory.ram_at_zero());

        // The lock has gone too, and both RAM pages kept their bytes.
        assert_eq!(m.memory.read(0xC000), 0x5A, "page 0");
        m.port_write(0x7FFD, 0x03);
        m.port_write(0x1FFD, 0x10);
        assert_eq!(m.memory.read(0xC000), 0xA5, "page 11");
    }

    /// A machine with AY register 0 holding `$12` and register 1 `$05`, and
    /// register 0 selected.
    fn with_ay_registers() -> ScorpionZS256 {
        let mut m = ScorpionZS256::new();
        for (register, value) in [(1, 0x05), (0, 0x12)] {
            m.port_write(0xFFFD, register);
            m.port_write(0xBFFD, value);
        }
        m
    }

    #[test]
    fn ay_ports_decode_the_lines_d53_and_d55_see() {
        const DECODED: [u32; 7] = [0, 1, 2, 5, 12, 14, 15];
        for line in 0..16 {
            let decoded = DECODED.contains(&line);
            let flip = 1u16 << line;

            let mut m = with_ay_registers();
            let expected = if decoded { 0xFF } else { 0x12 };
            if line != 0 {
                // With A0 low this is a ULA read instead.
                assert_eq!(m.port_read(0xFFFD ^ flip), expected, "read, A{line}");
            }

            m.port_write(0xFFFD ^ flip, 1);
            // Flipping A14 makes that a write of 1 to register 0.
            let expected = match (line, decoded) {
                (14, _) => 0x01,
                (_, true) => 0x12,
                (_, false) => 0x05,
            };
            assert_eq!(m.port_read(0xFFFD), expected, "select, A{line}");

            let mut m = with_ay_registers();
            m.port_write(0xBFFD ^ flip, 1);
            // Flipping A14 makes that a selection of register 1.
            let expected = match (line, decoded) {
                (14, _) => 0x05,
                (_, true) => 0x12,
                (_, false) => 0x01,
            };
            assert_eq!(m.port_read(0xFFFD), expected, "write, A{line}");
        }
    }

    #[test]
    fn ay_ports_stay_reachable_in_trdos() {
        let mut m = with_ay_registers();
        m.beta.trdos_paged = true;
        assert_eq!(m.port_read(0xFFFD), 0x12);
        m.port_write(0xFFFD, 1);
        m.port_write(0xBFFD, 0x07);
        assert_eq!(m.port_read(0xFFFD), 0x07);
    }

    /// Every line in the guide's masks matters, and no other line does.
    #[test]
    fn paging_ports_decode_the_guides_address_lines() {
        const DECODED: [u32; 7] = [0, 1, 2, 5, 12, 14, 15];
        // Writing 1 selects RAM page 1 through $7FFD, or RAM at zero
        // through $1FFD.
        let selected = |port: u16| {
            let mut m = ScorpionZS256::new();
            m.port_write(port, 0x01);
            (m.memory.current_bank() == 1, m.memory.ram_at_zero())
        };
        assert_eq!(selected(0x7FFD), (true, false));
        assert_eq!(selected(0x1FFD), (false, true));
        for line in 0..16 {
            let decoded = DECODED.contains(&line);
            let flip = 1u16 << line;
            // Flipping A14 turns one port into the other.
            let expected_7ffd = if line == 14 {
                (false, true)
            } else {
                (!decoded, false)
            };
            let expected_1ffd = if line == 14 {
                (true, false)
            } else {
                (false, !decoded)
            };
            assert_eq!(selected(0x7FFD ^ flip), expected_7ffd, "$7FFD, A{line}");
            assert_eq!(selected(0x1FFD ^ flip), expected_1ffd, "$1FFD, A{line}");
        }
    }

    #[test]
    fn paging_ports_stay_reachable_in_trdos() {
        let mut m = ScorpionZS256::new();
        m.beta.trdos_paged = true;
        m.port_write(0x7FFD, 0x03);
        m.port_write(0x1FFD, 0x10);
        assert_eq!(m.memory.current_bank(), 11);
    }

    #[test]
    fn reading_the_paging_ports_does_not_write_them() {
        let mut m = ScorpionZS256::new();
        m.port_write(0x7FFD, 0x03);
        m.port_write(0x1FFD, 0x10);
        m.port_read(0x7FFD);
        m.port_read(0x1FFD);
        assert_eq!(m.memory.current_bank(), 11);
    }

    #[test]
    fn trdos_entry_depends_on_both_latches() {
        // ($7FFD, $1FFD, switched in by a fetch at $3D00)
        const CASES: [(u8, u8, bool); 6] = [
            (0x00, 0x00, false),
            (0x10, 0x00, true),
            (0x00, 0x02, false),
            // D64 sees bit 4 even while the monitor ROM is selected.
            (0x10, 0x02, true),
            // RAM at zero disables the ROM and the trap with it.
            (0x10, 0x01, false),
            (0x10, 0x03, false),
        ];
        for (p7ffd, p1ffd, expected) in CASES {
            let mut m = ScorpionZS256::new();
            m.port_write(0x7FFD, p7ffd);
            m.port_write(0x1FFD, p1ffd);
            fetch_m1(&mut m, 0x3D00);
            assert_eq!(
                m.beta.trdos_paged, expected,
                "$7FFD={p7ffd:#04x} $1FFD={p1ffd:#04x}"
            );
        }
    }

    #[test]
    fn trdos_entry_covers_3d00_to_3dff_only() {
        for (addr, expected) in [
            (0x3CFF, false),
            (0x3D00, true),
            (0x3DFF, true),
            (0x3E00, false),
            (0x3F00, false),
            (0x7D00, false),
        ] {
            let mut m = ScorpionZS256::new();
            m.port_write(0x7FFD, 0x10);
            fetch_m1(&mut m, addr);
            assert_eq!(m.beta.trdos_paged, expected, "{addr:#06x}");
        }
    }

    #[test]
    fn only_opcode_fetches_switch_trdos() {
        let mut m = ScorpionZS256::new();
        m.port_write(0x7FFD, 0x10);
        read_mem(&mut m, 0x3D00);
        assert!(!m.beta.trdos_paged);

        fetch_m1(&mut m, 0x3D00);
        read_mem(&mut m, 0x8000);
        assert!(m.beta.trdos_paged, "reading data from RAM leaves it in");

        // Fetches elsewhere in ROM leave it in; one from RAM takes it out,
        // whichever BASIC ROM is selected by then.
        fetch_m1(&mut m, 0x0000);
        assert!(m.beta.trdos_paged);
        m.port_write(0x7FFD, 0x00);
        fetch_m1(&mut m, 0x4000);
        assert!(!m.beta.trdos_paged);
    }

    #[test]
    fn joystick_port_carries_the_contacts_and_an_open_bit_5() {
        let mut m = ScorpionZS256::new();
        assert_eq!(m.port_read(0x001F), 0x20, "no joystick");
        m.kempston = KempstonJoystick::attached();
        assert_eq!(m.port_read(0x001F), 0x20, "joystick at rest");
        for bit in 0..5 {
            m.kempston.state = 1 << bit;
            assert_eq!(m.port_read(0x001F), 0x20 | 1 << bit);
        }
    }

    #[test]
    fn joystick_port_decodes_a0_a1_a2_and_a5() {
        for line in 0..16 {
            let mut m = ScorpionZS256::new();
            m.kempston = KempstonJoystick::attached();
            m.kempston.state = 0x15;
            let answers = m.port_read(0x001F ^ (1 << line)) == 0x35;
            assert_eq!(answers, ![0, 1, 2, 5].contains(&line), "A{line}");
        }
    }

    #[test]
    fn joystick_port_carries_drq_and_intrq() {
        let mut m = ScorpionZS256::new();
        m.beta.insert_disk(0, vec![0; 80 * 2 * 16 * 256]);
        m.beta.trdos_paged = true;
        m.beta.write(0x5F, 1);
        m.beta.write(0x1F, 0x80);

        // A sector read is waiting for its first byte to be taken.
        m.beta.trdos_paged = false;
        assert_eq!(m.port_read(0x001F), 0x60, "DRQ");
        assert_eq!(m.port_read(0x001F), 0x60, "reading it clears nothing");

        // Once all 256 bytes are taken the command ends.
        for _ in 0..256 {
            m.beta.read(0x7F);
        }
        assert_eq!(m.port_read(0x001F), 0xA0, "INTRQ");
    }

    #[test]
    fn trdos_hides_the_joystick_port() {
        let mut m = ScorpionZS256::new();
        m.kempston = KempstonJoystick::attached();
        m.kempston.state = 0x1F;
        m.beta.trdos_paged = true;
        // $1F is now the controller's status register.
        let status = m.beta.read(0x1F);
        assert_eq!(m.port_read(0x001F), status);
    }

    #[test]
    fn audio_controls_passthrough_round_trips() {
        use emu198x_common_sinclair_zx_spectrum::audio::SpeakerChannel;
        let mut m = ScorpionZS256::new();
        let initial = m.audio_controls();
        assert!(initial.channel(SpeakerChannel::Speaker).enabled());

        m.set_audio_channel_enabled(SpeakerChannel::Speaker, false);
        m.set_audio_channel_gain(SpeakerChannel::Speaker, 0.25);
        let after = m.audio_controls();
        assert!(!after.channel(SpeakerChannel::Speaker).enabled());
        assert!((after.channel(SpeakerChannel::Speaker).gain() - 0.25).abs() < f32::EPSILON);

        m.set_audio_controls(initial);
        assert!(
            m.audio_controls()
                .channel(SpeakerChannel::Speaker)
                .enabled()
        );
    }
}
