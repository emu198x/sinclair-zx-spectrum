//! The ULAs may leave drawing owed while the CPU runs, and over a frame the CPU
//! may run ahead of everything else. Nothing a program does may show the
//! difference, so each machine is raced against itself run one half-cycle at a
//! time, which settles the drawing after every step.
//!
//! The programs are random. They write the screen, border and sound chip,
//! switch screens, read the floating bus and take interrupts, and some refresh
//! from screen memory to provoke snow. Half run from memory the ULA contends
//! for, and half from memory it does not, where the CPU gets furthest ahead.
//! Some have a tape running out under them, and they all start and command the
//! disk controller of a machine that has one.

use emu198x_common_sinclair_zx_spectrum::driver::SpectrumDriver;
use emu198x_common_sinclair_zx_spectrum::snapshot::{Snapshot, SnapshotModel};
use emu198x_runtime_sinclair_zx_spectrum::{
    Pentagon128Runtime, ScorpionZS256Runtime, Spectrum128kRuntime, SpectrumIssue1Ram16kRuntime,
    SpectrumIssue2Ram48kRuntime, SpectrumIssue3Ram48kRuntime, SpectrumIssue6ARam16kRuntime,
    SpectrumMachine, SpectrumPlus2ARuntime, SpectrumPlus2Runtime, SpectrumPlus3Runtime,
    SpectrumRuntime, TimexTC2048Runtime, TimexTC2068Runtime, TimexTS2068Runtime,
};
use emu198x_shell::{
    ControlCommand, MachineCore, MediaImage, MediaKind, MediaSet, MediaTransportAction,
    MediaTransportCommand,
};

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 20) % u64::from(n)) as u32
    }
    fn byte(&mut self) -> u8 {
        self.below(256) as u8
    }
    fn screen(&mut self) -> [u8; 2] {
        (0x4000 + self.below(0x1B00) as u16).to_le_bytes()
    }
}

/// Where a program lives. Its handler and vectors sit at the same offsets.
#[derive(Clone, Copy)]
struct Place {
    code: u16,
    handler: u16,
    vectors: u16,
    stack: u16,
}

/// Where the 16K machine has RAM the ULA never displays.
const CONTENDED: Place = Place {
    code: 0x6000,
    handler: 0x7D7D,
    vectors: 0x7E00,
    stack: 0x7D00,
};
/// Bank 2 on the paged machines, whatever a program does to the other banks.
const UNCONTENDED: Place = Place {
    code: 0xA000,
    handler: 0xBDBD,
    vectors: 0xBE00,
    stack: 0xBD00,
};

