//! `autoload_basic_tape` on the clones that show their own boot screens.
//!
//! The Scorpion's 48 BASIC and the 2068s' BASIC each draw a copyright
//! line the helper has to wait for and dismiss before it can type.
//!
//! ```text
//! cargo test -p emu198x-runtime-sinclair-zx-spectrum --test autoload_clones -- --ignored
//! ```

use std::path::PathBuf;

use emu198x_runtime_sinclair_zx_spectrum::{
    DEFAULT_TAPE_AUTOLOAD_BOOT_FRAMES, Model, SpectrumRuntimeKind, SpectrumSessionQueryProvider,
    autoload_basic_tape,
};
use emu198x_shell::machine::FamilyRuntime;
use emu198x_shell::{FirmwareImage, FirmwareSet, HeadlessSession, MediaImage, MediaKind, MediaSet};

/// A standard-speed header block naming a program `clone`, which the ROM
/// prints as it finds it.
fn tape() -> Vec<u8> {
    let mut block = vec![0x00, 0x00];
    block.extend_from_slice(b"clone     ");
    block.extend_from_slice(&[2, 0, 0, 0x80, 2, 0]);
    let parity = block.iter().fold(0, |sum, byte| sum ^ byte);
    block.push(parity);
    let mut tap = u16::try_from(block.len())
        .expect("a short block")
        .to_le_bytes()
        .to_vec();
    tap.extend(block);
    tap
}

fn finds_the_program(model: Model, dir: &str, files: &[(&'static str, &str)]) {
    let root = PathBuf::from(std::env::var_os("HOME").expect("HOME"))
        .join(".emu198x/roms")
        .join(dir);
    let images: Vec<_> = files
        .iter()
        .map(|(id, file)| (*id, std::fs::read(root.join(file)).expect("ROM image")))
        .collect();
    let mut firmware = FirmwareSet::new();
    for (id, bytes) in &images {
        firmware.push(FirmwareImage::new(*id, bytes));
    }
    let runtime = SpectrumRuntimeKind::from_firmware(model, &firmware).expect("machine");
    let frame = u64::from(runtime.frame_halfcycles());
    let mut session =
        HeadlessSession::new_with_query_provider(runtime, frame, SpectrumSessionQueryProvider);
    let tape = tape();
    let mut media = MediaSet::new();
    media.push(MediaImage::new("tape-1".to_owned(), MediaKind::Tape, &tape));
    session.prepare(&media, &[]).expect("prepare");

    autoload_basic_tape(&mut session, "tape-1", DEFAULT_TAPE_AUTOLOAD_BOOT_FRAMES)
        .expect("autoload types LOAD \"\"");

    session.run_frames(600).expect("run");
    let lines = session
        .query("screen.text.lines")
        .expect("screen text")
        .value;
    assert!(
        lines.to_string().contains("Program: clone"),
        "the ROM did not read the tape: {lines}"
    );
}

const TIMEX_2068: &[(&str, &str)] = &[
    ("timex-ts2068-rom-0", "ts2068.rom"),
    ("timex-ts2068-rom-1", "exrom.rom"),
];

#[test]
#[ignore = "FIXTURE: needs the TS2068 ROM pair — run with --ignored"]
fn autoload_reaches_basic_on_the_ts2068() {
    finds_the_program(Model::TimexTS2068, "timex-ts2068", TIMEX_2068);
}

#[test]
#[ignore = "FIXTURE: needs the TS2068 ROM pair — run with --ignored"]
fn autoload_reaches_basic_on_the_tc2068() {
    finds_the_program(Model::TimexTC2068, "timex-ts2068", TIMEX_2068);
}

#[test]
#[ignore = "FIXTURE: needs the Scorpion ROMs — run with --ignored"]
fn autoload_selects_48_basic_on_the_scorpion() {
    finds_the_program(
        Model::ScorpionZS256,
        "scorpion-zs256",
        &[
            ("scorpion-rom-0", "scorpion-0.rom"),
            ("scorpion-rom-1", "scorpion-1.rom"),
            ("scorpion-rom-2", "scorpion-2.rom"),
            ("scorpion-rom-3", "scorpion-3.rom"),
        ],
    );
}
