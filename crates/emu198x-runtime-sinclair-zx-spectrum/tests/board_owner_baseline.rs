//! Original native output from 77440f443 and independent snow-fixed saves from
//! ffe704759, both captured before physical owner extraction. Full frames include
//! timestamps, dimensions, palette, pixels and audio sample bits. Synthetic
//! firmware is DI; JP with patterned display RAM. Preserve both immutable sets;
//! only envelope metadata, physical board tags and the new Beta phase are normalized.
//! Amstrad v20 adds physical WAIT state and rejects v19: its old byte-preservation
//! assertion is replaced by that approved boundary, while every frozen native
//! output comparison and exact current continuation remains enforced.
//! The TS2068's 32-line top border was drawn 16 rows above the screen when these
//! were captured. It is moved back up before comparing, and nothing else is.
use emu198x_runtime_sinclair_zx_spectrum::{
    Model, SpectrumLiveAccess, SpectrumRuntimeKind, profile_for,
};
use emu198x_shell::{
    AudioCapture, FamilyRuntime, FirmwareImage, FirmwareSet, HostIo, LatestFrameCapture,
    MachineCore, NullTraceSink,
};

fn runtime(model: Model) -> SpectrumRuntimeKind {
    let mut rom = [0; 16384];
    // DI; jump to self. Rendering and sound remain live while the CPU runs.
    rom[..4].copy_from_slice(&[0xf3, 0xc3, 1, 0]);
    let exrom = [0; 8192];
    let profile = profile_for(model);
    let mut firmware = FirmwareSet::new();
    for requirement in profile.firmware.iter().filter(|rom| !rom.optional) {
        let id = requirement.id.as_ref();
        firmware.push(FirmwareImage::new(
            requirement.id.clone(),
            if id == "timex-ts2068-rom-1" {
                &exrom
            } else {
                &rom
            },
        ));
    }
    SpectrumRuntimeKind::from_firmware(model, &firmware).expect("synthetic firmware")
}
type Output = (u64, u32, u32, Vec<u8>, Option<Vec<u32>>, Vec<u32>);
fn frame(r: &mut SpectrumRuntimeKind) -> Output {
    let mut pixels = LatestFrameCapture::default();
    let mut audio = AudioCapture::default();
    r.run_frame(&mut HostIo {
        input_events: &[],
        frame_sink: &mut pixels,
        audio_sink: &mut audio,
        trace_sink: &mut NullTraceSink,
    })
    .expect("native boundary");
    assert_eq!(pixels.frames_seen(), 1);
    let f = pixels.frame().expect("frame");
    (
        f.timestamp.get(),
        f.width,
        f.height,
        f.pixels.clone(),
        f.palette.clone(),
        audio
            .audio()
            .expect("audio")
            .samples
            .iter()
            .map(|s| s.to_bits())
            .collect(),
    )
}
fn run_on_test_stack(test: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(16 * 1024 * 1024)
        .spawn(test)
        .expect("test thread")
        .join()
        .expect("test result");
}

#[derive(serde::Deserialize)]
struct Baseline {
    source_commit: String,
    cases: Vec<Case>,
}

#[derive(serde::Deserialize)]
struct Case {
    id: String,
    profile: String,
    mode: u8,
    phase: u32,
    state_sha256: String,
    frames_sha256: String,
    final_sha256: String,
}

