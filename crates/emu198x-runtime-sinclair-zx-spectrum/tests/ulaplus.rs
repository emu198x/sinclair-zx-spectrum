//! ULAplus on the 48K-, 128K- and Amstrad-class machines, from a program's `OUT` to the
//! frame the host gets.
//!
//! The source is the *ULAplus* specification, version 1.1e (ZX Design and
//! Media). The colour of each pixel is tested in the ULA engine's own crate.

use emu198x_common_sinclair_zx_spectrum::SPECTRUM_PALETTE;
use emu198x_common_sinclair_zx_spectrum::szx::{parse_szx, parse_szx_ulaplus};
use emu198x_common_sinclair_zx_spectrum_amstrad_class::{AmstradVariant, SpectrumAmstradClassCore};
use emu198x_machine_sinclair_zx_spectrum_128k::Spectrum128K;
use emu198x_machine_sinclair_zx_spectrum_issue1::SpectrumIssue1With16k;
use emu198x_machine_sinclair_zx_spectrum_issue3::SpectrumIssue3With48k;
use emu198x_machine_sinclair_zx_spectrum_plus2::SpectrumPlus2;
use emu198x_runtime_sinclair_zx_spectrum::{
    Pentagon128Runtime, ROM_CARTRIDGE_SLOT, ScorpionZS256Runtime, Spectrum128kRuntime,
    SpectrumIssue1Ram16kRuntime, SpectrumIssue3Ram48kRuntime, SpectrumLiveAccess, SpectrumMachine,
    SpectrumPlus2ARuntime, SpectrumPlus2BRuntime, SpectrumPlus2Runtime, SpectrumPlus3Runtime,
    SpectrumRuntime, SpectrumRuntimeKind, TimexTC2048Runtime, TimexTC2068Runtime,
};
use emu198x_shell::{
    CapturedFrame, HostIo, LatestFrameCapture, MachineCore, MediaImage, MediaKind, MediaSet,
    NullAudioSink, NullTraceSink, PixelFormat, ResetKind,
};

const REGISTER: u16 = 0xBF3B;
const DATA: u16 = 0xFF3B;
/// Where the program leaves what it reads.
const RESULT: u16 = 0x5C00;

/// The palette entry that PAPER 7 and BORDER 7 show.
const WHITE: u8 = 15;
const FIRST: u8 = 0b1110_0001;
const SECOND: u8 = 0b0001_1110;
const FIRST_RGB: [u8; 4] = [0x00, 0xFF, 0x6D, 0xFF];
const SECOND_RGB: [u8; 4] = [0xFF, 0x00, 0xB6, 0xFF];

#[derive(Default)]
struct Program(Vec<u8>);

impl Program {
    fn code(mut self, bytes: &[u8]) -> Self {
        self.0.extend_from_slice(bytes);
        self
    }
    fn output(self, port: u16, value: u8) -> Self {
        let [low, high] = port.to_le_bytes();
        // LD BC,port; LD A,value; OUT (C),A
        self.code(&[0x01, low, high, 0x3E, value, 0xED, 0x79])
    }
    fn input(self, port: u16, to: u16) -> Self {
        let ([low, high], [to_low, to_high]) = (port.to_le_bytes(), to.to_le_bytes());
        // LD BC,port; IN A,(C); LD (to),A
        self.code(&[0x01, low, high, 0xED, 0x78, 0x32, to_low, to_high])
    }
    /// Waits about `tstates`.
    fn wait(self, tstates: u16) -> Self {
        let [low, high] = (tstates / 26).to_le_bytes();
        // LD BC,n; loop: DEC BC; LD A,B; OR C; JR NZ,loop
        self.code(&[0x01, low, high, 0x0B, 0x78, 0xB1, 0x20, 0xFB])
    }
}

