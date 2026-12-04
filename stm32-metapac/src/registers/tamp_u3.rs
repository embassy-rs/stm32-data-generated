
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Tamp",
        extends: None,
        description: Some("TAMP register block."),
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
                name: "cr3",
                description: Some("TAMP control register 3."),
                array: None,
                byte_offset: 0x8,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cr3"),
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
                name: "seccfgr",
                description: Some("TAMP secure configuration register."),
                array: None,
                byte_offset: 0x20,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Seccfgr"),
                }),
            },
            BlockItem {
                name: "privcfgr",
                description: Some("TAMP privilege configuration register."),
                array: None,
                byte_offset: 0x24,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Privcfgr"),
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
                description: Some("TAMP nonsecure masked interrupt status register."),
                array: None,
                byte_offset: 0x34,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Misr"),
                }),
            },
            BlockItem {
                name: "smisr",
                description: Some("TAMP secure masked interrupt status register."),
                array: None,
                byte_offset: 0x38,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Smisr"),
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
                name: "countr",
                description: Some("TAMP monotonic counter 1 register."),
                array: None,
                byte_offset: 0x40,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Countr"),
                }),
            },
            BlockItem {
                name: "rpcfgr",
                description: Some("TAMP resources protection configuration register."),
                array: None,
                byte_offset: 0x54,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Rpcfgr"),
                }),
            },
            BlockItem {
                name: "bkpr",
                description: Some("TAMP backup X register."),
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
            name: "Countr",
            extends: None,
            description: Some("TAMP monotonic counter 1 register."),
            bit_size: 32,
            fields: &[Field {
                name: "count",
                description: Some(
                    "Monotonic counter value. The counter increments by one when a write access to this register occurs, regardless of the written value. Reading returns the counter value. It does not roll over and freezes upon reaching its maximum value.",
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
                    array: Some(Array::Regular(RegularArray { len: 5, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "itampe",
                    description: Some("Internal tamper X enable. Only ITAMP3/5/6/7/8/9/11/12/13 exist."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 13, stride: 1 })),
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
                    name: "tamppom",
                    description: Some("Tamper X potential mode."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 5, stride: 1 })),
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
                    name: "bkblock",
                    description: Some(
                        "Software potential tamper (backup registers and device secrets access blocked). 0: backup registers and device secrets can be accessed if no tamper flag is set. 1: backup registers and device secrets cannot be accessed.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 22 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "bkerase",
                    description: Some(
                        "Software confirmed tamper (backup registers and device secrets erase). Writing 1 to this bit raises the tamp_confirmed and tamp_confirmed_rpcfgx signals. Writing 0 has no effect. This bit is always read as 0.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 23 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "tamptrg",
                    description: Some("Active level for tamper X input."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 24 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 5, stride: 1 })),
                    enumm: Some("Tamptrg"),
                },
            ],
        },
        FieldSet {
            name: "Cr3",
            extends: None,
            description: Some("TAMP control register 3."),
            bit_size: 32,
            fields: &[Field {
                name: "itamppom",
                description: Some("Internal Tamper X potential mode"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 13, stride: 1 })),
                enumm: None,
            }],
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
                    description: Some("Tamper X interrupt enable."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 5, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "itampie",
                    description: Some("Internal tamper X interrupt enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 13, stride: 1 })),
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Misr",
            extends: None,
            description: Some("TAMP nonsecure masked interrupt status register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tampmf",
                    description: Some(
                        "TAMPx non-secure interrupt masked flag. This flag is set by hardware when the tamper X non-secure interrupt is raised.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 5, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "itampmf",
                    description: Some(
                        "Internal tamper X non-secure interrupt masked flag. This flag is set by hardware when the internal tamper X non-secure interrupt is raised.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 13, stride: 1 })),
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Privcfgr",
            extends: None,
            description: Some("TAMP privilege configuration register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "cnt1priv",
                    description: Some("Monotonic counter 1 privilege protection."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 15 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "bkprwpriv",
                    description: Some("Backup registers zone 1 privilege protection."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 29 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "bkpwpriv",
                    description: Some("Backup registers zone 2 privilege protection."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 30 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "tamppriv",
                    description: Some(
                        "Tamper privilege protection (excluding monotonic counters and backup registers).",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Rpcfgr",
            extends: None,
            description: Some("TAMP resources protection configuration register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "rpcfg1",
                    description: Some("Configurable resource 1 protection."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "rpcfg2",
                    description: Some("Configurable resource 2 protection."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "rpcfg3",
                    description: Some("Configurable resource 3 protection."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "rpcfg4",
                    description: Some("Configurable resource 4 protection."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "rpcfg5",
                    description: Some("Configurable resource 5 protection."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "rpcfg31",
                    description: Some("Backup register protection."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                    bit_size: 1,
                    array: None,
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
                    description: Some(
                        "Clear TAMPx detection flag. Writing 1 in this bit clears the TAMPxF bit in the SR register.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 5, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "citampf",
                    description: Some(
                        "Clear ITAMPx detection flag. Writing 1 in this bit clears the ITAMPxF bit in the SR register.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 13, stride: 1 })),
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Seccfgr",
            extends: None,
            description: Some("TAMP secure configuration register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "bkprwsec",
                    description: Some(
                        "Backup registers read/write protection offset. Protection zone 1 is defined for backup registers from BKP0R to BKPxR (x = BKPRWSEC-1). BKPRWSEC value must be from 0 to 32. If TZEN=1, these backup registers can be read and written only with secure access. If TZEN=0, protection zone 1 can be read and written with non-secure access. If BKPRWSEC = 0, there is no protection zone 1. If BKPRWPRIV is set, BKPRWSEC can be written only in privileged mode.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "cnt1sec",
                    description: Some("Monotonic counter 1 secure protection."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 15 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "bkpwsec",
                    description: Some(
                        "Backup registers write protection offset. Protection zone 2 is defined for backup registers from BKPyR (y = BKPRWSEC) to BKPzR (z = BKPWSEC-1, BKPWSEC >= BKPRWSEC). BKPWSEC value must be from 0 to 32. If TZEN=1, these backup registers can be written only with secure access; they can be read with secure or non-secure access. Protection zone 3 is defined for backup registers from BKPtR (t = BKPWSEC); they can be read or written with secure or non-secure access. If TZEN=0, protection zone 2 can be read and written with non-secure access. If BKPWSEC = 0 or BKPWSEC <= BKPRWSEC, there is no protection zone 2. If BKPWPRIV is set, BKPWSEC can be written only in privileged mode.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "bhklock",
                    description: Some(
                        "Boot hardware key lock. This bit can be read and can only be written to 1 by software. It is cleared by hardware together with the backup registers following a tamper detection event or when the product state is opened (or the readout protection is disabled).",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 30 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "tampsec",
                    description: Some("Tamper protection (excluding monotonic counters and backup registers)."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Smisr",
            extends: None,
            description: Some("TAMP secure masked interrupt status register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tampmf",
                    description: Some(
                        "TAMPx secure interrupt masked flag. This flag is set by hardware when the tamper X secure interrupt is raised.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 5, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "itampmf",
                    description: Some(
                        "Internal tamper X secure interrupt masked flag. This flag is set by hardware when the internal tamper X secure interrupt is raised.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 13, stride: 1 })),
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
                    description: Some(
                        "TAMPx detection flag. This flag is set by hardware when a tamper detection event is detected on the TAMPx input.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 5, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "itampf",
                    description: Some(
                        "Internal tamper X flag. This flag is set by hardware when a tamper detection event is detected on the internal tamper X.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 13, stride: 1 })),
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
