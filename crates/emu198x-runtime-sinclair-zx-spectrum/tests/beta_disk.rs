use emu198x_common_sinclair_zx_spectrum::Peripheral;
use emu198x_machine_pentagon_128::BetaDisk;
use emu198x_runtime_sinclair_zx_spectrum::{
    Pentagon128Runtime, ScorpionZS256Runtime, SpectrumRuntimeKind,
};
use emu198x_shell::{MachineCore, MachineError, MediaImage, MediaKind, MediaSet, ResetKind};

const DISK_A: &str = "disk-a";

fn trd() -> Vec<u8> {
    let mut image = vec![0; 655_360];
    image[0x8e3] = 0x16;
    image[0x8e7] = 0x10;
    for (index, byte) in image[..256].iter_mut().enumerate() {
        *byte = u8::try_from(index).expect("one sector");
    }
    image
}

fn scl() -> Vec<u8> {
    let mut archive = b"SINCLAIR\x01EXAMPLE C\x00\x80\x00\x01\x01".to_vec();
    archive.extend(0..=255);
    let checksum: u32 = archive.iter().map(|&byte| u32::from(byte)).sum();
    archive.extend_from_slice(&checksum.to_le_bytes());
    archive
}

fn mount(runtime: &mut impl MachineCore, bytes: &[u8], writable: bool) -> Result<(), MachineError> {
    let mut media = MediaSet::new();
    media.push(MediaImage::new(DISK_A, MediaKind::Disk, bytes).writable(writable));
    runtime.load_media(&media)
}

#[test]
fn beta_disk_mount_checks_geometry_and_protects_an_existing_disk() {
    let mut scorpion = ScorpionZS256Runtime::blank();
    let valid = trd();
    mount(&mut scorpion, &valid, false).expect("mount read-only disk");

    assert!(mount(&mut scorpion, &valid[..2048], false).is_err());
    let mut single_sided = valid;
    single_sided.truncate(327_680);
    single_sided[0x8e3] = 0x18;
    assert!(mount(&mut scorpion, &single_sided, false).is_err());
    assert!(scorpion.machine().beta.has_disk(0));
    let beta = &mut scorpion.machine_mut().beta;
    beta.write(0xff, 0x1c);
    beta.write(0x5f, 1);
    beta.write(0x1f, 0x80);
    assert_eq!(beta.read(0x7f), 0);
    assert_eq!(beta.read(0x7f), 1);

    scorpion.reset(ResetKind::Hard);
    assert!(scorpion.machine().beta.has_disk(0));
    scorpion.eject_media(DISK_A).expect("eject disk");
    assert!(!scorpion.machine().beta.has_disk(0));
}

#[test]
fn trd_with_a_sinclair_filename_remains_a_trd() {
    let mut runtime = ScorpionZS256Runtime::blank();
    let mut image = trd();
    image[..9].copy_from_slice(b"SINCLAIRC");
    mount(&mut runtime, &image, false).expect("mount a valid TRD");
    assert!(runtime.machine().beta.has_disk(0));
}

/// A disk cut off after the catalogue track and the one sector of its file.
fn short_trd(name: &[u8; 8]) -> Vec<u8> {
    let mut image = trd();
    image.truncate(4096 + 256);
    image[..8].copy_from_slice(name);
    image[8..16].copy_from_slice(b"C\x00\x80\x00\x01\x01\x00\x01");
    image[16] = 0;
    for (index, byte) in image[4096..].iter_mut().enumerate() {
        *byte = u8::try_from(index).expect("one sector");
    }
    image
}

/// Reads the first bytes of a sector on track 0.
fn read_sector(runtime: &mut ScorpionZS256Runtime, side: u8, sector: u8) -> [u8; 4] {
    let beta = &mut runtime.machine_mut().beta;
    beta.write(0xff, if side == 0 { 0x1c } else { 0x0c });
    beta.write(0x5f, sector);
    beta.write(0x1f, 0x80);
    std::array::from_fn(|_| beta.read(0x7f))
}

#[test]
fn a_trd_without_its_unused_end_mounts() {
    for name in [b"EXAMPLE ", b"SINCLAIR"] {
        let mut runtime = ScorpionZS256Runtime::blank();
        mount(&mut runtime, &short_trd(name), false).expect("mount a cut-short disk");
        assert_eq!(read_sector(&mut runtime, 0, 1), name[..4]);
        assert_eq!(read_sector(&mut runtime, 1, 1), [0, 1, 2, 3]);
        assert_eq!(read_sector(&mut runtime, 1, 2), [0; 4]);
    }
}

