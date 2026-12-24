//! The published dumps of the Spectrum firmware, by chip, size and SHA-1.
//!
//! `emu198x-shell` finds a chip by these whatever its file is called, on its
//! own or in a set's zip.
//!
//! The checksums match dumps in TOSEC's "Sinclair ZX Spectrum - Firmware" sets,
//! whole or split into chips. The exception is the Spanish +3 pair, `40094.ic7`
//! and `40101.ic8`, which I have found only in MAME's `specpls3` set. The file
//! names are the ones MAME's sets use, so that those zips are recognised.

use emu198x_shell::{DumpPart, KnownFirmware};

use crate::profiles::Model;

/// The issue 1 to 6A boards all took this one ROM.
const SPECTRUM_48K: &[KnownFirmware] = &[KnownFirmware::new(
    "sinclair-zx-spectrum-48k-rom",
    &[DumpPart::whole(
        "spectrum.rom",
        0x4000,
        "5ea7c2b824672e914525d1d5c419d71b84a426a2",
    )],
)];

/// English, then Spanish.
const SPECTRUM_128K: &[KnownFirmware] = &[
    KnownFirmware::new(
        "sinclair-zx-spectrum-128k-rom-0",
        &[DumpPart::whole(
            "zx128_0.rom",
            0x4000,
            "4f4b11ec22326280bdb96e3baf9db4b4cb1d02c5",
        )],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-128k-rom-1",
        &[DumpPart::whole(
            "zx128_1.rom",
            0x4000,
            "80080644289ed93d71a1103992a154cc9802b2fa",
        )],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-128k-rom-0",
        &[DumpPart::whole(
            "zx128s0.rom",
            0x4000,
            "968937b1c750f0ef6205f01c6db4148da4cca4e3",
        )],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-128k-rom-1",
        &[DumpPart::whole(
            "zx128s1.rom",
            0x4000,
            "bea3f397cc705eafee995ea629f4a82550562f90",
        )],
    ),
];

/// English, French, then Spanish.
const PLUS_2: &[KnownFirmware] = &[
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus2-rom-0",
        &[DumpPart::whole(
            "zxp2_0.rom",
            0x4000,
            "72703f9a3e734f3c23ec34c0727aae4ccbef9a91",
        )],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus2-rom-1",
        &[DumpPart::whole(
            "zxp2_1.rom",
            0x4000,
            "de8b0d2d0379cfe7c39322a086ca6da68c7f23cb",
        )],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus2-rom-0",
        &[DumpPart::whole(
            "plus2fr0.rom",
            0x4000,
            "56684c4c85a616e726a50707483b9a42d8e724ed",
        )],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus2-rom-1",
        &[DumpPart::whole(
            "plus2fr1.rom",
            0x4000,
            "7e398f62689c9d90a36d3a101351ec9987207308",
        )],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus2-rom-0",
        &[DumpPart::whole(
            "plus2sp0.rom",
            0x4000,
            "8259241b28ff85441f1bedc2bee53445767c51c5",
        )],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus2-rom-1",
        &[DumpPart::whole(
            "plus2sp1.rom",
            0x4000,
            "ec0d5a158842d20601b4fbeaefc6668db979d0e1",
        )],
    ),
];

/// Version 4.0 in English and Spanish, on two 32 KB chips. The Spanish pair's
/// checksums come from MAME alone; no other dump has been compared.
const PLUS_3: &[KnownFirmware] = &[
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-0",
        &[DumpPart::whole(
            "40092.ic7",
            0x8000,
            "5992daf925f6e225fc0d01f7640282954d092ef4",
        )
        .slice(0x0, 0x4000)],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-1",
        &[DumpPart::whole(
            "40092.ic7",
            0x8000,
            "5992daf925f6e225fc0d01f7640282954d092ef4",
        )
        .slice(0x4000, 0x4000)],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-2",
        &[DumpPart::whole(
            "40093.ic8",
            0x8000,
            "a0432adcca03f849fb39b6dce6414740cf4aecd2",
        )
        .slice(0x0, 0x4000)],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-3",
        &[DumpPart::whole(
            "40093.ic8",
            0x8000,
            "a0432adcca03f849fb39b6dce6414740cf4aecd2",
        )
        .slice(0x4000, 0x4000)],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-0",
        &[DumpPart::whole(
            "40094.ic7",
            0x8000,
            "976ae88951f8d1beb5d107f048950118a7133823",
        )
        .slice(0x0, 0x4000)],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-1",
        &[DumpPart::whole(
            "40094.ic7",
            0x8000,
            "976ae88951f8d1beb5d107f048950118a7133823",
        )
        .slice(0x4000, 0x4000)],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-2",
        &[DumpPart::whole(
            "40101.ic8",
            0x8000,
            "09ca25b4dbec064a4964ab7a41d48404199afd77",
        )
        .slice(0x0, 0x4000)],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-3",
        &[DumpPart::whole(
            "40101.ic8",
            0x8000,
            "09ca25b4dbec064a4964ab7a41d48404199afd77",
        )
        .slice(0x4000, 0x4000)],
    ),
];

