//! The ZX Printer on the 48K- and 128K-class machines, from a program's `OUT`
//! or a BASIC command to the PNG that the host gets.
//!
//! The port and its bits are from the *ZX Printer Operating Instructions*
//! (Sinclair Research, 1981), technical appendix. The mechanism is tested in
//! `emu198x-common-sinclair-zx-spectrum`.

use std::io::Cursor;

use emu198x_runtime_sinclair_zx_spectrum::{
    Model, PRINTER_SLOT, Pentagon128Runtime, ROM_CARTRIDGE_SLOT, Spectrum128kRuntime,
    SpectrumIssue1Ram16kRuntime, SpectrumIssue3Ram48kRuntime, SpectrumLiveAccess, SpectrumMachine,
    SpectrumPlus2Runtime, SpectrumPlus3Runtime, SpectrumRuntime, SpectrumRuntimeKind,
    SpectrumSessionQueryProvider, profile_for,
};
use emu198x_shell::capability::ids;
use emu198x_shell::{
    HeadlessSession, HostIo, InputEvent, MachineCore, MediaImage, MediaKind, MediaSet,
    NullAudioSink, NullFrameSink, NullTraceSink, ResetKind, ScriptStep,
};

const ROWS: usize = 5;
/// The rows that the program prints, in its ROM cartridge.
const PICTURE: u16 = 0x1000;
/// Where the program leaves what it reads.
const RESULT: u16 = 0x5C00;
/// What it leaves there when it has finished.
const DONE: u16 = 0x5C04;

fn picture() -> Vec<u8> {
    (0..ROWS * 32)
        .map(|n| (n as u8).wrapping_mul(29) ^ (n >> 3) as u8)
        .collect()
}

/// A cartridge that reads `port` with the motor off, then prints the picture
/// through it the way the ROM's `COPY-LINE` does.
fn cartridge(port: u8) -> Vec<u8> {
    let program = [
        0xF3, // DI
        0x31, 0x00, 0x60, // LD SP,$6000
        0x3E, 0x12, // LD A,$12
        0xDB, port, // IN A,(port)
        0x32, 0x00, 0x5C, // LD (RESULT),A
        0x21, 0x00, 0x10, // LD HL,PICTURE
        0x06, ROWS as u8, // LD B,ROWS
        0xC5,       // row: PUSH BC
        0xAF,       // XOR A
        0xD3, port, // OUT (port),A
        0xDB, port, // edge: IN A,(port)
        0x87, // ADD A,A
        0x30, 0xFB, // JR NC,edge
        0x0E, 0x20, // LD C,32
        0x5E, // byte: LD E,(HL)
        0x23, // INC HL
        0x06, 0x08, // LD B,8
        0x16, 0x00, // dot: LD D,0
        0xCB, 0x13, // RL E
        0xCB, 0x1A, // RR D
        0xDB, port, // pulse: IN A,(port)
        0x1F, // RRA
        0x30, 0xFB, // JR NC,pulse
        0x7A, // LD A,D
        0xD3, port, // OUT (port),A
        0x10, 0xF0, // DJNZ dot
        0x0D, // DEC C
        0x20, 0xE9, // JR NZ,byte
        0xC1, // POP BC
        0x10, 0xDB, // DJNZ row
        0x3E, 0x04, // LD A,4
        0xD3, port, // OUT (port),A
        0x32, 0x04, 0x5C, // LD (DONE),A
        0x18, 0xFE, // JR $
    ];
    let mut image = vec![0; 0x4000];
    image[..program.len()].copy_from_slice(&program);
    let at = usize::from(PICTURE);
    image[at..at + ROWS * 32].copy_from_slice(&picture());
    image
}

fn frames(runtime: &mut impl MachineCore, count: usize) {
    for _ in 0..count {
        runtime
            .run_frame(&mut HostIo {
                input_events: &[],
                frame_sink: &mut NullFrameSink,
                audio_sink: &mut NullAudioSink,
                trace_sink: &mut NullTraceSink,
            })
            .expect("run a frame");
    }
}

fn start<M: SpectrumMachine>(
    mut runtime: SpectrumRuntime<M>,
    fitted: bool,
    port: u8,
) -> SpectrumRuntime<M> {
    if fitted {
        runtime.attach_zx_printer().expect("hosts a ZX Printer");
    }
    let mut media = MediaSet::new();
    let image = cartridge(port);
    media.push(MediaImage::new(
        ROM_CARTRIDGE_SLOT,
        MediaKind::Cartridge,
        &image,
    ));
    runtime.load_media(&media).expect("insert the cartridge");
    runtime
}

