//! Which Spectrums send a composite signal with their picture.
//!
//! The composite and television displays decode that signal. Without it they
//! can't be selected at all, so a board that loses it loses those displays.

use emu198x_runtime_sinclair_zx_spectrum::{Model, SpectrumRuntimeKind, profile_for};
use emu198x_shell::{
    FamilyRuntime, FirmwareImage, FirmwareSet, HostIo, LatestFrameCapture, MachineCore,
    NullAudioSink, NullTraceSink,
};

/// Every board with a 6C ULA, whose electrical levels are the ones modelled.
const WITH_SIGNAL: [Model; 14] = [
    Model::SpectrumIssue3Ram16kPal,
    Model::SpectrumIssue3Ram48kPal,
    Model::SpectrumIssue3BRam16kPal,
    Model::SpectrumIssue3BRam48kPal,
    Model::SpectrumIssue4ARam16kPal,
    Model::SpectrumIssue4ARam48kPal,
    Model::SpectrumIssue4BRam16kPal,
    Model::SpectrumIssue4BRam48kPal,
    Model::SpectrumIssue5Ula6c001e6Ram16kPal,
    Model::SpectrumIssue5Ula6c001e6Ram48kPal,
    Model::SpectrumIssue5Ula6c001e7Ram16kPal,
    Model::SpectrumIssue5Ula6c001e7Ram48kPal,
    Model::SpectrumIssue6ARam16kPal,
    Model::SpectrumIssue6ARam48kPal,
];

/// The board running a ROM that only loops.
fn runtime(model: Model) -> SpectrumRuntimeKind {
    let mut rom = [0; 16384];
    rom[..4].copy_from_slice(&[0xf3, 0xc3, 1, 0]); // DI; JP 1
    let exrom = [0; 8192];
    let profile = profile_for(model);
    let mut firmware = FirmwareSet::new();
    for requirement in profile.firmware.iter().filter(|rom| !rom.optional) {
        let image: &[u8] = if requirement.id.as_ref() == "timex-ts2068-rom-1" {
            &exrom
        } else {
            &rom
        };
        firmware.push(FirmwareImage::new(requirement.id.clone(), image));
    }
    SpectrumRuntimeKind::from_firmware(model, &firmware).expect("synthetic firmware")
}

#[test]
fn every_board_with_a_6c_ula_sends_a_composite_signal_and_no_other_does() {
    let mut wrong = Vec::new();
    for model in Model::ALL {
        let mut machine = runtime(model);
        let mut frames = LatestFrameCapture::default();
        machine
            .run_frame(&mut HostIo {
                input_events: &[],
                frame_sink: &mut frames,
                audio_sink: &mut NullAudioSink,
                trace_sink: &mut NullTraceSink,
            })
            .expect("a frame");
        let frame = frames.frame().expect("a picture");
        let has_signal = frame.signal.is_some();
        if has_signal != WITH_SIGNAL.contains(&model) {
            wrong.push(format!("{}: signal {has_signal}", model.display_name()));
        }
        if let Some(signal) = &frame.signal {
            assert_eq!(
                signal.codes.len(),
                frame.width as usize * frame.height as usize,
                "{}: one code for each pixel",
                model.display_name()
            );
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