/// Version 4.1 in English and Spanish, on two 32 KB chips.
const PLUS_2B: &[KnownFirmware] = &[
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-0",
        &[DumpPart::whole(
            "40092u.ic7",
            0x8000,
            "b9e88ec18f844ce42ecb7802d82c2bda65f9c4f2",
        )
        .slice(0x0, 0x4000)],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-1",
        &[DumpPart::whole(
            "40092u.ic7",
            0x8000,
            "b9e88ec18f844ce42ecb7802d82c2bda65f9c4f2",
        )
        .slice(0x4000, 0x4000)],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-2",
        &[DumpPart::whole(
            "40093u.ic8",
            0x8000,
            "d062765ceb1f3cd2c94ea51cb737cac7ad6151b4",
        )
        .slice(0x0, 0x4000)],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-3",
        &[DumpPart::whole(
            "40093u.ic8",
            0x8000,
            "d062765ceb1f3cd2c94ea51cb737cac7ad6151b4",
        )
        .slice(0x4000, 0x4000)],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-0",
        &[DumpPart::whole(
            "40094s.ic7",
            0x8000,
            "c525bd23f79ca968d34a0efdcc47b2eb342007f5",
        )
        .slice(0x0, 0x4000)],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-1",
        &[DumpPart::whole(
            "40094s.ic7",
            0x8000,
            "c525bd23f79ca968d34a0efdcc47b2eb342007f5",
        )
        .slice(0x4000, 0x4000)],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-2",
        &[DumpPart::whole(
            "40101s.ic8",
            0x8000,
            "56eb124d44ee8c8daef130be4d7e735ec412c4ba",
        )
        .slice(0x0, 0x4000)],
    ),
    KnownFirmware::new(
        "sinclair-zx-spectrum-plus3-rom-3",
        &[DumpPart::whole(
            "40101s.ic8",
            0x8000,
            "56eb124d44ee8c8daef130be4d7e735ec412c4ba",
        )
        .slice(0x4000, 0x4000)],
    ),
];

/// The TR-DOS ROM is optional, belongs to the disk interface and is found by
/// name only.
const PENTAGON: &[KnownFirmware] = &[
    KnownFirmware::new(
        "pentagon-rom-0",
        &[DumpPart::whole(
            "128p-0.rom",
            0x4000,
            "d07fcdeca892ee80494d286ea9ea5bf3928a1aca",
        )],
    ),
    KnownFirmware::new(
        "pentagon-rom-0",
        &[DumpPart::whole(
            "128tr93.rom",
            0x4000,
            "16daba547c644ef01ce76d2686ccfbff72e13dbe",
        )],
    ),
    KnownFirmware::new(
        "pentagon-rom-1",
        &[DumpPart::whole(
            "128p-1.rom",
            0x4000,
            "80080644289ed93d71a1103992a154cc9802b2fa",
        )],
    ),
    KnownFirmware::new(
        "pentagon-rom-1",
        &[DumpPart::whole(
            "basic90.rom",
            0x4000,
            "44c5de86e765172b0af154fe3934643ce40bf378",
        )],
    ),
    KnownFirmware::new(
        "pentagon-rom-0",
        &[DumpPart::whole(
            "pentagon.rom",
            0x8000,
            "a584272f21dc82c14b7d4f1ed440e23a976e71f0",
        )
        .slice(0x0, 0x4000)],
    ),
    KnownFirmware::new(
        "pentagon-rom-1",
        &[DumpPart::whole(
            "pentagon.rom",
            0x8000,
            "a584272f21dc82c14b7d4f1ed440e23a976e71f0",
        )
        .slice(0x4000, 0x4000)],
    ),
];