/// A cartridge that clears the screen to PAPER 7 and BORDER 7, leaves four
/// reads at [`RESULT`], then sets entry 15 and the palette's switch part-way
/// down every frame.
fn cartridge(palette: bool) -> Vec<u8> {
    let on = u8::from(palette);
    let start = Program::default().code(&[0xF3, 0xC3, 0x00, 0x02]); // DI; JP $0200
    // 60 lines run from the interrupt to the first line shown, or so.
    let each_frame = Program::default()
        .output(REGISTER, WHITE)
        .output(DATA, FIRST)
        .wait(224 * 100)
        .output(REGISTER, WHITE)
        .output(DATA, SECOND)
        .wait(224 * 60)
        .output(REGISTER, 0x40)
        .output(DATA, 0)
        .wait(224 * 60)
        .output(REGISTER, 0x40)
        .output(DATA, on)
        .code(&[0xFB, 0xC9]); // EI; RET
    let main = Program::default()
        .code(&[0x31, 0x00, 0x60, 0xED, 0x56]) // LD SP,$6000; IM 1
        // LD HL,$5800; LD DE,$5801; LD BC,767; LD (HL),$38; LDIR
        .code(&[0x21, 0x00, 0x58, 0x11, 0x01, 0x58, 0x01, 0xFF, 0x02])
        .code(&[0x36, 0x38, 0xED, 0xB0])
        .output(0x00FE, 7)
        .output(REGISTER, 63)
        .output(DATA, 0xA5)
        .output(REGISTER, 0x40)
        .output(DATA, on)
        .input(DATA, RESULT)
        .output(REGISTER, 63)
        .input(DATA, RESULT + 1)
        .input(REGISTER, RESULT + 2)
        .input(0xFF3F, RESULT + 3)
        .code(&[0xFB, 0x76, 0x18, 0xFC]); // EI; loop: HALT; JR loop
    let mut image = vec![0; 0x4000];
    for (at, part) in [(0, start), (0x38, each_frame), (0x200, main)] {
        image[at..at + part.0.len()].copy_from_slice(&part.0);
    }
    image
}

fn frame(runtime: &mut impl MachineCore) -> CapturedFrame {
    let mut frames = LatestFrameCapture::default();
    runtime
        .run_frame(&mut HostIo {
            input_events: &[],
            frame_sink: &mut frames,
            audio_sink: &mut NullAudioSink,
            trace_sink: &mut NullTraceSink,
        })
        .expect("run a frame");
    frames.frame().expect("a picture").clone()
}

/// How a machine is given the test's program in place of its ROM.
trait Hosts: SpectrumMachine {
    /// The version of its own saves, and of those with a ULAplus.
    const SAVES: [u8; 2] = [27, 30];

    fn insert(runtime: &mut SpectrumRuntime<Self>, image: &[u8]) {
        let mut media = MediaSet::new();
        media.push(MediaImage::new(
            ROM_CARTRIDGE_SLOT,
            MediaKind::Cartridge,
            image,
        ));
        runtime.load_media(&media).expect("insert the cartridge");
    }
}
impl Hosts for SpectrumIssue1With16k {}
impl Hosts for SpectrumIssue3With48k {}
impl Hosts for Spectrum128K {}
impl Hosts for SpectrumPlus2 {}
impl<V: AmstradVariant> Hosts for SpectrumAmstradClassCore<V> {
    const SAVES: [u8; 2] = [if V::HAS_FDC { 29 } else { 20 }, 32];

    fn insert(runtime: &mut SpectrumRuntime<Self>, image: &[u8]) {
        let memory = &mut runtime.machine_mut().memory;
        memory.load_roms(image, image, image, image);
    }
}

fn run<M: Hosts>(
    mut runtime: SpectrumRuntime<M>,
    fitted: bool,
    palette: bool,
) -> SpectrumRuntime<M> {
    if fitted {
        runtime.attach_ulaplus().expect("hosts a ULAplus");
    }
    M::insert(&mut runtime, &cartridge(palette));
    for _ in 0..4 {
        frame(&mut runtime);
    }
    runtime
}

fn result<M: SpectrumMachine>(runtime: &SpectrumRuntime<M>) -> [u8; 4] {
    [0, 1, 2, 3].map(|n| runtime.machine().read_byte(RESULT + n))
}

