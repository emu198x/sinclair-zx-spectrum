// Included in snapshot.rs to reuse the clocked sector fixtures.

/// Give each byte request a fixed answer, note when it came, and return the
/// result with every byte read.
fn finish_rotating_command(runtime: &mut SpectrumPlus3Runtime) -> (Vec<u32>, Vec<u8>) {
    let machine = runtime.machine_mut();
    let (mut times, mut bytes) = (Vec::new(), Vec::new());
    for elapsed in 0..3_000_000 {
        let status = machine.fdc.read_status();
        if status == 0x80 {
            return (times, bytes);
        }
        if status & 0x80 != 0 {
            times.push(elapsed);
            if status & 0x40 != 0 {
                bytes.push(machine.fdc.read_data());
            } else {
                machine.fdc.write_data(8);
            }
            continue;
        }
        machine.advance_tstates(1);
    }
    panic!("command did not finish");
}

/// Commands whose waits version 29 added, for sectors 7 and 8 of a track.
const ROTATING_COMMANDS: [&[u8]; 6] = [
    &[0x4c, 0, 7, 3, 7, 1, 8, 0x2a, 0xff],
    &[0x42, 0, 7, 3, 7, 1, 2, 0x2a, 0xff],
    &[0x51, 0, 7, 3, 7, 1, 8, 0x2a, 1],
    &[0x45, 0, 7, 3, 7, 1, 8, 0x2a, 0xff],
    &[0x49, 0, 7, 3, 7, 1, 8, 0x2a, 0xff],
    &[0x4d, 0, 1, 2, 0x2a, 0xe5],
];

/// A turning, writable track of sectors 7 and 8, with the mark the command
/// looks for.
fn rotating_fixture(motor_first: bool, command: &[u8]) -> SpectrumPlus3Runtime {
    let (template, _, _) = read_id_native_fixture("later-read");
    let mut image = template.machine().fdc.disk_for_export(0).expect("image").clone();
    for sector in &mut image.tracks[0][0].sectors {
        sector.st2 = if command[0] == 0x4c { 0x40 } else { 0 };
    }
    let mut runtime = SpectrumPlus3Runtime::blank();
    let fdc = &mut runtime.machine_mut().fdc;
    fdc.insert_disk_with_writable(0, image, true);
    fdc.set_ready(0, true);
    if motor_first {
        runtime.machine_mut().port_write(0x1ffd, 8);
    }
    send_fdc_command(&mut runtime, &[3, 0xdf, 3]);
    runtime
}

#[test]
fn plus3_snapshot_resumes_every_wait_for_the_disk_to_turn() {
    for command in ROTATING_COMMANDS {
        // During head load, then while the disk turns.
        for checkpoint in [5_000, 100_000] {
            let mut live = rotating_fixture(true, command);
            // Just past the first ID, so that no command is served at once.
            live.machine_mut().advance_tstates(200_000);
            send_fdc_command(&mut live, command);
            live.machine_mut().advance_tstates(checkpoint);
            assert_eq!(live.machine().fdc.read_status(), 0x30, "{command:x?}");
            let saved = live.snapshot().expect("save during the wait");
            assert_eq!(saved[0], 29);
            let mut restored = SpectrumPlus3Runtime::blank();
            restored.restore(&saved).expect("restore during the wait");
            assert_eq!(restored.snapshot().expect("round trip"), saved);
            let expected = finish_rotating_command(&mut live);
            assert!(expected.0[0] > 100_000, "{command:x?} {:?}", expected.0[0]);
            assert_eq!(finish_rotating_command(&mut restored), expected);
            assert_eq!(
                restored.snapshot().expect("restored state"),
                live.snapshot().expect("live state")
            );
        }
    }
}

/// Answer byte requests until `count` have been met.
fn answer_requests(runtime: &mut SpectrumPlus3Runtime, count: usize) {
    let machine = runtime.machine_mut();
    let mut answered = 0;
    for _ in 0..3_000_000 {
        if answered == count {
            return;
        }
        match machine.fdc.read_status() & 0xc0 {
            0xc0 => _ = machine.fdc.read_data(),
            0x80 => machine.fdc.write_data(8),
            _ => {
                machine.advance_tstates(1);
                continue;
            }
        }
        answered += 1;
    }
    panic!("only {answered} of {count} requests");
}

#[test]
fn plus3_snapshot_resumes_the_wait_after_the_first_sector() {
    for command in ROTATING_COMMANDS {
        let mut live = rotating_fixture(true, command);
        live.machine_mut().advance_tstates(200_000);
        send_fdc_command(&mut live, command);
        // Format asks for two IDs of four bytes, then waits for the index.
        answer_requests(&mut live, if command[0] == 0x4d { 8 } else { 256 });
        live.machine_mut().advance_tstates(50_000);
        assert_eq!(live.machine().fdc.read_status(), 0x30, "{command:x?}");
        let saved = live.snapshot().expect("save during the later wait");
        let mut restored = SpectrumPlus3Runtime::blank();
        restored.restore(&saved).expect("restore the later wait");
        assert_eq!(restored.snapshot().expect("round trip"), saved);
        let expected = finish_rotating_command(&mut live);
        assert!(expected.0[0] > 100_000, "{command:x?} {:?}", expected.0[0]);
        assert_eq!(finish_rotating_command(&mut restored), expected);
        assert_eq!(
            restored.snapshot().expect("restored state"),
            live.snapshot().expect("live state")
        );
    }
}

#[test]
fn plus3_v25_snapshot_finishes_a_transfer_that_never_waited() {
    for command in ROTATING_COMMANDS {
        // Version 25 started these at once, turning or not. A command given
        // before the motor is known leaves the controller in the same state.
        let mut old = rotating_fixture(false, command);
        send_fdc_command(&mut old, command);
        old.machine_mut().port_write(0x1ffd, 8);
        old.machine_mut().advance_tstates(1_000);
        let mut saved = old.snapshot().expect("save during the preamble");
        saved[0] = 25;
        let mut restored = SpectrumPlus3Runtime::blank();
        restored.restore(&saved).expect("restore version 25");
        let (times, bytes) = finish_rotating_command(&mut restored);
        assert!(times[0] < 20_000, "{command:x?} {}", times[0]);
        if command[0] != 0x4d {
            // The next sector would follow in 34,000 ticks if it did not wait
            // for an ID, and the first ID is a quarter of a turn from the index.
            assert!(times[256] > 170_000, "{command:x?} {}", times[256]);
        }
        if command[0] == 0x42 {
            assert_eq!(bytes[..256], [7; 256]);
            assert_eq!(bytes[256..512], [8; 256], "the sector after it");
        }
        assert_eq!(restored.snapshot().expect("save again")[0], 29);
    }
}