/// Whether the machine tells its host that it has something to export.
fn exports(runtime: &impl MachineCore) -> bool {
    runtime
        .profile()
        .capabilities
        .iter()
        .any(|id| id.as_str() == ids::MEDIA_EXPORT)
}

fn printout<M: SpectrumMachine>(runtime: &SpectrumRuntime<M>) -> &[u8] {
    runtime.machine().zx_printer().expect("fitted").printout()
}

fn prints_the_picture<M: SpectrumMachine>(blank: impl Fn() -> SpectrumRuntime<M>) {
    // $FA is the ULA's port as well, and the printer wins D0, D6 and D7.
    for port in [0xFB, 0x03, 0xFA] {
        let mut runtime = start(blank(), true, port);
        frames(&mut runtime, 20);
        assert_eq!(runtime.machine().read_byte(DONE), 4, "{port:02X}");
        assert_eq!(printout(&runtime), picture(), "{port:02X}");
        let idle = runtime.machine().read_byte(RESULT);
        assert_eq!(idle & 0xC1, 0, "{port:02X}: there, and idle");
    }
}

#[test]
fn a_program_prints_through_any_port_with_a2_low() {
    prints_the_picture(SpectrumIssue1Ram16kRuntime::blank);
    prints_the_picture(SpectrumIssue3Ram48kRuntime::blank);
    prints_the_picture(Spectrum128kRuntime::blank);
    prints_the_picture(SpectrumPlus2Runtime::blank);
}

#[test]
fn without_one_the_port_reads_as_it_did() {
    let mut without = start(SpectrumIssue3Ram48kRuntime::blank(), false, 0xFB);
    frames(&mut without, 20);
    // Nothing drives the bus at the top of the frame.
    assert_eq!(without.machine_mut().port_read(0xFB), 0xFF);
    assert!(without.machine().zx_printer().is_none());
    assert_eq!(without.snapshot().expect("save")[0], 27);
    assert!(without.export_media(PRINTER_SLOT, "png").is_err());
    assert_eq!(
        without.profile(),
        &profile_for(Model::SpectrumIssue3Ram48kPal)
    );
}

#[test]
fn an_idle_printer_changes_nothing_else() {
    let (mut with, mut without) = (
        start(SpectrumIssue3Ram48kRuntime::blank(), true, 0xFF),
        start(SpectrumIssue3Ram48kRuntime::blank(), false, 0xFF),
    );
    for _ in 0..10 {
        frames(&mut with, 1);
        frames(&mut without, 1);
        assert_eq!(
            with.machine().framebuffer(),
            without.machine().framebuffer()
        );
        assert_eq!(
            with.machine().audio_frame(),
            without.machine().audio_frame()
        );
    }
    // The two saves differ only in their version and the printer at the end.
    let (with, without) = (
        with.snapshot().expect("save"),
        without.snapshot().expect("save"),
    );
    assert_eq!(with[1..without.len()], without[1..]);
}

fn a_save_carries_it<M: SpectrumMachine>(blank: impl Fn() -> SpectrumRuntime<M>, ulaplus: bool) {
    let mut runtime = blank();
    if ulaplus {
        runtime.attach_ulaplus().expect("hosts a ULAplus");
    }
    let mut runtime = start(runtime, true, 0xFB);
    frames(&mut runtime, 6);
    // Off the frame's edge, part-way through a row, and then a dot or so on.
    for step in [40_123, 611, 77] {
        runtime.machine_mut().advance_tstates(step);
        let save = runtime.snapshot().expect("save");
        assert_eq!(save[0], 31);
        let so_far = printout(&runtime).to_vec();
        assert!(!so_far.is_empty() && so_far.len() < ROWS * 32);

        let mut first = blank();
        first.restore(&save).expect("load");
        assert_eq!(first.machine().ulaplus().is_some(), ulaplus);
        assert_eq!(first.snapshot().expect("save"), save);
        assert!(exports(&first));
        frames(&mut first, 20);
        assert_eq!(printout(&first), picture());

        // Loading it again takes the printout back to what it was, so nothing
        // prints twice.
        first.restore(&save).expect("load");
        assert_eq!(printout(&first), so_far);
        frames(&mut first, 20);
        assert_eq!(printout(&first), picture());

        for bytes in [&save[..save.len() - 1], &[&save[..], &[0]].concat()] {
            assert!(first.restore(bytes).is_err());
            assert_eq!(printout(&first), picture(), "left alone");
        }
    }

    // A save from a machine without one loads as one.
    let plain = start(blank(), false, 0xFB).snapshot().expect("save");
    runtime.restore(&plain).expect("load");
    assert!(runtime.machine().zx_printer().is_none());
    assert!(!exports(&runtime));
    assert_eq!(runtime.snapshot().expect("save"), plain);
}

