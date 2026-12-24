//! Symbols and source lines follow the RAM bank at `$C000`.

use emu198x_runtime_sinclair_zx_spectrum::{
    Spectrum128kRuntime, SpectrumIssue3Ram48kRuntime, SpectrumPlus3Runtime, SpectrumRuntimeKind,
};
use emu198x_shell::{
    HeadlessSession, MachineCore, MemoryWindow, ScriptObservation, ScriptStep,
    debug_info::DebugSymbols,
};

const BANKED: &str = include_str!(
    "../../../test-data/sinclair/zx-spectrum-128/debug198x/spectrum128-banked.debug198x"
);

fn pages(machine: &SpectrumRuntimeKind) -> Vec<(u8, u16, u32)> {
    machine
        .memory_windows()
        .into_iter()
        .map(
            |MemoryWindow {
                 slot,
                 page,
                 base,
                 size,
             }| {
                assert_eq!(size, 0x4000);
                (slot, page, base)
            },
        )
        .collect()
}

#[test]
fn a_128k_reports_the_ram_bank_in_each_window() {
    let mut runtime = Spectrum128kRuntime::blank();
    runtime.machine_mut().memory.write_7ffd(3);
    assert_eq!(
        pages(&SpectrumRuntimeKind::Spectrum128K(Box::new(runtime))),
        [(1, 5, 0x4000), (2, 2, 0x8000), (3, 3, 0xc000)]
    );
}

#[test]
fn a_plus3_reports_ram_in_the_bottom_window_when_it_is_there() {
    let mut runtime = SpectrumPlus3Runtime::blank();
    assert_eq!(
        pages(&SpectrumRuntimeKind::SpectrumPlus3(Box::new(
            SpectrumPlus3Runtime::blank()
        ))),
        [(1, 5, 0x4000), (2, 2, 0x8000), (3, 0, 0xc000)]
    );
    // The first all-RAM arrangement: banks 0, 1, 2 and 3.
    runtime.machine_mut().memory.write_1ffd(1);
    assert_eq!(
        pages(&SpectrumRuntimeKind::SpectrumPlus3(Box::new(runtime))),
        [(0, 0, 0), (1, 1, 0x4000), (2, 2, 0x8000), (3, 3, 0xc000)]
    );
}

#[test]
fn a_48k_has_no_banks_to_report() {
    assert_eq!(
        pages(&SpectrumRuntimeKind::Issue3Ram48k(Box::new(
            SpectrumIssue3Ram48kRuntime::blank()
        ))),
        []
    );
}

/// `draw` is on line 5, in bank 1; `music` is on line 12, in bank 3. Both are
/// at `$C010`. The program goes there in bank 1, then in bank 3.
#[test]
fn a_program_switching_banks_stops_on_the_line_asked_for() {
    let session = || {
        let mut runtime = Spectrum128kRuntime::blank();
        let machine = runtime.machine_mut();
        let program = [
            0x01, 0xfd, 0x7f, // LD BC,$7FFD
            0x3e, 0x01, 0xed, 0x79, // LD A,1; OUT (C),A
            0xcd, 0x10, 0xc0, // CALL $C010
            0x3e, 0x03, 0xed, 0x79, // LD A,3; OUT (C),A
            0xcd, 0x10, 0xc0, // CALL $C010
            0x18, 0xfe, // JR $
        ];
        machine.memory.ram_bank_mut(2)[..program.len()].copy_from_slice(&program);
        for bank in [1, 3] {
            machine.memory.ram_bank_mut(bank)[0x10] = 0xc9; // RET
        }
        machine.z80.regs.pc = 0x8000;
        machine.z80.regs.sp = 0xbf00;
        let mut session = HeadlessSession::new(
            SpectrumRuntimeKind::Spectrum128K(Box::new(runtime)),
            354_540,
        );
        session.set_debug_symbols(Some(
            DebugSymbols::from_ndjson(BANKED, "spectrum128-banked.debug198x").expect("loads"),
        ));
        session
    };
    for (wanted, name, other) in [(5, "draw", "music"), (12, "music", "draw")] {
        let mut session = session();
        let run = ScriptStep::RunUntilLine {
            file: "spectrum128-banked.s".into(),
            line: wanted,
            max_steps: Some(100),
        }
        .execute_collect(&mut session)
        .expect("runs");
        let Some(ScriptObservation::RunUntilLine {
            reached,
            pc,
            stopped_at,
            ..
        }) = run
        else {
            panic!("{run:?}");
        };
        assert!(reached);
        assert_eq!(pc, 0xc010);
        assert_eq!(stopped_at.map(|at| at.line), Some(wanted));
        let mut find = |name: &str| match (ScriptStep::DebugSymbol { name: name.into() })
            .execute_collect(&mut session)
        {
            Ok(Some(ScriptObservation::DebugSymbol { addr, .. })) => addr,
            other => panic!("{other:?}"),
        };
        assert_eq!(find(name), Some(0xc010));
        assert_eq!(find(other), None);
    }
}
