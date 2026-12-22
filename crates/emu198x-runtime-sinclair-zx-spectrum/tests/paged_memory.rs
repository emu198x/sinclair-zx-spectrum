//! Paging state and RAM banks a host can read, whatever is paged in.

use emu198x_runtime_sinclair_zx_spectrum::{
    Model, SpectrumLiveAccess, SpectrumRuntimeKind, SpectrumSessionQueryProvider,
};
use emu198x_shell::{FamilyRuntime, FirmwareImage, FirmwareSet, SessionQueryProvider};
use serde_json::{Value, json};

fn machine(model: Model) -> SpectrumRuntimeKind {
    let mut firmware = FirmwareSet::new();
    for source in model.firmware_sources() {
        firmware.push(FirmwareImage::new(source.id, &[0; 16384]));
    }
    SpectrumRuntimeKind::from_firmware(model, &firmware).expect("blank firmware builds")
}

fn query(machine: &SpectrumRuntimeKind, path: &str) -> Option<Value> {
    SpectrumSessionQueryProvider
        .query(machine, path)
        .expect("a query")
        .map(|result| result.value)
}

#[test]
fn a_bank_reads_the_same_paged_in_or_out() {
    for model in [
        Model::Spectrum128KPal,
        Model::SpectrumPlus2,
        Model::SpectrumPlus2A,
        Model::SpectrumPlus3,
        Model::Pentagon128,
    ] {
        let mut machine = machine(model);
        machine.port_write(0x7FFD, 3);
        machine.write_byte(0xC123, 0x5A);
        assert_eq!(query(&machine, "paging.port_7ffd"), Some(json!(3)));
        machine.port_write(0x7FFD, 0);

        assert_eq!(machine.read_byte(0xC123), 0, "bank 0 is back at $C000");
        assert_eq!(machine.read_ram_bank(3, 0x0123), Some(0x5A));
        assert_eq!(machine.read_ram_bank(0, 0x0123), Some(0));
        assert_eq!(machine.read_ram_bank(8, 0), None);
        assert_eq!(machine.read_ram_bank(0, 0x4000), None);
        assert_eq!(query(&machine, "paging.port_7ffd"), Some(json!(0)));

        // BASIC runs with bank 0 at $C000, whatever the editor has there.
        machine.port_write(0x7FFD, 7);
        machine.write_basic_byte(0xC123, 0x66);
        assert_eq!(machine.read_byte(0xC123), 0);
        assert_eq!(machine.read_ram_bank(0, 0x0123), Some(0x66));
        assert!(!machine.write_ram_bank(8, 0, 1));
        assert!(!machine.write_ram_bank(0, 0x4000, 1));
    }
}

#[test]
fn a_locked_latch_keeps_the_value_that_locked_it() {
    let mut machine = machine(Model::SpectrumPlus2A);
    machine.port_write(0x1FFD, 0x04);
    assert_eq!(query(&machine, "paging.locked"), Some(json!(false)));
    machine.port_write(0x7FFD, 0x31);
    machine.port_write(0x7FFD, 0x03);
    machine.port_write(0x1FFD, 0x00);
    assert_eq!(query(&machine, "paging.port_7ffd"), Some(json!(0x31)));
    assert_eq!(query(&machine, "paging.port_1ffd"), Some(json!(0x04)));
    assert_eq!(query(&machine, "paging.locked"), Some(json!(true)));
}

#[test]
fn a_48k_has_no_banks_or_paging() {
    let mut machine = machine(Model::SpectrumIssue3Ram48kPal);
    assert_eq!(machine.read_ram_bank(0, 0), None);
    machine.write_basic_byte(0xC123, 0x66);
    assert_eq!(machine.read_byte(0xC123), 0x66);
    assert_eq!(query(&machine, "paging.port_7ffd"), None);
}