/// A loop of random fragments, and an interrupt handler that also draws.
fn program(rng: &mut Rng, snow: bool, place: Place) -> Vec<u8> {
    let [code_lo, code_hi] = place.code.to_le_bytes();
    let [stack_lo, stack_hi] = place.stack.to_le_bytes();
    let high = place.code >= 0x8000;
    let mut code = Vec::new();
    while code.len() < 700 {
        let [lo, hi] = rng.screen();
        match rng.below(25) {
            // LD A,n : OUT ($FE),A
            0 | 1 => code.extend([0x3E, rng.byte(), 0xD3, 0xFE]),
            // LD HL,screen : LD (HL),n
            2 | 3 => code.extend([0x21, lo, hi, 0x36, rng.byte()]),
            // LD BC,$7FFD : LD A,n : OUT (C),A, never locking the port
            4 => code.extend([0x01, 0xFD, 0x7F, 0x3E, rng.byte() & 0x1F, 0xED, 0x79]),
            // LD A,n : LD ($C000+n),A, which may be a displayed bank
            5 => code.extend([0x3E, rng.byte(), 0x32, lo, hi | 0x80]),
            // IN A,($FF) : LD (screen),A
            6 | 7 => code.extend([0xDB, 0xFF, 0x32, lo, hi]),
            // LD HL,CODE : LD DE,screen : LD BC,n : LDIR
            8 => code.extend([
                0x21,
                code_lo,
                code_hi,
                0x11,
                lo,
                hi.min(0x59),
                0x01,
                1 + rng.byte() % 40,
                0,
                0xED,
                0xB0,
            ]),
            // LD B,n : DJNZ $
            9 | 10 => code.extend([0x06, 1 + rng.byte() % 60, 0x10, 0xFE]),
            // LD SP,screen : PUSH HL : LD SP,safe
            11 => code.extend([0x31, lo, hi.max(0x41), 0xE5, 0x31, stack_lo, stack_hi]),
            // LD A,n : LD I,A. IM 2 needs its own I.
            12 if snow => code.extend([0x3E, rng.byte(), 0xED, 0x47]),
            13 if !snow => code.push(0x76), // HALT
            // LD A,($8000+n) : LD (screen),A. The 16K machine has nothing there.
            14 => code.extend([0x3A, rng.byte(), 0x80 | rng.byte(), 0x32, lo, hi]),
            // LD BC,$1FFD : LD A,n : OUT (C),A, choosing between the normal map
            // and the all-RAM one that keeps bank 5 where this code runs, and
            // starting and stopping the disk motor.
            15 => code.extend([0x01, 0xFD, 0x1F, 0x3E, rng.byte() & 9, 0xED, 0x79]),
            16 if !high => code.extend([0x01, 0xFD, 0x1F, 0x3E, 3, 0xED, 0x79]),
            // LD BC,$FFFD : LD A,n : OUT (C),A : LD B,$BF : LD A,n : OUT (C),A
            17 => code.extend([
                0x01,
                0xFD,
                0xFF,
                0x3E,
                rng.byte() % 14,
                0xED,
                0x79,
                0x06,
                0xBF,
                0x3E,
                rng.byte(),
                0xED,
                0x79,
            ]),
            // ADD HL,DE : EX (SP),HL : INC (IX+n) : IN A,($FE)
            18 => code.extend([0x19, 0xE3, 0xDD, 0x34, rng.byte(), 0xDB, 0xFE]),
            // LD A,n : OUT ($FF),A, a Timex screen mode
            20 => code.extend([0x3E, rng.byte() & 0x3F, 0xD3, 0xFF]),
            // LD BC,$3FFD : LD A,command : OUT (C),A, with a drive to follow one
            // that wants it: sense interrupt, sense drive, recalibrate.
            21 => {
                code.extend([0x01, 0xFD, 0x3F, 0x3E, 0x08, 0xED, 0x79]);
                let command = [0x04, 0x07][rng.below(2) as usize];
                code.extend([0x3E, command, 0xED, 0x79, 0xAF, 0xED, 0x79]);
            }
            // LD BC,$2FFD or $3FFD : IN A,(C) : LD (screen),A
            22 => {
                let port = [0x2F, 0x3F][rng.below(2) as usize];
                code.extend([0x01, 0xFD, port, 0xED, 0x78, 0x32, lo, hi]);
            }
            // LD B,0 : DJNZ $ : LD A,R : LD (attribute),A, behind the beam
            23 => {
                let [lo, hi] = (0x5800 + rng.below(0x300) as u16).to_le_bytes();
                code.extend([0x06, 0, 0x10, 0xFE, 0xED, 0x5F, 0x32, lo, hi]);
            }
            // LD IX,somewhere
            19 => code.extend([0xDD, 0x21, rng.byte(), [0x48, 0xD0][rng.below(2) as usize]]),
            // INC (HL) wherever HL was left
            _ => code.push(0x34),
        }
    }
    code.extend([0xC3, code_lo, code_hi]);
    code
}