#[test]
fn a_save_part_way_through_a_page_prints_the_rest() {
    a_save_carries_it(SpectrumIssue3Ram48kRuntime::blank, false);
    a_save_carries_it(SpectrumIssue3Ram48kRuntime::blank, true);
    a_save_carries_it(Spectrum128kRuntime::blank, false);
}

fn shares_with_a_ulaplus<M: SpectrumMachine>(mut runtime: SpectrumRuntime<M>) {
    runtime.attach_ulaplus().expect("hosts a ULAplus");
    runtime.attach_zx_printer().expect("hosts a ZX Printer");
    let machine = runtime.machine_mut();
    machine.port_write(0xBF3B, 3);
    machine.port_write(0xFF3B, 0xA5 | 4);
    assert_eq!(machine.port_read(0xFF3B), 0xA5, "the ULAplus answers");
    assert_eq!(
        machine.port_read(0xBF3B) & 0x40,
        0,
        "it can't be read there"
    );
    // The register write had D2 low, which starts the motor, and the data
    // write stopped it. Now leave it running.
    machine.port_write(0xBF3B, 3);
    frames(&mut runtime, 10);
    assert!(
        !printout(&runtime).is_empty(),
        "and the printer hears the writes"
    );
}

#[test]
fn a_ulaplus_answers_first_and_the_printer_still_hears() {
    shares_with_a_ulaplus(SpectrumIssue3Ram48kRuntime::blank());
    shares_with_a_ulaplus(Spectrum128kRuntime::blank());
}

fn shares_with_a_divmmc_and_a_joystick<M: SpectrumMachine>(blank: impl Fn() -> SpectrumRuntime<M>) {
    let machine = |fitted: bool| {
        let mut runtime = blank();
        runtime
            .machine_mut()
            .attach_divmmc(&[0; 0x2000])
            .expect("hosts a DivMMC");
        if fitted {
            runtime.attach_zx_printer().expect("hosts a ZX Printer");
        }
        // The first input plugs in the joystick.
        runtime
            .run_frame(&mut HostIo {
                input_events: &[InputEvent::Button {
                    port: 0,
                    name: "fire".into(),
                    pressed: true,
                }],
                frame_sink: &mut NullFrameSink,
                audio_sink: &mut NullAudioSink,
                trace_sink: &mut NullTraceSink,
            })
            .expect("press fire");
        // The DivMMC's own control port, which has A2 low. The printer hears
        // its motor start with the power on.
        runtime.machine_mut().port_write(0xE3, 0x80);
        runtime
    };
    let (mut with, mut without) = (machine(true), machine(false));
    for port in [0xEB, 0x1B] {
        let answer = without.machine_mut().port_read(port);
        assert_eq!(with.machine_mut().port_read(port), answer, "{port:02X}");
        // The printer's answer, for comparison, is another one.
        assert_ne!(with.machine_mut().port_read(0xFB), answer, "{port:02X}");
    }
    frames(&mut with, 10);
    assert!(!printout(&with).is_empty(), "it hears the write");
}

#[test]
fn a_divmmc_and_a_joystick_answer_first() {
    shares_with_a_divmmc_and_a_joystick(SpectrumIssue3Ram48kRuntime::blank);
    shares_with_a_divmmc_and_a_joystick(Spectrum128kRuntime::blank);
}

#[test]
fn a_reset_stops_it_and_keeps_the_printout() {
    for kind in [ResetKind::Soft, ResetKind::Hard] {
        let mut runtime = SpectrumIssue3Ram48kRuntime::blank();
        runtime.attach_zx_printer().expect("hosts a ZX Printer");
        runtime.machine_mut().port_write(0xFB, 0x80);
        frames(&mut runtime, 10);
        let before = printout(&runtime).to_vec();
        assert!(!before.is_empty());
        runtime.reset(kind);
        frames(&mut runtime, 5);
        let after = printout(&runtime).to_vec();
        assert!(after.starts_with(&before) && after.len() <= before.len() + 32);
        frames(&mut runtime, 10);
        assert_eq!(printout(&runtime), after);
    }
}

fn pixels(png: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut reader = png::Decoder::new(Cursor::new(png))
        .read_info()
        .expect("a PNG");
    let mut pixels = vec![0; reader.output_buffer_size().expect("size")];
    let info = reader.next_frame(&mut pixels).expect("decodes");
    (info.width, info.height, pixels)
}