/// V.2.94 on one chip, then V.2.92 as four.
const SCORPION: &[KnownFirmware] = &[
    KnownFirmware::new(
        "scorpion-rom-0",
        &[DumpPart::whole(
            "scorp294.rom",
            0x10000,
            "083bb57ad52cc871b92d3e1794fd9790872c3584",
        )
        .slice(0x0, 0x4000)],
    ),
    KnownFirmware::new(
        "scorpion-rom-1",
        &[DumpPart::whole(
            "scorp294.rom",
            0x10000,
            "083bb57ad52cc871b92d3e1794fd9790872c3584",
        )
        .slice(0x4000, 0x4000)],
    ),
    KnownFirmware::new(
        "scorpion-rom-2",
        &[DumpPart::whole(
            "scorp294.rom",
            0x10000,
            "083bb57ad52cc871b92d3e1794fd9790872c3584",
        )
        .slice(0x8000, 0x4000)],
    ),
    KnownFirmware::new(
        "scorpion-rom-3",
        &[DumpPart::whole(
            "scorp294.rom",
            0x10000,
            "083bb57ad52cc871b92d3e1794fd9790872c3584",
        )
        .slice(0xc000, 0x4000)],
    ),
    KnownFirmware::new(
        "scorpion-rom-0",
        &[DumpPart::whole(
            "scorp0.rom",
            0x4000,
            "477114ff0fe1388e0979df1423602b21248164e5",
        )],
    ),
    KnownFirmware::new(
        "scorpion-rom-1",
        &[DumpPart::whole(
            "scorp1.rom",
            0x4000,
            "367b5a102fb663beee8e7930b8c4acc219c1f7b3",
        )],
    ),
    KnownFirmware::new(
        "scorpion-rom-2",
        &[DumpPart::whole(
            "scorp2.rom",
            0x4000,
            "07783ee295274d8ff15d935bfd787c8ac1d54900",
        )],
    ),
    KnownFirmware::new(
        "scorpion-rom-3",
        &[DumpPart::whole(
            "scorp3.rom",
            0x4000,
            "33703e97cc93b7edfcc0334b64233cf81b7930db",
        )],
    ),
];

const TC2048: &[KnownFirmware] = &[KnownFirmware::new(
    "timex-tc2048-rom",
    &[DumpPart::whole(
        "tc2048.rom",
        0x4000,
        "febb2d495b6eda7cdcb4074935d6e9d9f328972d",
    )],
)];
const TS2068: &[KnownFirmware] = &[
    KnownFirmware::new(
        "timex-ts2068-rom-0",
        &[DumpPart::whole(
            "ts2068_h.rom",
            0x4000,
            "1446cb2780a9dedf640404a639fa3ae518b2d8aa",
        )],
    ),
    KnownFirmware::new(
        "timex-ts2068-rom-1",
        &[DumpPart::whole(
            "ts2068_x.rom",
            0x2000,
            "7e265a2c1f621ed365ea23bdcafdedbc79c1299c",
        )],
    ),
];

pub(crate) const fn known_firmware(model: Model) -> &'static [KnownFirmware] {
    match model {
        Model::Spectrum128KPal => SPECTRUM_128K,
        Model::SpectrumPlus2 => PLUS_2,
        Model::SpectrumPlus2A | Model::SpectrumPlus3 => PLUS_3,
        Model::SpectrumPlus2B => PLUS_2B,
        Model::Pentagon128 => PENTAGON,
        Model::ScorpionZS256 => SCORPION,
        Model::TimexTC2048 => TC2048,
        Model::TimexTC2068 | Model::TimexTS2068 => TS2068,
        _ => SPECTRUM_48K,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dump_is_for_an_image_its_model_takes() {
        for model in Model::ALL {
            let sources = model.firmware_sources();
            for entry in known_firmware(model) {
                assert!(
                    sources.iter().any(|source| source.id == entry.id),
                    "{model:?}: {}",
                    entry.id
                );
                assert_eq!(
                    entry.image_size(),
                    if entry.id == "timex-ts2068-rom-1" {
                        0x2000
                    } else {
                        0x4000
                    },
                    "{model:?}: {}",
                    entry.id
                );
                for part in entry.parts {
                    assert!(part.offset + part.length <= part.size, "{}", part.chip);
                    assert_eq!(part.sha1.len(), 40, "{}", part.chip);
                }
            }
        }
    }
}