fn sha256(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn assert_hash(bytes: &[u8], expected: &str, id: &str, field: &str) {
    assert_eq!(sha256(bytes), expected, "{id}: {field}");
}

const TS2068_ROW: usize = 704;
const TS2068_PIXELS: usize = TS2068_ROW * 296;

/// Puts the TS2068's top border back where the captures have it.
fn detach_top_border(pixels: &mut [u8]) {
    let row = pixels.len() / 296;
    assert!(pixels[..16 * row].iter().all(|&byte| byte == 0));
    pixels.copy_within(16 * row..48 * row, 0);
    pixels[32 * row..48 * row].fill(0);
}

/// As [`detach_top_border`], for the framebuffer inside a save.
fn detach_saved_top_border(save: &mut [u8]) {
    let length = postcard::to_allocvec(&TS2068_PIXELS).expect("length prefix");
    let mut at = (0..save.len() - TS2068_PIXELS).filter(|&at| save[at..].starts_with(&length));
    let start = at.next().expect("saved framebuffer") + length.len();
    assert_eq!(at.next(), None, "one framebuffer in a save");
    detach_top_border(&mut save[start..start + TS2068_PIXELS]);
}

/// Puts an empty Interface 1 back as it was saved before v26: a blank 8 KB ROM,
/// then eight drives. The 48K, 128K and +2 machines have one.
fn old_interface1(save: &[u8]) -> Vec<u8> {
    // Not attached, no ROM, not paged.
    let mut new = vec![0, 0, 0];
    new.extend([0, 0, 0, 0, 8, 8, 0xFF, 0].repeat(8));
    let mut old = vec![0];
    old.extend(postcard::to_allocvec(&vec![0_u8; 8192]).expect("blank ROM"));
    old.push(0);
    old.extend([0, 0, 0, 0, 0, 0, 15, 15].repeat(8));

    let mut at = (0..=save.len() - new.len()).filter(|&at| save[at..].starts_with(&new));
    let start = at.next().expect("an empty Interface 1");
    assert_eq!(at.next(), None, "one Interface 1 in a save");
    [&save[..start], &old, &save[start + new.len()..]].concat()
}

// v20 adds a physical-board enum immediately before the old machine body.
// v21 appends the Beta spindle phase, v26 changes the empty Interface 1, v27
// appends the empty ROM cartridge socket, and v28 appends the Beta write state.
// All other saved bytes remain pinned.
fn legacy_metadata(
    bytes: &[u8],
    runtime: &SpectrumRuntimeKind,
    model: Model,
    old_profile: &str,
) -> Vec<u8> {
    let beta_phase = match runtime {
        SpectrumRuntimeKind::Pentagon128(r) => Some(r.machine().beta.index_phase()),
        SpectrumRuntimeKind::ScorpionZS256(r) => Some(r.machine().beta.index_phase()),
        _ => None,
    };
    if let Some(phase) = beta_phase {
        assert_eq!(bytes.first(), Some(&28));
        // No disk may be written, and no write is under way.
        let added = postcard::to_allocvec(&(phase, [false; 4], None::<u8>))
            .expect("saved phase and write state");
        let mut legacy = bytes
            .strip_suffix(added.as_slice())
            .expect("Beta phase prefix boundary")
            .to_vec();
        legacy[0] = 19;
        return legacy;
    }
    if model.physical_board().is_none() {
        let mut legacy = bytes.to_vec();
        if legacy[0] == 27 {
            assert_eq!(legacy.pop(), Some(0), "no ROM cartridge");
            legacy[0] = 19;
            return old_interface1(&legacy);
        }
        return legacy;
    }
    type Prefix = (u32, String, emu198x_shell::MachineTime, [u8; 8]);
    let ((version, profile, time, keys), body) =
        postcard::take_from_bytes::<Prefix>(bytes).expect("current envelope prefix");
    assert_eq!(version, 27);
    let (&no_cartridge, body) = body.split_last().expect("ROM cartridge socket");
    assert_eq!(no_cartridge, 0);
    assert_eq!(profile, model.profile_id());
    let (board, old_body) = postcard::take_from_bytes::<
        emu198x_common_sinclair_zx_spectrum_48k_class::PhysicalBoard,
    >(body)
    .expect("independent physical board tag");
    assert_eq!(Some(board), model.physical_board());
    let mut legacy =
        postcard::to_allocvec(&(19_u32, old_profile, time, keys)).expect("old metadata");
    legacy.extend_from_slice(old_body);
    old_interface1(&legacy)
}

#[test]
fn original_profiles_keep_frozen_native_output_and_exact_continuation() {
    run_on_test_stack(|| {
        let baseline: Baseline = serde_json::from_str(include_str!(
            "fixtures/physical_boards/pre_split_77440f443.json"
        ))
        .expect("frozen pre-split manifest");
        assert_eq!(
            baseline.source_commit,
            "77440f4435ffd4700696a0e56f2050d71827a39b"
        );
        assert_eq!(baseline.cases.len(), 192);
        let snow_baseline: Baseline = serde_json::from_str(include_str!(
            "fixtures/physical_boards/pre_split_ffe704759.json"
        ))
        .expect("independently captured snow-fixed baseline");
        assert_eq!(
            snow_baseline.source_commit,
            "ffe704759803b7dddd0d82f022cf727c68b465ef"
        );
        assert_eq!(snow_baseline.cases.len(), 192);
        for (old, new) in baseline.cases.iter().zip(&snow_baseline.cases) {
            assert_eq!(
                (&old.id, &old.profile, old.mode, old.phase),
                (&new.id, &new.profile, new.mode, new.phase)
            );
            assert_eq!(
                old.frames_sha256, new.frames_sha256,
                "{}: preserve original native output",
                old.id
            );
        }
        let baseline = snow_baseline;

        let mut exercised = std::collections::BTreeSet::new();
        let mut routed = std::collections::BTreeSet::new();
        let mut comparisons = 0;
        let mut amstrad_boundaries = 0;

        for case in baseline.cases {
            assert!(exercised.insert(case.id.clone()), "duplicate frozen case");
            let models: Vec<_> = Model::ALL
                .into_iter()
                .filter(|model| match case.profile.as_str() {
                    "sinclair-zx-spectrum-16k-pal" => {
                        model.physical_board().is_some_and(|b| {
                            b.ula_family()
                                == emu198x_common_sinclair_zx_spectrum_48k_class::UlaRevision::Ferranti6C
                        }) && model.ram_kib() == Some(16)
                    }
                    "sinclair-zx-spectrum-48k-pal" | "sinclair-zx-spectrum-plus-pal" => {
                        model.physical_board().is_some_and(|b| {
                            b.ula_family()
                                == emu198x_common_sinclair_zx_spectrum_48k_class::UlaRevision::Ferranti6C
                        }) && model.ram_kib() == Some(48)
                    }
                    "sinclair-zx-spectrum-48k-issue1-pal" => {
                        model.physical_board()
                            == Some(emu198x_common_sinclair_zx_spectrum_48k_class::PhysicalBoard::Issue1)
                    }
                    "sinclair-zx-spectrum-48k-issue2-pal" => {
                        model.physical_board()
                            == Some(emu198x_common_sinclair_zx_spectrum_48k_class::PhysicalBoard::Issue2)
                    }
                    profile => model.profile_id() == profile,
                })
                .collect();
            assert!(
                !models.is_empty(),
                "{}: every original case needs an explicit route",
                case.id
            );
            for model in models {
                comparisons += 1;
                routed.insert((model.profile_id(), case.mode, case.phase));
                let mut r = runtime(model);
                for addr in 0x4000_u16..0x8000 {
                    r.write_byte(addr, (addr as u8).wrapping_mul(17) ^ 0x5a);
                }
                r.port_write(0xff, case.mode | 0x28);
                for (reg, value) in [(0, 24), (1, 0), (7, 0x3e), (8, 15)] {
                    r.port_write(0xf5, reg);
                    r.port_write(0xf6, value);
                    r.port_write(0xfffd, reg);
                    r.port_write(0xbffd, value);
                }
                r.port_write(0xfe, 0x12);
                frame(&mut r);
                frame(&mut r);
                if case.phase > 0 {
                    assert_eq!(
                        r.profile_cycles(case.phase).expect("partial phase").ticks,
                        u64::from(case.phase)
                    );
                }
                let state = r.snapshot().expect("initial state");
                let matching_old_population = !(model.ram_kib() == Some(16)
                    && model.physical_board().is_some_and(|b| {
                        b.ula_family()
                            == emu198x_common_sinclair_zx_spectrum_48k_class::UlaRevision::Ferranti5C
                    }));
                let amstrad_wait_boundary = matches!(
                    model,
                    Model::SpectrumPlus2A | Model::SpectrumPlus2B | Model::SpectrumPlus3
                );
                let expected_amstrad_version = if model == Model::SpectrumPlus3 {
                    29
                } else {
                    20
                };
                if amstrad_wait_boundary {
                    amstrad_boundaries += 1;
                    let (version, _) =
                        postcard::take_from_bytes::<u32>(&state).expect("Amstrad version prefix");
                    assert_eq!(
                        version, expected_amstrad_version,
                        "{}: physical WAIT state",
                        case.id
                    );
                    let mut rejected = state.clone();
                    rejected[0] = 19;
                    let error = r.restore(&rejected).expect_err("v19 rejects before decode");
                    assert!(error.to_string().contains(&format!(
                        "unsupported snapshot version 19; expected {expected_amstrad_version}"
                    )));
                    assert_eq!(r.snapshot().expect("atomic v19 rejection"), state);
                } else if matching_old_population {
                    let mut save = legacy_metadata(&state, &r, model, &case.profile);
                    if model == Model::TimexTS2068 {
                        detach_saved_top_border(&mut save);
                    }
                    assert_hash(
                        &save,
                        &case.state_sha256,
                        &case.id,
                        "initial save body with original metadata",
                    );
                }
                let mut restored = runtime(model);
                restored
                    .restore(&state)
                    .expect("restore frozen-equivalent state");
                assert_eq!(
                    restored.snapshot().expect("restored bytes"),
                    state,
                    "{}: exact round trip",
                    case.id
                );
                let mut frames = [frame(&mut r), frame(&mut r)];
                let resumed = [frame(&mut restored), frame(&mut restored)];
                assert_eq!(resumed, frames, "{}: first resumed native output", case.id);
                if model == Model::TimexTS2068 {
                    for output in &mut frames {
                        detach_top_border(&mut output.3);
                    }
                }
                assert_hash(
                    &postcard::to_allocvec(&frames).expect("native outputs"),
                    &case.frames_sha256,
                    &case.id,
                    "complete native output",
                );
                let final_state = r.snapshot().expect("final state");
                if amstrad_wait_boundary {
                    let (version, _) = postcard::take_from_bytes::<u32>(&final_state)
                        .expect("continued Amstrad version");
                    assert_eq!(
                        version, expected_amstrad_version,
                        "{}: continued physical WAIT state",
                        case.id
                    );
                } else if matching_old_population {
                    let mut save = legacy_metadata(&final_state, &r, model, &case.profile);
                    if model == Model::TimexTS2068 {
                        detach_saved_top_border(&mut save);
                    }
                    assert_hash(
                        &save,
                        &case.final_sha256,
                        &case.id,
                        "final save body with original metadata",
                    );
                }
                assert_eq!(
                    restored.snapshot().expect("resumed final state"),
                    final_state,
                    "{}: resumed final state",
                    case.id
                );
            }
        }
        assert_eq!(amstrad_boundaries, 24, "every Amstrad mode/phase boundary");
        assert_eq!(exercised.len(), 192);
        assert_eq!(comparisons, 352);
        assert_eq!(
            routed.len(),
            296,
            "every current board/RAM/mode/phase input"
        );
    });
}