/// The colours of a frame in the order the beam drew them, with the length of
/// each run. The left border's pixels come last on their line.
fn runs(frame: &CapturedFrame) -> Vec<([u8; 4], usize)> {
    let rgba = frame.rgba_pixels().expect("decodes");
    let width = frame.width as usize;
    let mut runs: Vec<([u8; 4], usize)> = Vec::new();
    for line in rgba.as_chunks::<4>().0.chunks(width) {
        for &pixel in line[36..].iter().chain(&line[..36]) {
            match runs.last_mut() {
                Some((colour, count)) if *colour == pixel => *count += 1,
                _ => runs.push((pixel, 1)),
            }
        }
    }
    runs
}

fn ordinary_white() -> [u8; 4] {
    SPECTRUM_PALETTE[7].to_be_bytes()
}

fn shows_each_change_from_where_it_happens<M: Hosts>(blank: SpectrumRuntime<M>) {
    let mut runtime = run(blank, true, true);
    assert_eq!(result(&runtime)[..2], [1, 0xA5], "the data port reads back");
    let frame = frame(&mut runtime);
    assert_eq!(frame.format, PixelFormat::Rgba8888);
    assert!(frame.signal.is_none(), "the composite levels do not fit");

    let runs = runs(&frame);
    let colours: Vec<_> = runs.iter().map(|run| run.0).collect();
    assert_eq!(
        colours,
        [FIRST_RGB, SECOND_RGB, ordinary_white(), SECOND_RGB]
    );
    // The two whole runs are 60 lines and a few instructions long.
    for (_, pixels) in &runs[1..3] {
        let lines = pixels / frame.width as usize;
        assert!((58..=62).contains(&lines), "{lines} lines");
    }
}

#[test]
fn a_program_changes_colours_part_way_down_a_frame() {
    shows_each_change_from_where_it_happens(SpectrumIssue1Ram16kRuntime::blank());
    shows_each_change_from_where_it_happens(SpectrumIssue3Ram48kRuntime::blank());
    shows_each_change_from_where_it_happens(Spectrum128kRuntime::blank());
    shows_each_change_from_where_it_happens(SpectrumPlus2Runtime::blank());
    shows_each_change_from_where_it_happens(SpectrumPlus2ARuntime::blank());
    shows_each_change_from_where_it_happens(SpectrumPlus2BRuntime::blank());
    shows_each_change_from_where_it_happens(SpectrumPlus3Runtime::blank());
}

fn changes_nothing_unless_its_palette_is_on<M: Hosts>(blank: impl Fn() -> SpectrumRuntime<M>) {
    let mut without = run(blank(), false, true);
    let mut off = run(blank(), true, false);
    let mut on = run(blank(), true, true);
    // With none fitted, its ports read whatever the ULA leaves on the bus.
    let [_, entry, rest @ ..] = result(&without);
    assert_ne!(entry, 0xA5);
    // With one, only the data port reads any differently.
    assert_eq!(result(&off), [0, 0xA5, rest[0], rest[1]]);

    let (plain, unlit) = (frame(&mut without), frame(&mut off));
    assert_eq!(plain.format, PixelFormat::Indexed8);
    assert_eq!(unlit.format, PixelFormat::Indexed8);
    assert_eq!(
        (&unlit.pixels, &unlit.palette),
        (&plain.pixels, &plain.palette)
    );
    assert_eq!(unlit.signal.is_some(), plain.signal.is_some());

    // The ordinary picture is still there underneath.
    frame(&mut on);
    assert_eq!(on.machine().framebuffer(), without.machine().framebuffer());
}

#[test]
fn an_unused_ulaplus_changes_nothing() {
    changes_nothing_unless_its_palette_is_on(SpectrumIssue3Ram48kRuntime::blank);
    changes_nothing_unless_its_palette_is_on(Spectrum128kRuntime::blank);
    changes_nothing_unless_its_palette_is_on(SpectrumPlus2ARuntime::blank);
    changes_nothing_unless_its_palette_is_on(SpectrumPlus3Runtime::blank);
}