#[test]
fn it_exports_the_printout_as_a_png() {
    let mut kind =
        SpectrumRuntimeKind::Issue3Ram48k(Box::new(SpectrumIssue3Ram48kRuntime::blank()));
    assert!(
        kind.export_media(PRINTER_SLOT, "png").is_err(),
        "no printer"
    );
    kind.attach_zx_printer().expect("hosts a ZX Printer");
    assert!(exports(&kind));
    let nothing = kind.export_media(PRINTER_SLOT, "png").expect_err("blank");
    assert!(nothing.to_string().contains("printed nothing"), "{nothing}");

    let mut runtime = start(SpectrumIssue3Ram48kRuntime::blank(), true, 0xFB);
    frames(&mut runtime, 20);
    assert!(runtime.export_media(PRINTER_SLOT, "pbm").is_err());
    let png = runtime.export_media(PRINTER_SLOT, "png").expect("export");
    let (width, height, pixels) = pixels(&png);
    assert_eq!((width, height), (256, ROWS as u32));
    for (at, pixel) in pixels.as_chunks::<4>().0.iter().enumerate() {
        let black = picture()[at / 8] << (at % 8) & 0x80 != 0;
        let shade = if black { 0 } else { 0xFF };
        assert_eq!(pixel, &[shade, shade, shade, 0xFF], "{at}");
    }
}

#[test]
fn the_other_machines_refuse_one() {
    assert!(SpectrumPlus3Runtime::blank().attach_zx_printer().is_err());
    let mut pentagon = Pentagon128Runtime::blank();
    let profile = pentagon.profile().clone();
    assert!(pentagon.attach_zx_printer().is_err());
    assert_eq!(pentagon.profile(), &profile);
    let save = pentagon.snapshot().expect("save");
    pentagon.restore(&save).expect("load");
    assert_eq!(pentagon.profile(), &profile, "it still exports its disks");
}

// ---- The real ROM ----------------------------------------------------------

type Session = HeadlessSession<SpectrumRuntimeKind, SpectrumSessionQueryProvider>;

fn rom(path: &str) -> Vec<u8> {
    let home = std::env::var_os("HOME").expect("HOME");
    let path = std::path::PathBuf::from(home)
        .join(".emu198x/roms")
        .join(path);
    std::fs::read(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()))
}

fn session(mut kind: SpectrumRuntimeKind) -> Session {
    kind.attach_zx_printer().expect("hosts a ZX Printer");
    let ticks = u64::from(kind.frame_halfcycles());
    HeadlessSession::new_with_query_provider(kind, ticks, SpectrumSessionQueryProvider)
}

fn press(session: &mut Session, keys: &[&str]) {
    let keys = keys.iter().map(|&key| key.to_owned()).collect();
    ScriptStep::PressKeys {
        keys,
        hold_frames: Some(4),
    }
    .execute_collect(session)
    .expect("press");
    session.run_frames(6).expect("run");
}

/// The printout, as the PNG has it: [`true`] for black.
fn page(session: &Session) -> Vec<Vec<bool>> {
    let png = session
        .machine()
        .export_media(PRINTER_SLOT, "png")
        .expect("a printout");
    let (width, _, pixels) = pixels(&png);
    pixels
        .as_chunks::<4>()
        .0
        .chunks(width as usize)
        .map(|row| row.iter().map(|pixel| pixel[0] == 0).collect())
        .collect()
}

/// Reads a line of characters, each of which must match one of the ROM's
/// shapes dot for dot.
fn text(rows: &[Vec<bool>], rom: &[u8]) -> String {
    let font = &rom[0x3D00..0x4000];
    let line: String = (0..32)
        .map(|column| {
            let cell: Vec<u8> = rows
                .iter()
                .map(|row| {
                    row[column * 8..column * 8 + 8]
                        .iter()
                        .fold(0, |byte, &black| byte << 1 | u8::from(black))
                })
                .collect();
            let code = font
                .chunks(8)
                .position(|shape| shape == cell)
                .unwrap_or_else(|| panic!("no character looks like {cell:02X?}"));
            char::from(b' ' + code as u8)
        })
        .collect();
    line.trim_end().to_owned()
}

/// The top 22 lines of the screen, which are what `COPY` prints.
fn screen(session: &Session) -> Vec<Vec<bool>> {
    (0..176u16)
        .map(|y| {
            let row = 0x4000 | (y & 0xC0) << 5 | (y & 7) << 8 | (y & 0x38) << 2;
            (0..256)
                .map(|x| session.machine().read_byte(row + x / 8) << (x % 8) & 0x80 != 0)
                .collect()
        })
        .collect()
}

