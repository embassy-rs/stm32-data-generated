
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Tamp",
        extends: None,
        description: Some("Tamper and backup registers"),
        items: &[
            BlockItem {
                name: "cr1",
                description: Some("TAMP control register 1."),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cr1"),
                }),
            },
            BlockItem {
                name: "cr2",
                description: Some("TAMP control register 2."),
                array: None,
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cr2"),
                }),
            },
            BlockItem {
                name: "fltcr",
                description: Some("TAMP filter control register."),
                array: None,
                byte_offset: 0xc,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Fltcr"),
                }),
            },
            BlockItem {
                name: "ier",
                description: Some("TAMP interrupt enable register."),
                array: None,
                byte_offset: 0x2c,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Ier"),
                }),
            },
            BlockItem {
                name: "sr",
                description: Some("TAMP status register."),
                array: None,
                byte_offset: 0x30,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Sr"),
                }),
            },
            BlockItem {
                name: "misr",
                description: Some("TAMP masked interrupt status register."),
                array: None,
                byte_offset: 0x34,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Misr"),
                }),
            },
            BlockItem {
                name: "scr",
                description: Some("TAMP status clear register."),
                array: None,
                byte_offset: 0x3c,
                inner: BlockItemInner::Register(Register {
                    access: Access::Write,
                    bit_size: 32,
                    fieldset: Some("Scr"),
                }),
            },
            BlockItem {
                name: "bkpr",
                description: Some("TAMP backup X register. STM32G431/G441 (category 2) only have BKP0R..BKP15R."),
                array: Some(Array::Regular(RegularArray { len: 32, stride: 4 })),
                byte_offset: 0x100,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Bkpr"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Bkpr",
            extends: None,
            description: Some("TAMP backup X register."),
            bit_size: 32,
            fields: &[Field {
                name: "bkp",
                description: Some(
                    "Backup data. The application can write or read data to and from these registers. In the default (ERASE) configuration this register is reset on a tamper detection event. It is forced to reset value as long as there is at least one internal or external tamper flag being set.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 32,
                array: None,
                enumm: None,
            }],
        },
        FieldSet {
            name: "Cr1",
            extends: None,
            description: Some("TAMP control register 1."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tampe",
                    description: Some("Tamper detection on TAMP_INx enable."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "itampe",
                    description: Some("Internal tamper X enable. Only ITAMP3..6 exist."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 6, stride: 1 })),
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Cr2",
            extends: None,
            description: Some("TAMP control register 2."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tampnoer",
                    description: Some(
                        "Tamper X no erase. 0: tamper x event erases the backup registers. 1: tamper x event does not erase the backup registers.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "tampmsk",
                    description: Some(
                        "Tamper X mask. The tamper X interrupt must not be enabled when TAMPxMSK is set.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "tamptrg",
                    description: Some("Active level for tamper X input."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 24 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 1 })),
                    enumm: Some("Tamptrg"),
                },
            ],
        },
        FieldSet {
            name: "Fltcr",
            extends: None,
            description: Some("TAMP filter control register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tampfreq",
                    description: Some(
                        "Tamper sampling frequency. Determines the frequency at which each of the TAMP_INx inputs are sampled.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 3,
                    array: None,
                    enumm: Some("Tampfreq"),
                },
                Field {
                    name: "tampflt",
                    description: Some(
                        "TAMP_INx filter count. Determines the number of consecutive samples at the specified level (TAMPxTRG) needed to activate a tamper event. TAMPFLT is valid for each of the TAMP_INx inputs.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Tampflt"),
                },
                Field {
                    name: "tampprch",
                    description: Some(
                        "TAMP_INx precharge duration. Determines the duration of time during which the pull-up is activated before each sample. TAMPPRCH is valid for each of the TAMP_INx inputs.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Tampprch"),
                },
                Field {
                    name: "tamppudis",
                    description: Some(
                        "TAMP_INx pull-up disable. Determines if each of the TAMP_INx pins are precharged before each sample. 0: precharge TAMP_INx pins before sampling (enable internal pull-up). 1: disable precharge of TAMP_INx pins.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 7 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Ier",
            extends: None,
            description: Some("TAMP interrupt enable register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tampie",
                    description: Some("Tamper X interrupt enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "itampie",
                    description: Some("Internal tamper X interrupt enable. Only ITAMP3..6 exist."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 6, stride: 1 })),
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Misr",
            extends: None,
            description: Some("TAMP masked interrupt status register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tampmf",
                    description: Some("Tamper X interrupt masked flag"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "itampmf",
                    description: Some("Internal tamper X interrupt masked flag. Only ITAMP3..6 exist."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 6, stride: 1 })),
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Scr",
            extends: None,
            description: Some("TAMP status clear register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "ctampf",
                    description: Some("Clear tamper X detection flag"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "citampf",
                    description: Some("Clear internal tamper X detection flag. Only ITAMP3..6 exist."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 6, stride: 1 })),
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Sr",
            extends: None,
            description: Some("TAMP status register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tampf",
                    description: Some("Tamper X detection flag"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "itampf",
                    description: Some("Internal tamper X detection flag. Only ITAMP3..6 exist."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 6, stride: 1 })),
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[
        Enum {
            name: "Tampflt",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Filter2",
                    description: Some("Tamper event is activated after 2 consecutive samples at the active level."),
                    value: 1,
                },
                EnumVariant {
                    name: "Filter4",
                    description: Some("Tamper event is activated after 4 consecutive samples at the active level."),
                    value: 2,
                },
                EnumVariant {
                    name: "Filter8",
                    description: Some("Tamper event is activated after 8 consecutive samples at the active level."),
                    value: 3,
                },
                EnumVariant {
                    name: "NoFilter",
                    description: Some(
                        "Tamper event is activated on edge of TAMP_INx input transitions to the active level (no internal pull-up on TAMP_INx input).",
                    ),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Tampfreq",
            description: None,
            bit_size: 3,
            variants: &[
                EnumVariant {
                    name: "Hz1",
                    description: Some("RTCCLK / 32768 (1 Hz when RTCCLK = 32768 Hz)"),
                    value: 0,
                },
                EnumVariant {
                    name: "Hz128",
                    description: Some("RTCCLK / 256 (128 Hz when RTCCLK = 32768 Hz)"),
                    value: 7,
                },
                EnumVariant {
                    name: "Hz16",
                    description: Some("RTCCLK / 2048 (16 Hz when RTCCLK = 32768 Hz)"),
                    value: 4,
                },
                EnumVariant {
                    name: "Hz2",
                    description: Some("RTCCLK / 16384 (2 Hz when RTCCLK = 32768 Hz)"),
                    value: 1,
                },
                EnumVariant {
                    name: "Hz32",
                    description: Some("RTCCLK / 1024 (32 Hz when RTCCLK = 32768 Hz)"),
                    value: 5,
                },
                EnumVariant {
                    name: "Hz4",
                    description: Some("RTCCLK / 8192 (4 Hz when RTCCLK = 32768 Hz)"),
                    value: 2,
                },
                EnumVariant {
                    name: "Hz64",
                    description: Some("RTCCLK / 512 (64 Hz when RTCCLK = 32768 Hz)"),
                    value: 6,
                },
                EnumVariant {
                    name: "Hz8",
                    description: Some("RTCCLK / 4096 (8 Hz when RTCCLK = 32768 Hz)"),
                    value: 3,
                },
            ],
        },
        Enum {
            name: "Tampprch",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Cycles1",
                    description: Some("1 RTCCLK cycle"),
                    value: 0,
                },
                EnumVariant {
                    name: "Cycles2",
                    description: Some("2 RTCCLK cycles"),
                    value: 1,
                },
                EnumVariant {
                    name: "Cycles4",
                    description: Some("4 RTCCLK cycles"),
                    value: 2,
                },
                EnumVariant {
                    name: "Cycles8",
                    description: Some("8 RTCCLK cycles"),
                    value: 3,
                },
            ],
        },
        Enum {
            name: "Tamptrg",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "FilteredHighOrUnfilteredLow",
                    description: Some(
                        "If TAMPFLT != 00, tamper x input staying high triggers a tamper detection event. If TAMPFLT = 00, tamper x input falling edge triggers a tamper detection event.",
                    ),
                    value: 1,
                },
                EnumVariant {
                    name: "FilteredLowOrUnfilteredHigh",
                    description: Some(
                        "If TAMPFLT != 00, tamper x input staying low triggers a tamper detection event. If TAMPFLT = 00, tamper x input rising edge triggers a tamper detection event.",
                    ),
                    value: 0,
                },
            ],
        },
    ],
};