fn a_save_carries_it<M: Hosts>(blank: impl Fn() -> SpectrumRuntime<M>) {
    // Half-way down a frame, with three runs of colour drawn.
    let mut runtime = run(blank(), true, true);
    runtime.machine_mut().advance_tstates(224 * 200);
    let save = runtime.snapshot().expect("save");
    assert_eq!(save[0], M::SAVES[1]);

    let mut restored = blank();
    restored.restore(&save).expect("load");
    assert_eq!(restored.snapshot().expect("save"), save);
    let expected = frame(&mut runtime);
    assert_eq!(runs(&expected).len(), 4);
    assert_eq!(frame(&mut restored), expected);
    assert_eq!(frame(&mut restored), frame(&mut runtime));

    // A save from a machine without one is as it always was, and loads as one.
    let without = run(blank(), false, true);
    let plain = without.snapshot().expect("save");
    assert_eq!(plain[0], M::SAVES[0]);
    restored.restore(&plain).expect("load");
    assert!(restored.machine().ulaplus().is_none());
    assert_eq!(restored.snapshot().expect("save"), plain);

    // A damaged one is refused, and leaves the machine alone.
    for bytes in [&save[..save.len() - 1], &[&save[..], &[0]].concat()] {
        assert!(restored.restore(bytes).is_err());
        assert_eq!(restored.snapshot().expect("save"), plain);
    }
}

#[test]
fn a_save_carries_its_registers_and_the_picture_so_far() {
    a_save_carries_it(SpectrumIssue3Ram48kRuntime::blank);
    a_save_carries_it(Spectrum128kRuntime::blank);
    a_save_carries_it(SpectrumPlus2ARuntime::blank);
    a_save_carries_it(SpectrumPlus3Runtime::blank);
}

fn a_reset_clears_it<M: Hosts>(blank: SpectrumRuntime<M>) {
    let mut runtime = run(blank, true, true);
    runtime.reset(ResetKind::Hard);
    let plus = runtime.machine().ulaplus().expect("still fitted");
    assert!(!plus.palette_on());
    assert_eq!(plus.palette(), &[0; 64]);
}

#[test]
fn a_reset_turns_the_palette_off_and_leaves_it_fitted() {
    a_reset_clears_it(SpectrumIssue3Ram48kRuntime::blank());
    a_reset_clears_it(Spectrum128kRuntime::blank());
    a_reset_clears_it(SpectrumPlus3Runtime::blank());
}

/// A `.szx` file of a machine stopped at `$8000` with a white screen and
/// border, and a ULAplus if `palette` says whether its colours show. Entry 15
/// is the white, and entry 63 is selected.
fn szx(machine: u8, palette: Option<bool>) -> Vec<u8> {
    let mut file = [&b"ZXST\x01\x05"[..], &[machine, 0]].concat();
    let mut chunk = |id: &[u8; 4], body: &[u8]| {
        file.extend_from_slice(id);
        file.extend_from_slice(&(body.len() as u32).to_le_bytes());
        file.extend_from_slice(body);
    };
    let mut registers = [0; 37];
    registers[22..24].copy_from_slice(&0x8000_u16.to_le_bytes());
    chunk(b"Z80R", &registers);
    chunk(b"SPCR", &[7, 0, 0, 7, 0, 0, 0, 0]);
    for bank in if machine < 2 {
        vec![5, 2, 0]
    } else {
        (0..8).collect()
    } {
        let mut page = vec![0; 3 + 0x4000];
        page[2] = bank;
        match bank {
            2 => page[3..5].copy_from_slice(&[0x18, 0xFE]), // JR to itself
            5 => page[3 + 0x1800..][..768].fill(0x38),
            _ => {}
        }
        chunk(b"RAMP", &page);
    }
    if let Some(on) = palette {
        let mut body = [0; 67];
        body[..2].copy_from_slice(&[u8::from(on), 63]);
        (body[2 + usize::from(WHITE)], body[2 + 63]) = (FIRST, 0xA5);
        chunk(b"PLTT", &body);
    }
    file
}

