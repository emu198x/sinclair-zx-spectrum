//! ZX ROM cartridges in an Interface 2.
//!
//! The cartridge replaces the Spectrum's ROM for as long as it is plugged in
//! (*Sinclair ZX Interface 1, Interface 2 and Microdrive Service Manual*,
//! §1.3) and runs when the computer is switched on (*ZX Interface 2*
//! instruction card, "ROM Software Cartridges"). The 128's own service manual
//! (§1.4.1) gives it the same external ROM select input as the 48K, and
//! disabling its one ROM chip disables both of its 16 KB ROMs.

mod common;

use emu198x_runtime_sinclair_zx_spectrum::{
    Model, Pentagon128Runtime, ROM_CARTRIDGE_SLOT, Spectrum128kRuntime,
    SpectrumIssue1Ram16kRuntime, SpectrumIssue3Ram48kRuntime, SpectrumMachine,
    SpectrumPlus2Runtime, SpectrumPlus3Runtime, SpectrumRuntime, profile_for,
};
use emu198x_shell::{
    HostIo, MachineCore, MachineError, MediaImage, MediaKind, MediaSet, NullAudioSink,
    NullFrameSink, NullTraceSink, ResetKind,
};

/// What the cartridge's program leaves at `$5C00`, in RAM on every model.
const RESULT: u16 = 0x5C00;

/// A cartridge that stores `$5A`, the byte it reads from its own `$3FFF`, and
/// the byte it reads back after trying to write to itself. On a 128 it first
/// selects the 48 BASIC ROM, which must make no difference.
fn cartridge() -> Vec<u8> {
    let mut image = vec![0; 0x4000];
    let program = [
        0xF3, // DI
        0x01, 0xFD, 0x7F, // LD BC,$7FFD
        0x3E, 0x10, // LD A,$10
        0xED, 0x79, // OUT (C),A
        0x21, 0x00, 0x5C, // LD HL,$5C00
        0x36, 0x5A, // LD (HL),$5A
        0x23, // INC HL
        0x3A, 0xFF, 0x3F, // LD A,($3FFF)
        0x77, // LD (HL),A
        0x23, // INC HL
        0x32, 0x00, 0x20, // LD ($2000),A
        0x3A, 0x00, 0x20, // LD A,($2000)
        0x77, // LD (HL),A
        0x18, 0xFE, // JR $
    ];
    image[..program.len()].copy_from_slice(&program);
    image[0x3FFF] = 0xC3;
    image[0x2000] = 0x3C;
    image
}

fn load(
    runtime: &mut impl MachineCore,
    slot: &'static str,
    kind: MediaKind,
    bytes: &[u8],
) -> Result<(), MachineError> {
    let mut media = MediaSet::new();
    media.push(MediaImage::new(slot, kind, bytes));
    runtime.load_media(&media)
}

fn insert(runtime: &mut impl MachineCore, bytes: &[u8]) -> Result<(), MachineError> {
    load(runtime, ROM_CARTRIDGE_SLOT, MediaKind::Cartridge, bytes)
}

fn frame(runtime: &mut impl MachineCore) {
    runtime
        .run_frame(&mut HostIo {
            input_events: &[],
            frame_sink: &mut NullFrameSink,
            audio_sink: &mut NullAudioSink,
            trace_sink: &mut NullTraceSink,
        })
        .expect("run a frame");
}

fn result<M: SpectrumMachine>(runtime: &SpectrumRuntime<M>) -> [u8; 3] {
    [0, 1, 2].map(|i| runtime.machine().read_byte(RESULT + i))
}