const LISTING: &str = "10 LPRINT \"ZX Printer 0123456789\"\n\
    20 LPRINT CHR$ 127;\" #$%&\";TAB 20;-1.5\n\
    30 PRINT AT 3,4;\"COPY\"\n\
    40 CIRCLE 128,88,70\n\
    50 LLIST\n\
    60 COPY\n";

fn lprint_llist_and_copy(kind: SpectrumRuntimeKind, rom: &[u8]) {
    let mut session = session(kind);
    let result = SpectrumRuntimeKind::load_basic_program(&mut session, LISTING, true)
        .expect("type the program in");
    assert!(result.ran);
    session.run_frames(900).expect("run");
    let page = page(&session);
    let (listing, copy) = page.split_at(page.len() - 176);
    let lines: Vec<String> = listing.chunks(8).map(|rows| text(rows, rom)).collect();
    // A character of code 127 is a copyright sign on a Spectrum.
    assert_eq!(
        lines,
        [
            "ZX Printer 0123456789",
            "\u{7F} #$%&              -1.5",
            "  10 LPRINT \"ZX Printer 01234567",
            "89\"",
            "  20 LPRINT CHR$ 127;\" #$%&\";TAB",
            " 20;-1.5",
            "  30 PRINT AT 3,4;\"COPY\"",
            "  40 CIRCLE 128,88,70",
            "  50 LLIST",
            "  60 COPY",
        ]
    );
    let screen = screen(&session);
    assert!(screen.iter().flatten().filter(|&&dot| dot).count() > 400);
    assert!(copy == screen, "the copy is the screen, dot for dot");
}

#[test]
#[ignore = "FIXTURE: requires the genuine 48K ROM"]
fn the_rom_prints_what_basic_asks_for() {
    let rom = rom("sinclair-zx-spectrum-48k/48.rom");
    let runtime = SpectrumIssue3Ram48kRuntime::from_rom_bytes(&rom).expect("ROM");
    lprint_llist_and_copy(SpectrumRuntimeKind::Issue3Ram48k(Box::new(runtime)), &rom);
    let runtime = SpectrumIssue1Ram16kRuntime::from_rom_bytes(&rom).expect("ROM");
    lprint_llist_and_copy(SpectrumRuntimeKind::Issue1Ram16k(Box::new(runtime)), &rom);
}

/// The 128's own BASIC prints to its serial port. Sinclair's introduction to
/// it says that a ZX Printer works only in 48 BASIC.
fn prints_from_48_basic(kind: SpectrumRuntimeKind, rom: &[u8]) {
    let mut session = session(kind);
    session.run_frames(200).expect("boot");
    for _ in 0..3 {
        press(&mut session, &["caps", "6"]);
    }
    press(&mut session, &["enter"]);
    session.run_frames(100).expect("48 BASIC");
    // LPRINT "128", then COPY.
    for keys in [
        &["caps", "symbol"][..],
        &["c"],
        &["symbol", "p"],
        &["1"],
        &["2"],
        &["8"],
        &["symbol", "p"],
        &["enter"],
    ] {
        press(&mut session, keys);
    }
    session.run_frames(40).expect("print");
    let before = screen(&session);
    press(&mut session, &["z"]);
    press(&mut session, &["enter"]);
    session.run_frames(500).expect("copy");
    let page = page(&session);
    assert_eq!(text(&page[..8], rom), "128");
    assert_eq!(page.len(), 8 + 176);
    assert!(page[8..] == before, "the copy is the screen, dot for dot");
}

#[test]
#[ignore = "FIXTURE: requires the genuine 128K and +2 ROMs"]
fn a_128_prints_from_48_basic() {
    let (menu, basic) = (
        rom("sinclair-zx-spectrum-128k/128-0.rom"),
        rom("sinclair-zx-spectrum-128k/128-1.rom"),
    );
    let runtime = Spectrum128kRuntime::from_rom_bytes(&menu, &basic).expect("ROM");
    prints_from_48_basic(SpectrumRuntimeKind::Spectrum128K(Box::new(runtime)), &basic);
    let (menu, basic) = (
        rom("amstrad-zx-spectrum-plus2/plus2-0.rom"),
        rom("amstrad-zx-spectrum-plus2/plus2-1.rom"),
    );
    let runtime = SpectrumPlus2Runtime::from_rom_bytes(&menu, &basic).expect("ROM");
    prints_from_48_basic(
        SpectrumRuntimeKind::SpectrumPlus2(Box::new(runtime)),
        &basic,
    );
}