/// Opens the file as a host does, and gives the second frame after.
fn open<M: SpectrumMachine>(runtime: &mut SpectrumRuntime<M>, file: &[u8]) -> CapturedFrame {
    SpectrumLiveAccess::apply_snapshot(runtime, &parse_szx(file).expect("parses"));
    if let Some(ulaplus) = parse_szx_ulaplus(file).expect("parses") {
        assert!(runtime.apply_snapshot_ulaplus(&ulaplus));
    }
    frame(runtime);
    frame(runtime)
}

fn a_szx_file_brings_its_own<M: Hosts>(machine: u8, blank: impl Fn() -> SpectrumRuntime<M>) {
    let size = |frame: &CapturedFrame| (frame.width * frame.height) as usize;
    let mut runtime = blank();
    let shown = open(&mut runtime, &szx(machine, Some(true)));
    assert_eq!(runs(&shown), [(FIRST_RGB, size(&shown))]);
    assert_eq!(runtime.machine_mut().port_read(DATA), 0xA5);
    assert_eq!(runtime.snapshot().expect("save")[0], M::SAVES[1]);

    // One whose palette is off is there, and shows the ordinary colours.
    let unlit = open(&mut runtime, &szx(machine, Some(false)));
    assert_eq!(unlit.format, PixelFormat::Indexed8);
    assert_eq!(runs(&unlit), [(ordinary_white(), size(&unlit))]);
    assert_eq!(runtime.machine_mut().port_read(DATA), 0xA5);

    // It does not outlast the snapshot it came with.
    open(&mut runtime, &szx(machine, Some(true)));
    let mut never = blank();
    let plain = szx(machine, None);
    assert_eq!(
        open(&mut runtime, &plain).pixels,
        open(&mut never, &plain).pixels
    );
    assert!(runtime.machine().ulaplus().is_none());
    assert_eq!(runtime.snapshot().expect("save")[0], M::SAVES[0]);

    // One the host fitted does, and keeps its palette.
    let mut hosts = run(blank(), true, true);
    open(&mut hosts, &plain);
    let plus = hosts.machine().ulaplus().expect("still fitted");
    assert!(plus.palette_on());
    assert_eq!(plus.palette()[63], 0xA5);
    // The file's own replaces it all the same.
    open(&mut hosts, &szx(machine, Some(false)));
    let plus = hosts.machine().ulaplus().expect("still fitted");
    assert!(!plus.palette_on());
    assert_eq!(plus.palette()[usize::from(WHITE)], FIRST);
}

#[test]
fn a_snapshot_brings_its_ulaplus_and_the_next_takes_it_away() {
    a_szx_file_brings_its_own(1, SpectrumIssue3Ram48kRuntime::blank);
    a_szx_file_brings_its_own(2, Spectrum128kRuntime::blank);
    a_szx_file_brings_its_own(3, SpectrumPlus2Runtime::blank);
    a_szx_file_brings_its_own(4, SpectrumPlus2ARuntime::blank);
    a_szx_file_brings_its_own(5, SpectrumPlus3Runtime::blank);
}

#[test]
fn a_machine_that_hosts_none_ignores_a_snapshots() {
    let file = szx(7, Some(true));
    let ulaplus = parse_szx_ulaplus(&file).expect("parses").expect("has one");
    let mut pentagon = Pentagon128Runtime::blank();
    let before = pentagon.snapshot().expect("save");
    assert!(!pentagon.apply_snapshot_ulaplus(&ulaplus));
    assert_eq!(pentagon.snapshot().expect("save"), before);
}

#[test]
fn the_other_machines_refuse_one() {
    for (error, why) in [
        (Pentagon128Runtime::blank().attach_ulaplus(), "clone"),
        (ScorpionZS256Runtime::blank().attach_ulaplus(), "clone"),
        (TimexTC2048Runtime::blank().attach_ulaplus(), "Timex"),
        (TimexTC2068Runtime::blank().attach_ulaplus(), "Timex"),
    ] {
        let error = error.expect_err("hosts none");
        assert!(error.contains(why), "{error}");
    }
    let mut kind =
        SpectrumRuntimeKind::Issue3Ram48k(Box::new(SpectrumIssue3Ram48kRuntime::blank()));
    kind.attach_ulaplus().expect("the 48K hosts one");
}
