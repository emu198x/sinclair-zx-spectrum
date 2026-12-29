//! The ULAs may leave drawing owed while the CPU runs. Nothing a program does
//! may show the difference, so each machine is raced against itself run one
//! half-cycle at a time, which settles the drawing after every step.
//!
//! The programs are random. They write the screen and border, switch screens,
//! read the floating bus and take interrupts, and some refresh from screen
//! memory to provoke snow.

use emu198x_common_sinclair_zx_spectrum::driver::SpectrumDriver;
use emu198x_common_sinclair_zx_spectrum::snapshot::{Snapshot, SnapshotModel};
use emu198x_runtime_sinclair_zx_spectrum::{
    Pentagon128Runtime, ScorpionZS256Runtime, Spectrum128kRuntime, SpectrumIssue1Ram16kRuntime,
    SpectrumIssue2Ram48kRuntime, SpectrumIssue3Ram48kRuntime, SpectrumIssue6ARam16kRuntime,
    SpectrumMachine, SpectrumPlus2ARuntime, SpectrumPlus2Runtime, SpectrumPlus3Runtime,
    SpectrumRuntime,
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

/// Where the 16K machine has RAM the ULA never displays.
const CODE: u16 = 0x6000;
const HANDLER: u16 = 0x7D7D;
const VECTORS: u16 = 0x7E00;

/// A loop of random fragments, and an interrupt handler that also draws.
fn program(rng: &mut Rng, snow: bool) -> Vec<u8> {
    let mut code = Vec::new();
    while code.len() < 700 {
        let [lo, hi] = rng.screen();
        match rng.below(17) {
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
                CODE as u8,
                (CODE >> 8) as u8,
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
            11 => code.extend([0x31, lo, hi.max(0x41), 0xE5, 0x31, 0x00, 0x7D]),
            // LD A,n : LD I,A. IM 2 needs its own I.
            12 if snow => code.extend([0x3E, rng.byte(), 0xED, 0x47]),
            13 if !snow => code.push(0x76), // HALT
            // LD A,($8000+n) : LD (screen),A. The 16K machine has nothing there.
            14 => code.extend([0x3A, rng.byte(), 0x80 | rng.byte(), 0x32, lo, hi]),
            // LD BC,$1FFD : LD A,n : OUT (C),A, choosing between the normal map
            // and the all-RAM one that keeps bank 5 where this code runs.
            15 => code.extend([0x01, 0xFD, 0x1F, 0x3E, rng.byte() & 1, 0xED, 0x79]),
            16 => code.extend([0x01, 0xFD, 0x1F, 0x3E, 3, 0xED, 0x79]),
            // INC (HL) wherever HL was left
            _ => code.push(0x34),
        }
    }
    code.extend([0xC3, CODE as u8, (CODE >> 8) as u8]);
    code
}

fn snapshot(rng: &mut Rng, model: SnapshotModel, snow: bool) -> Snapshot {
    let mut screen: Vec<u8> = (0..0x4000).map(|_| rng.byte()).collect();
    let mut put = |at: u16, bytes: &[u8]| {
        let at = usize::from(at - 0x4000);
        screen[at..at + bytes.len()].copy_from_slice(bytes);
    };
    put(CODE, &program(rng, snow));
    // PUSH AF : LD A,R : OUT ($FE),A : LD ($5800),A : POP AF : EI : RETI
    put(
        HANDLER,
        &[
            0xF5, 0xED, 0x5F, 0xD3, 0xFE, 0x32, 0x00, 0x58, 0xF1, 0xFB, 0xED, 0x4D,
        ],
    );
    put(VECTORS, &[(HANDLER >> 8) as u8; 257]);
    let classic = matches!(
        model,
        SnapshotModel::Spectrum16K | SnapshotModel::Spectrum48K
    );
    // Both numbering schemes call the usual screen 8; bank 7 is 7 + 3.
    let mut pages = vec![(8, screen)];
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
        sp: 0x7D00,
        pc: CODE,
        i: (VECTORS >> 8) as u8,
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

fn race<M: SpectrumMachine>(make: impl Fn() -> SpectrumRuntime<M>, model: SnapshotModel) {
    for seed in 0..6 {
        let snow = seed % 3 == 2;
        let mut rng = Rng(0x5EED_1234 + seed);
        let start = snapshot(&mut rng, model, snow);
        let (mut owing, mut stepped) = (make(), make());
        let (owing, stepped) = (owing.machine_mut(), stepped.machine_mut());
        owing.apply_snapshot(&start);
        stepped.apply_snapshot(&start);
        let frame = owing.frame_halfcycles();
        for turn in 0..60 {
            let halfcycles = match rng.below(4) {
                0 => frame - SpectrumDriver::hc(owing),
                1 => 1 + rng.below(20),
                _ => 1 + rng.below(9000),
            };
            if halfcycles == frame - SpectrumDriver::hc(owing) {
                SpectrumMachine::run_frame(owing);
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
        }
        let colours: std::collections::BTreeSet<u8> = owing.framebuffer().iter().copied().collect();
        assert!(colours.len() > 8, "seed {seed} drew almost nothing");
    }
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
    pentagon: Pentagon128Runtime, Pentagon128;
    scorpion: ScorpionZS256Runtime, Scorpion256;
}