fn runs_in_place_of_the_rom<M: SpectrumMachine>(mut runtime: SpectrumRuntime<M>) {
    frame(&mut runtime);
    assert_eq!(result(&runtime), [0; 3], "the machine's own ROM is blank");

    insert(&mut runtime, &cartridge()).expect("insert the cartridge");
    frame(&mut runtime);
    assert_eq!(result(&runtime), [0x5A, 0xC3, 0x3C]);
    assert_eq!(runtime.machine().read_byte(0x3FFF), 0xC3);

    for address in RESULT..RESULT + 3 {
        runtime.machine_mut().write_byte(address, 0);
    }
    runtime.reset(ResetKind::Hard);
    frame(&mut runtime);
    assert_eq!(result(&runtime), [0x5A, 0xC3, 0x3C], "a reset restarts it");

    for address in RESULT..RESULT + 3 {
        runtime.machine_mut().write_byte(address, 0);
    }
    runtime
        .eject_media(ROM_CARTRIDGE_SLOT)
        .expect("eject the cartridge");
    assert_eq!(runtime.machine().z80_registers().pc, 0);
    frame(&mut runtime);
    assert_eq!(result(&runtime), [0; 3], "back to the machine's own ROM");
    assert_eq!(runtime.machine().read_byte(0x3FFF), 0);
}

#[test]
fn a_cartridge_runs_in_place_of_the_rom() {
    runs_in_place_of_the_rom(SpectrumIssue1Ram16kRuntime::blank());
    runs_in_place_of_the_rom(SpectrumIssue3Ram48kRuntime::blank());
    runs_in_place_of_the_rom(Spectrum128kRuntime::blank());
    runs_in_place_of_the_rom(SpectrumPlus2Runtime::blank());
}

#[test]
fn a_refused_image_changes_nothing() {
    let mut runtime = SpectrumIssue3Ram48kRuntime::blank();
    insert(&mut runtime, &cartridge()).expect("insert the cartridge");
    frame(&mut runtime);
    let before = runtime.snapshot().expect("save");
    for length in [0, 0x2000, 0x3FFF, 0x4001, 0x8000] {
        assert!(matches!(
            insert(&mut runtime, &vec![0; length]),
            Err(MachineError::InvalidMedia { .. })
        ));
    }
    assert_eq!(runtime.snapshot().expect("save"), before);
}

/// The Interface 2 switches off the Interface 1's ROM as well as the
/// Spectrum's (service manual §1.1.3), so the cartridge's own `$0008` runs.
#[test]
fn a_cartridge_wins_over_an_interface_1() {
    let mut runtime = SpectrumIssue3Ram48kRuntime::blank();
    let store = |value| [0x3E, value, 0x32, 0x00, 0x5C, 0x18, 0xFE];
    let mut shadow = vec![0; 0x2000];
    shadow[8..15].copy_from_slice(&store(0x11));
    runtime.attach_interface1(&shadow).expect("8 KB ROM");
    let mut image = vec![0; 0x4000];
    image[..2].copy_from_slice(&[0xF3, 0xCF]); // DI; RST 8
    image[8..15].copy_from_slice(&store(0x22));
    insert(&mut runtime, &image).expect("insert the cartridge");
    frame(&mut runtime);
    assert!(
        runtime.machine().interface1.is_paged(),
        "RST 8 paged the Interface 1 in"
    );
    assert_eq!(runtime.machine().read_byte(RESULT), 0x22);
}

#[test]
fn a_cartridge_and_a_multiface_or_divmmc_refuse_each_other() {
    let blank = vec![0; 0x2000];
    let mut runtime = SpectrumIssue3Ram48kRuntime::blank();
    insert(&mut runtime, &cartridge()).expect("insert the cartridge");
    assert!(runtime.attach_multiface(&blank).is_err());
    assert!(runtime.attach_divmmc(&blank).is_err());
    runtime.eject_media(ROM_CARTRIDGE_SLOT).expect("eject");

    runtime.attach_multiface(&blank).expect("8 KB ROM");
    let error = insert(&mut runtime, &cartridge()).expect_err("a Multiface is in");
    assert!(error.to_string().contains("Multiface"), "{error}");

    let mut runtime = Spectrum128kRuntime::blank();
    runtime.attach_divmmc(&blank).expect("8 KB EEPROM");
    let error = insert(&mut runtime, &cartridge()).expect_err("a DivMMC is in");
    assert!(error.to_string().contains("DivMMC"), "{error}");
}