#[test]
fn a_trd_that_lacks_a_files_data_is_refused() {
    let mut runtime = ScorpionZS256Runtime::blank();
    let image = short_trd(b"EXAMPLE ");
    let error = mount(&mut runtime, &image[..4096], false).expect_err("no file data");
    assert!(error.to_string().contains("EXAMPLE"), "{error}");
    assert!(!runtime.machine().beta.has_disk(0));
}

#[test]
fn malformed_scl_cannot_replace_a_mounted_archive() {
    let mut runtime = ScorpionZS256Runtime::blank();
    let valid = scl();
    mount(&mut runtime, &valid, false).expect("mount the original archive");

    let mut invalid = valid.clone();
    invalid[23] = 0xff;
    let error = mount(&mut runtime, &invalid, false).expect_err("reject a changed payload");
    assert!(error.to_string().contains("bad SCL checksum"));
    assert!(mount(&mut runtime, &invalid, true).is_err());

    let beta = &mut runtime.machine_mut().beta;
    beta.write(0xff, 0x0c);
    beta.write(0x5f, 1);
    beta.write(0x1f, 0x80);
    assert_eq!(beta.read(0x7f), 0);
    assert_eq!(beta.read(0x7f), 1);
}

#[test]
fn pentagon_disk_requires_firmware_before_mounting() {
    let mut runtime = Pentagon128Runtime::blank();
    let image = trd();
    let error = mount(&mut runtime, &image, false).expect_err("missing Beta firmware");
    assert!(error.to_string().contains("pentagon-trdos-rom"));
    assert!(!runtime.machine().beta.has_disk(0));

    runtime.machine_mut().memory.set_trdos_rom(&[0xc9; 16_384]);
    mount(&mut runtime, &image, false).expect("mount with Beta firmware");
    assert!(runtime.machine().beta.has_disk(0));
}

#[test]
fn beta_disk_snapshot_preserves_index_and_the_bytes_remaining_in_a_read() {
    check_snapshot_during_read(&trd(), 0x1c);
}

#[test]
fn scl_survives_snapshot_restore_during_a_read() {
    check_snapshot_during_read(&scl(), 0x0c);
}

fn check_snapshot_during_read(media: &[u8], system_register: u8) {
    let mut runtime = ScorpionZS256Runtime::blank();
    mount(&mut runtime, media, false).expect("mount read-only disk");
    let beta = &mut runtime.machine_mut().beta;
    beta.write(0xff, system_register);
    beta.write(0x5f, 1);
    beta.write(0x1f, 0x80);
    for byte in 0..53 {
        assert_eq!(beta.read(0x7f), byte);
    }
    assert!(beta.restore_index_phase(699_993));
    let snapshot = runtime.snapshot().expect("save during the transfer");

    let mut restored = ScorpionZS256Runtime::blank();
    restored.restore(&snapshot).expect("restore the transfer");
    for machine in [&mut runtime, &mut restored] {
        let beta = &mut machine.machine_mut().beta;
        assert_eq!(beta.index_phase(), 699_993);
        assert_eq!(beta.read(0x1f) & 0x03, 0x03);
        for byte in 53..=255 {
            assert_eq!(beta.read(0x7f), byte);
        }
        assert_eq!(beta.read(0xff) & 0xc0, 0x80);
        assert_eq!(beta.read(0x1f) & 0x03, 0x00);

        beta.write(0x1f, 0x00);
        for _ in 0..7 {
            assert_eq!(beta.read(0x1f) & 0x02, 0x02);
            beta.tick_tstate();
        }
        assert_eq!(beta.read(0x1f) & 0x02, 0);

        beta.write(0x1f, 0x80);
        assert_eq!(beta.read(0x7f), 0);
        assert_eq!(beta.read(0x7f), 1);
    }
}

/// Runs the interface until it asks for a byte or ends the command.
fn wait(beta: &mut BetaDisk) -> bool {
    for _ in 0..7 * 700_000 {
        match beta.read(0xff) & 0xc0 {
            0 => beta.tick_tstate(),
            lines => return lines & 0x40 != 0,
        }
    }
    panic!("the command never ended");
}

/// Sends bytes `from` onwards of the test pattern, and ends the command.
fn finish_write(beta: &mut BetaDisk, from: u8) {
    for index in from..=255 {
        assert!(wait(beta), "a request for byte {index}");
        beta.write(0x7f, index ^ 0x5a);
    }
    assert!(!wait(beta), "the sector ends");
    assert_eq!(beta.read(0x1f), 0);
}

fn start_write(beta: &mut BetaDisk, sector: u8) {
    beta.write(0xff, 0x2c);
    beta.write(0x5f, sector);
    beta.write(0x1f, 0xa0);
}