fn snapshot(rng: &mut Rng, model: SnapshotModel, snow: bool, place: Place) -> Snapshot {
    let mut screen: Vec<u8> = (0..0x4000).map(|_| rng.byte()).collect();
    let mut upper: Vec<u8> = (0..0x4000).map(|_| rng.byte()).collect();
    let home = if place.code >= 0x8000 {
        &mut upper
    } else {
        &mut screen
    };
    let mut put = |at: u16, bytes: &[u8]| {
        let at = usize::from(at & 0x3FFF);
        home[at..at + bytes.len()].copy_from_slice(bytes);
    };
    put(place.code, &program(rng, snow, place));
    // PUSH AF : LD A,R : OUT ($FE),A : LD ($5800),A : POP AF : EI : RETI
    put(
        place.handler,
        &[
            0xF5, 0xED, 0x5F, 0xD3, 0xFE, 0x32, 0x00, 0x58, 0xF1, 0xFB, 0xED, 0x4D,
        ],
    );
    put(place.vectors, &[(place.handler >> 8) as u8; 257]);
    let classic = matches!(
        model,
        SnapshotModel::Spectrum16K | SnapshotModel::Spectrum48K
    );
    // Both numbering schemes call the usual screen 8; bank 7 is 7 + 3.
    let mut pages = vec![(8, screen)];
    if model != SnapshotModel::Spectrum16K {
        // $8000: page 4 on the 48K, and bank 2 on the paged machines.
        pages.push((if classic { 4 } else { 5 }, upper));
    }
    if !classic {
        pages.push((10, (0..0x4000).map(|_| rng.byte()).collect()));
    }
    Snapshot {
        af: 0,
        bc: 0,
        de: 0,
        hl: 0x4800,
        af_alt: 0,
        bc_alt: 0,
        de_alt: 0,
        hl_alt: 0,
        ix: 0,
        iy: 0,
        sp: place.stack,
        pc: place.code,
        i: (place.vectors >> 8) as u8,
        r: rng.byte(),
        im: 2,
        iff1: !snow,
        iff2: !snow,
        border: rng.byte() & 7,
        model,
        port_7ffd: 0,
        port_1ffd: 0,
        ay_register: 0,
        ay_regs: [0; 16],
        pages,
    }
}

/// A TZX image of pulses that last several frames, playing.
fn play_a_short_tape<M: SpectrumMachine>(runtime: &mut SpectrumRuntime<M>) {
    let pulses = 120_u8;
    let mut tzx = b"ZXTape!\x1A\x01\x14\x13".to_vec();
    tzx.push(pulses);
    for n in 0..u16::from(pulses) {
        tzx.extend((2_000 + n * 17).to_le_bytes());
    }
    let mut media = MediaSet::new();
    media.push(MediaImage::new("tape-1", MediaKind::Tape, &tzx));
    runtime.load_media(&media).expect("the tape loads");
    runtime
        .command(&ControlCommand::MediaTransport(MediaTransportCommand::new(
            "tape-1",
            MediaTransportAction::Start,
        )))
        .expect("the tape plays");
}

