
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Pwr",
        extends: None,
        description: Some("Power control"),
        items: &[
            BlockItem {
                name: "cr",
                description: Some("Power control register (PWR_CR)"),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cr"),
                }),
            },
            BlockItem {
                name: "csr",
                description: Some("Power control/status register (PWR_CSR)"),
                array: None,
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Csr"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Cr",
            extends: None,
            description: Some("Power control register (PWR_CR)"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "lpds",
                    description: Some("Low Power Deep Sleep"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pdds",
                    description: Some("Power Down Deep Sleep"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Pdds"),
                },
                Field {
                    name: "cwuf",
                    description: Some("Clear Wake-up Flag"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "csbf",
                    description: Some("Clear STANDBY Flag"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pvde",
                    description: Some("Power Voltage Detector Enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pls",
                    description: Some("PVD Level Selection"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                    bit_size: 3,
                    array: None,
                    enumm: Some("Pls"),
                },
                Field {
                    name: "dbp",
                    description: Some("Disable Backup Domain write protection"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Csr",
            extends: None,
            description: Some("Power control/status register (PWR_CSR)"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "wuf",
                    description: Some("Wake-Up Flag"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sbf",
                    description: Some("STANDBY Flag"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pvdo",
                    description: Some("PVD Output"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ewup",
                    description: Some("Enable WKUP pin"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[
        Enum {
            name: "Pdds",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "StandbyMode",
                    description: Some("Enter Standby mode when the CPU enters deepsleep"),
                    value: 1,
                },
                EnumVariant {
                    name: "StopMode",
                    description: Some("Enter Stop mode when the CPU enters deepsleep"),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Pls",
            description: None,
            bit_size: 3,
            variants: &[
                EnumVariant {
                    name: "Level0",
                    description: Some("PVD threshold 0 (2.2 V)"),
                    value: 0,
                },
                EnumVariant {
                    name: "Level1",
                    description: Some("PVD threshold 1 (2.3 V)"),
                    value: 1,
                },
                EnumVariant {
                    name: "Level2",
                    description: Some("PVD threshold 2 (2.4 V)"),
                    value: 2,
                },
                EnumVariant {
                    name: "Level3",
                    description: Some("PVD threshold 3 (2.5 V)"),
                    value: 3,
                },
                EnumVariant {
                    name: "Level4",
                    description: Some("PVD threshold 4 (2.6 V)"),
                    value: 4,
                },
                EnumVariant {
                    name: "Level5",
                    description: Some("PVD threshold 5 (2.7 V)"),
                    value: 5,
                },
                EnumVariant {
                    name: "Level6",
                    description: Some("PVD threshold 6 (2.8 V)"),
                    value: 6,
                },
                EnumVariant {
                    name: "Level7",
                    description: Some("PVD threshold 7 (2.9 V)"),
                    value: 7,
                },
            ],
        },
    ],
};