#[test]
fn a_save_carries_its_cartridge() {
    let mut runtime = Spectrum128kRuntime::blank();
    insert(&mut runtime, &cartridge()).expect("insert the cartridge");
    runtime.machine_mut().advance_tstates(20);
    let save = runtime.snapshot().expect("save");
    let empty = Spectrum128kRuntime::blank().snapshot().expect("save");

    let mut restored = Spectrum128kRuntime::blank();
    restored.restore(&save).expect("load");
    assert_eq!(restored.snapshot().expect("save"), save);
    frame(&mut restored);
    frame(&mut runtime);
    assert_eq!(result(&restored), [0x5A, 0xC3, 0x3C]);
    assert_eq!(
        restored.snapshot().expect("save"),
        runtime.snapshot().expect("save")
    );

    restored.restore(&empty).expect("load");
    assert_eq!(restored.machine().read_byte(0x3FFF), 0, "none in that save");
}

#[test]
fn saves_from_before_cartridges_still_load() {
    let mut runtime = SpectrumIssue3Ram48kRuntime::blank();
    runtime.machine_mut().write_byte(RESULT, 0x77);
    let mut save = runtime.snapshot().expect("save");
    assert_eq!((save[0], save.pop()), (27, Some(0)), "no cartridge");
    save[0] = 26;

    let mut restored = SpectrumIssue3Ram48kRuntime::blank();
    insert(&mut restored, &cartridge()).expect("insert the cartridge");
    restored.restore(&save).expect("load a version 26 save");
    assert_eq!(restored.machine().read_byte(RESULT), 0x77);
    assert_eq!(
        restored.machine().read_byte(0x3FFF),
        0,
        "the socket is empty"
    );

    save[0] = 27;
    restored
        .restore(&save)
        .expect_err("version 27 says whether there is a cartridge");
}

/// The slot is offered on exactly the models that take a cartridge. The +2A,
/// +2B and +3 changed the expansion port, and no source gives the clones one.
#[test]
fn only_the_sinclair_boards_and_the_plus_2_have_the_slot() {
    for model in Model::ALL {
        let offered = profile_for(model)
            .media_slots
            .iter()
            .any(|slot| slot.id == ROM_CARTRIDGE_SLOT && slot.kind == MediaKind::Cartridge);
        let expected = model.physical_board().is_some()
            || matches!(model, Model::Spectrum128KPal | Model::SpectrumPlus2);
        assert_eq!(offered, expected, "{model:?}");
    }
    for result in [
        insert(&mut SpectrumPlus3Runtime::blank(), &cartridge()),
        insert(&mut Pentagon128Runtime::blank(), &cartridge()),
    ] {
        assert!(matches!(
            result,
            Err(MachineError::UnsupportedMediaKind { .. })
        ));
    }
}

/// Runs Sinclair's Jetpac cartridge to its title page. The expected screen is
/// this emulator's own output, looked at once: the game's picture with "PRESS
/// KEY TO START" under it.
#[test]
#[ignore = "FIXTURE: set EMU198X_SPECTRUM_ROM_CARTRIDGE to a 16 KB dump of the Jetpac cartridge"]
fn jetpac_reaches_its_title_page() {
    let path = std::env::var_os("EMU198X_SPECTRUM_ROM_CARTRIDGE")
        .expect("EMU198X_SPECTRUM_ROM_CARTRIDGE names a Jetpac cartridge dump");
    let image = std::fs::read(path).expect("read the cartridge");
    assert_eq!(
        common::sha256_hex(&image),
        "d243478222d58beb4f8fc5b9ef1c1d60efdd636f350fc89ad315256be1c50c75"
    );
    let mut runtime = SpectrumIssue1Ram16kRuntime::blank();
    insert(&mut runtime, &image).expect("insert the cartridge");
    for _ in 0..150 {
        frame(&mut runtime);
    }
    let screen: Vec<u8> = (0x4000..0x5B00)
        .map(|address| runtime.machine().read_byte(address))
        .collect();
    assert_eq!(
        common::sha256_hex(&screen),
        "210c3042c438c0e011f8341dba9670b54a15fa9ec62d629790e9ebaf4f108a94"
    );
}