const PLACE: usize = (16 + 4) * 256;

fn check_writes(mut fresh: impl FnMut() -> SpectrumRuntimeKind, media: &[u8]) {
    let source = media.to_vec();
    let mut runtime = fresh();
    mount(&mut runtime, media, true).expect("mount a writable disk");
    let before = runtime.export_media(DISK_A, "trd").expect("export");
    start_write(beta(&mut runtime), 5);
    finish_write(beta(&mut runtime), 0);

    let written = runtime.export_media(DISK_A, "trd").expect("export");
    let mut expected = before;
    for (index, cell) in (0..=255_u8).zip(&mut expected[PLACE..]) {
        *cell = index ^ 0x5a;
    }
    assert!(written == expected, "one sector changed");
    assert_eq!(media, source);

    // A finished write survives a save, and the disk can still be written.
    let save = runtime.snapshot().expect("save after the write");
    let mut restored = fresh();
    restored.restore(&save).expect("restore");
    assert!(restored.export_media(DISK_A, "trd").expect("export") == expected);
    assert_eq!(restored.snapshot().expect("save again"), save);

    // So does one that is under way.
    start_write(beta(&mut restored), 6);
    for index in 0..100 {
        assert!(wait(beta(&mut restored)));
        beta(&mut restored).write(0x7f, index ^ 0x5a);
    }
    let save = restored.snapshot().expect("save during the write");
    let mut resumed = fresh();
    resumed.restore(&save).expect("restore");
    for runtime in [&mut restored, &mut resumed] {
        finish_write(beta(runtime), 100);
    }
    let whole = resumed.export_media(DISK_A, "trd").expect("export");
    assert!(whole[PLACE..PLACE + 256] == whole[PLACE + 256..PLACE + 512]);
    assert_eq!(
        restored.snapshot().expect("uninterrupted"),
        resumed.snapshot().expect("resumed")
    );

    // The export is a disk like any other.
    let mut reopened = fresh();
    mount(&mut reopened, &whole, false).expect("mount the export");
    assert!(reopened.export_media(DISK_A, "trd").expect("export") == whole);
    assert!(reopened.export_media(DISK_A, "scl").is_err());
    assert!(reopened.export_media("disk-b", "trd").is_err());
    start_write(beta(&mut reopened), 5);
    assert_eq!(beta(&mut reopened).read(0x1f), 0x40, "protected by default");
    reopened.eject_media(DISK_A).expect("eject");
    assert!(reopened.export_media(DISK_A, "trd").is_err());
}

fn beta(runtime: &mut SpectrumRuntimeKind) -> &mut BetaDisk {
    match runtime {
        SpectrumRuntimeKind::Pentagon128(runtime) => &mut runtime.machine_mut().beta,
        SpectrumRuntimeKind::ScorpionZS256(runtime) => &mut runtime.machine_mut().beta,
        _ => panic!("no Beta Disk"),
    }
}

fn pentagon() -> SpectrumRuntimeKind {
    let mut runtime = Pentagon128Runtime::blank();
    runtime.machine_mut().memory.set_trdos_rom(&[0xc9; 16_384]);
    SpectrumRuntimeKind::Pentagon128(Box::new(runtime))
}

fn scorpion() -> SpectrumRuntimeKind {
    SpectrumRuntimeKind::ScorpionZS256(Box::new(ScorpionZS256Runtime::blank()))
}

#[test]
fn a_writable_trd_keeps_what_is_written_through_saves_and_export() {
    check_writes(pentagon, &trd());
    check_writes(scorpion, &trd());
}

#[test]
fn a_shortened_trd_can_be_written() {
    check_writes(scorpion, &short_trd(b"EXAMPLE "));
}

#[test]
fn a_disk_made_from_an_scl_keeps_what_is_written() {
    check_writes(scorpion, &scl());
}

#[test]
fn a_save_from_before_writes_loads_with_its_disk_protected() {
    let mut runtime = scorpion();
    mount(&mut runtime, &trd(), false).expect("mount");
    let mut save = runtime.snapshot().expect("save");
    // Version 21 ends at the index phase: no flags, and no write under way.
    assert_eq!(save[0], 28);
    save[0] = 21;
    assert_eq!(save.split_off(save.len() - 5), [0; 5]);
    let mut restored = scorpion();
    restored.restore(&save).expect("load a version 21 save");
    assert!(beta(&mut restored).has_disk(0));
    assert!(!beta(&mut restored).is_disk_writable(0));

    save[0] = 28;
    assert!(scorpion().restore(&save).is_err(), "version 28 needs them");
}
