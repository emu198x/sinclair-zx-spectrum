//! A program typed in one go arrives whole, through the real ROMs
//! (emu198x/emu198x#3211).

use emu198x_runtime_sinclair_zx_spectrum::SpectrumRuntimeKind;
use emu198x_shell::{
    FamilyRuntime, FirmwareOverrides, HeadlessSession, ScriptObservation, ScriptStep, build_variant,
};

/// A number and the text that follows it.
type Line = (u16, String);

/// Long lines, each followed by one that used to lose its first characters.
/// The last ones go in ahead of the rest, so BASIC has to move the program.
/// `rem` and `assign` are what to type for `REM` and for `LET`.
fn program(rem: &str, assign: &str) -> Vec<Line> {
    let remark = |text: &str| format!("{rem}{text}");
    let expression = |length: usize| format!("{assign}A=B{}", "+C-D*E".repeat(length / 6));
    vec![
        (10, remark("ZQFIRST")),
        (20, expression(96)),
        (30, remark("ZQAFTERLONG")),
        (40, expression(48)),
        (50, remark("ZQAFTERHALF")),
        (60, remark(&"ZQVERYLONG".repeat(20))),
        (2, remark("ZQINSERTED")),
        (5, expression(96)),
        (7, remark("ZQLAST")),
    ]
}

/// A `REM` line as BASIC keeps it: number, length, token, then the text.
fn stored(number: u16, text: &str) -> Vec<u8> {
    let [high, low] = number.to_be_bytes();
    let [length, page] = u16::try_from(text.len() + 2)
        .expect("short line")
        .to_le_bytes();
    [&[high, low, length, page, 0xEA], text.as_bytes(), b"\r"].concat()
}

/// Boots `model`, runs `steps`, types `program` and returns the lines lost.
fn lost(model: &str, steps: Vec<ScriptStep>, program: Vec<Line>) -> Vec<Line> {
    let model = SpectrumRuntimeKind::model_from_id(model).expect("model");
    let runtime = build_variant::<SpectrumRuntimeKind>(model, &FirmwareOverrides::none())
        .expect("system ROM");
    let ticks = runtime.native_frame_ticks();
    let mut session = HeadlessSession::new(runtime, ticks);
    session.run_frames(300).expect("boots");
    for step in steps {
        step.execute_collect(&mut session).expect("step");
    }
    let text = program
        .iter()
        .map(|(number, text)| format!("{number}{text}\n"))
        .collect();
    type_text(text, 300)
        .execute_collect(&mut session)
        .expect("types");

    let memory = (ScriptStep::MemoryRead {
        addr: 0,
        len: 0x1_0000,
    })
    .execute_collect(&mut session)
    .expect("reads");
    let Some(ScriptObservation::MemoryRead { bytes, .. }) = memory else {
        panic!("no memory came back");
    };
    program
        .into_iter()
        .filter(|(_, text)| text.contains("ZQ"))
        .filter(|(number, text)| {
            let line = stored(*number, &text[text.find("ZQ").expect("marked")..]);
            !bytes.windows(line.len()).any(|window| window == line)
        })
        .collect()
}

fn type_text(text: String, settle: u32) -> ScriptStep {
    ScriptStep::TypeString {
        text,
        hold_frames: None,
        settle_frames: Some(settle),
    }
}

#[test]
#[ignore = "FIXTURE: needs the 48K ROM in ~/.emu198x/roms — run with --ignored"]
fn a_program_typed_into_48k_basic_arrives_whole() {
    // E is REM and L is LET at the start of a statement.
    let lost = lost("spectrum_issue3_48k", Vec::new(), program("E", "L"));
    assert!(lost.is_empty(), "lost or damaged: {lost:?}");
}

#[test]
#[ignore = "FIXTURE: needs the 128K ROMs in ~/.emu198x/roms — run with --ignored"]
fn a_program_typed_into_128_basic_arrives_whole() {
    let choose_128_basic = vec![
        ScriptStep::PressKey {
            key: "Down".into(),
            hold_frames: None,
        },
        ScriptStep::RunFrames { frames: 20 },
        type_text("\n".into(), 150),
    ];
    let lost = lost("spectrum_128k", choose_128_basic, program(" REM ", " LET "));
    assert!(lost.is_empty(), "lost or damaged: {lost:?}");
}