fn race<M: SpectrumMachine>(make: impl Fn() -> SpectrumRuntime<M>, model: SnapshotModel) {
    let mut ahead = 0;
    for seed in 0..8 {
        let snow = seed % 4 == 3;
        let high = seed % 2 == 0 && model != SnapshotModel::Spectrum16K;
        let place = if high { UNCONTENDED } else { CONTENDED };
        let mut rng = Rng(0x5EED_1234 + seed);
        let start = snapshot(&mut rng, model, snow, place);
        let (mut ahead_runtime, mut stepped_runtime) = (make(), make());
        if seed % 4 == 2 {
            play_a_short_tape(&mut ahead_runtime);
            play_a_short_tape(&mut stepped_runtime);
        }
        let owing = ahead_runtime.machine_mut();
        let stepped = stepped_runtime.machine_mut();
        owing.apply_snapshot(&start);
        stepped.apply_snapshot(&start);
        let frame = owing.frame_halfcycles();
        let mut colours = std::collections::BTreeSet::<u8>::new();
        for turn in 0..60 {
            let halfcycles = match rng.below(3) {
                0 => frame - SpectrumDriver::hc(owing),
                1 => 1 + rng.below(20),
                _ => 1 + rng.below(9000),
            };
            if halfcycles == frame - SpectrumDriver::hc(owing) {
                SpectrumMachine::run_frame(owing);
                ahead += halfcycles / frame.div_ceil(4);
            } else {
                SpectrumDriver::advance_halfcycles(owing, halfcycles);
            }
            for _ in 0..halfcycles {
                SpectrumDriver::advance_halfcycles(stepped, 1);
            }
            let place = format!("seed {seed}, turn {turn}, hc {}", SpectrumDriver::hc(owing));
            assert!(
                owing.framebuffer() == stepped.framebuffer(),
                "{place}: picture"
            );
            assert!(
                owing.audio_frame() == stepped.audio_frame(),
                "{place}: sound"
            );
            assert!(
                postcard::to_allocvec(owing).expect("saves")
                    == postcard::to_allocvec(stepped).expect("saves"),
                "{place}: saved state"
            );
            colours.extend(owing.framebuffer());
        }
        assert!(colours.len() > 8, "seed {seed} drew almost nothing");
        // A snapshot also has what the machine leaves out, as a disk's angle.
        assert!(
            ahead_runtime.snapshot().expect("saves") == stepped_runtime.snapshot().expect("saves"),
            "seed {seed}: snapshot"
        );
    }
    assert!(ahead > 200, "only {ahead} quarter-frames could run ahead");
}

/// The clones, with a disk turning in their Beta interface.
#[test]
fn pentagon() {
    let make = || {
        let mut runtime = Pentagon128Runtime::blank();
        let memory = &mut runtime.machine_mut().memory;
        memory.set_trdos_rom(&[0xC9; 16_384]);
        with_a_beta_disk(runtime)
    };
    race(make, SnapshotModel::Pentagon128);
}

#[test]
fn scorpion() {
    let make = || with_a_beta_disk(ScorpionZS256Runtime::blank());
    race(make, SnapshotModel::Scorpion256);
}

fn with_a_beta_disk<M: SpectrumMachine>(mut runtime: SpectrumRuntime<M>) -> SpectrumRuntime<M> {
    let mut image = vec![0; 640 * 1024];
    image[2048 + 225..2048 + 232].copy_from_slice(&[0, 1, 0x16, 0, 0xF0, 9, 0x10]);
    let mut media = MediaSet::new();
    media.push(MediaImage::new("disk-a", MediaKind::Disk, &image));
    runtime.load_media(&media).expect("the disk mounts");
    runtime
}

macro_rules! races {
    ($($name:ident: $runtime:ty, $model:ident;)*) => {$(
        #[test]
        fn $name() {
            race(<$runtime>::blank, SnapshotModel::$model);
        }
    )*};
}

races! {
    issue1_16k: SpectrumIssue1Ram16kRuntime, Spectrum16K;
    issue2_48k: SpectrumIssue2Ram48kRuntime, Spectrum48K;
    issue3_48k: SpectrumIssue3Ram48kRuntime, Spectrum48K;
    issue6a_16k: SpectrumIssue6ARam16kRuntime, Spectrum16K;
    spectrum_128k: Spectrum128kRuntime, Spectrum128K;
    plus2: SpectrumPlus2Runtime, SpectrumPlus2;
    plus2a: SpectrumPlus2ARuntime, SpectrumPlus2A;
    plus3: SpectrumPlus3Runtime, SpectrumPlus3;
    timex_tc2048: TimexTC2048Runtime, Spectrum48K;
    timex_tc2068: TimexTC2068Runtime, Spectrum48K;
    timex_ts2068: TimexTS2068Runtime, Spectrum48K;
}
