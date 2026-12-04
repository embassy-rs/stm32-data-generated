
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Tamp",
        extends: None,
        description: Some("Tamper and backup."),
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
                name: "atcr1",
                description: Some("TAMP active tamper control register 1."),
                array: None,
                byte_offset: 0x10,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Atcr1"),
                }),
            },
            BlockItem {
                name: "atseedr",
                description: Some("TAMP active tamper seed register."),
                array: None,
                byte_offset: 0x14,
                inner: BlockItemInner::Register(Register {
                    access: Access::Write,
                    bit_size: 32,
                    fieldset: Some("Atseedr"),
                }),
            },
            BlockItem {
                name: "ator",
                description: Some("TAMP active tamper output register."),
                array: None,
                byte_offset: 0x18,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Ator"),
                }),
            },
            BlockItem {
                name: "atcr2",
                description: Some("TAMP active tamper control register 2."),
                array: None,
                byte_offset: 0x1c,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Atcr2"),
                }),
            },
            BlockItem {
                name: "seccfgr",
                description: Some(
                    "TAMP secure configuration register. On STM32H503 (no TrustZone) this is TAMP_CFGR, which only has BKPRW/BKPW (same positions as BKPRWSEC/BKPWSEC).",
                ),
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
                description: Some("TAMP privilege mode control register."),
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
                description: Some("TAMP non-secure masked interrupt status register."),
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
                description: Some("TAMP secure masked interrupt status register. Not available on STM32H503."),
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
                name: "or",
                description: Some("TAMP option register."),
                array: None,
                byte_offset: 0x50,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Or"),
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
            name: "Atcr1",
            extends: None,
            description: Some("TAMP active tamper control register 1."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tampam",
                    description: Some("Tamper X active mode. 0: passive, 1: active."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 8, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "atosel",
                    description: Some(
                        "Active tamper shared output X selection (0: TAMP_OUT1 ... 3: TAMP_OUT4). The selected output must be available in the package pinout.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 2,
                    array: Some(Array::Regular(RegularArray { len: 4, stride: 2 })),
                    enumm: None,
                },
                Field {
                    name: "atcksel",
                    description: Some(
                        "Active tamper RTC asynchronous prescaler clock selection. The selected clock is CK_ATPRE = RTCCLK / 2^ATCKSEL. In devices with limited active tamper prescaler, values 0x8 to 0xA and 0xC to 0xF are not supported, and 0xB selects RTCCLK/2048 only when (PREDIV_A+1) = 128 and (PREDIV_S+1) is a multiple of 16. These bits can be written only when all active tampers are disabled.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 4,
                    array: None,
                    enumm: Some("Atcksel"),
                },
                Field {
                    name: "atper",
                    description: Some(
                        "Active tamper output change period. The tamper output is changed every CK_ATPER = (2^ATPER x CK_ATPRE) cycles.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 24 }),
                    bit_size: 3,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "atoshare",
                    description: Some(
                        "Active tamper output sharing. 0: each active tamper input TAMP_INx is compared with its dedicated output TAMP_OUTx. 1: each active tamper input TAMP_INx is compared with TAMPOUTSELx defined by the ATOSELx bits.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 30 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "flten",
                    description: Some(
                        "Active tamper filter enable. When set, a tamper event is detected when 2 comparison mismatches occur out of 4 consecutive samples.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Atcr2",
            extends: None,
            description: Some("TAMP active tamper control register 2."),
            bit_size: 32,
            fields: &[Field {
                name: "atosel",
                description: Some(
                    "Active tamper shared output X selection (0: TAMP_OUT1 ... 7: TAMP_OUT8). The selected output must be available in the package pinout. Bits 9:8 are the mirror of ATOSEL1[1:0] in ATCR1, and so can also be read or written through ATCR1.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                bit_size: 3,
                array: Some(Array::Regular(RegularArray { len: 8, stride: 3 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Ator",
            extends: None,
            description: Some("TAMP active tamper output register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "prng",
                    description: Some(
                        "Pseudo-random generator value This field provides the values of the PRNG output. Because of potential inconsistencies due to synchronization delays, PRNG must be read at least twice. The read value is correct if it is equal to previous read value. This field can only be read when the APB is in secure mode.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "seedf",
                    description: Some(
                        "Seed running flag This flag is set by hardware when a new seed is written in the TAMP_ATSEEDR. It is cleared by hardware when the PRNG has absorbed this new seed, and by system reset. The TAMP APB cock must not be switched off as long as SEEDF is set.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 14 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "inits",
                    description: Some(
                        "Active tamper initialization status This flag is set by hardware when the PRNG has absorbed the first 128-bit seed, meaning that the enabled active tampers are functional. This flag is cleared when the active tampers are disabled.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 15 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Atseedr",
            extends: None,
            description: Some("TAMP active tamper seed register."),
            bit_size: 32,
            fields: &[Field {
                name: "seed",
                description: Some(
                    "Pseudo-random generator seed value. This register must be written four times with 32-bit values to provide the 128-bit seed to the PRNG. Writing to this register automatically sends the seed value to the PRNG.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 32,
                array: None,
                enumm: None,
            }],
        },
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
                    array: Some(Array::Regular(RegularArray { len: 8, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "itampe",
                    description: Some("Internal tamper X enable. ITAMP10 and ITAMP14 do not exist."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 15, stride: 1 })),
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
                    array: Some(Array::Regular(RegularArray { len: 8, stride: 1 })),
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
                    description: Some("Backup registers and device secrets access blocked."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 22 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "bkerase",
                    description: Some(
                        "Backup registers and device secrets erase. Writing 1 to this bit resets the backup registers and device secrets. Writing 0 has no effect. This bit is always read as 0.",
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
                    array: Some(Array::Regular(RegularArray { len: 8, stride: 1 })),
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
                description: Some("Internal tamper X potential mode. ITAMP10 and ITAMP14 do not exist."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 15, stride: 1 })),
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
                    array: Some(Array::Regular(RegularArray { len: 8, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "itampie",
                    description: Some("Internal tamper X interrupt enable. ITAMP10 and ITAMP14 do not exist."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 15, stride: 1 })),
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Misr",
            extends: None,
            description: Some("TAMP non-secure masked interrupt status register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tampmf",
                    description: Some(
                        "TAMPx non-secure interrupt masked flag. This flag is set by hardware when the tamper X non-secure interrupt is raised.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 8, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "itampmf",
                    description: Some(
                        "Internal tamper X non-secure interrupt masked flag. This flag is set by hardware when the internal tamper X non-secure interrupt is raised. ITAMP10 and ITAMP14 do not exist.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 15, stride: 1 })),
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Or",
            extends: None,
            description: Some("TAMP option register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "out3_rmp",
                    description: Some("TAMP_OUT3 mapping."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 2,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "out5_rmp",
                    description: Some("TAMP_OUT5 mapping."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "in2_rmp",
                    description: Some("TAMP_IN2 mapping."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "in3_rmp",
                    description: Some("TAMP_IN3 mapping."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "in4_rmp",
                    description: Some("TAMP_IN4 mapping."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 10 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Privcfgr",
            extends: None,
            description: Some("TAMP privilege mode control register."),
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
            fields: &[Field {
                name: "rpcfg0",
                description: Some(
                    "Configurable resource 0 protection. 0: resource 0 is not included in the device secrets protected by TAMP. 1: resource 0 is included in the device secrets protected by TAMP.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: None,
                enumm: None,
            }],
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
                    array: Some(Array::Regular(RegularArray { len: 8, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "citampf",
                    description: Some(
                        "Clear ITAMPx detection flag. Writing 1 in this bit clears the ITAMPxF bit in the SR register. ITAMP10 and ITAMP14 do not exist.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 15, stride: 1 })),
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
                        "Backup registers read/write protection offset. Protection zone 1 is defined for backup registers from BKP0R to BKPxR (x = BKPRWSEC-1). BKPRWSEC value must be from 0 to 32. If TZEN=1, these backup registers can be read and written only with secure access. If TZEN=0, protection zone 1 can be read and written with non-secure access. If BKPRWSEC = 0, there is no protection zone 1. If BKPRWPRIV is set, BKPRWSEC can be written only in privileged mode. On STM32H503 this register is TAMP_CFGR with BKPRW/BKPW at the same positions.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "cnt1sec",
                    description: Some("Monotonic counter 1 secure protection. Not available on STM32H503."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 15 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "bkpwsec",
                    description: Some(
                        "Backup registers write protection offset. Protection zone 2 is defined for backup registers from BKPyR (y = BKPRWSEC) to BKPzR (z = BKPWSEC-1, BKPWSEC >= BKPRWSEC). BKPWSEC value must be from 0 to 32. If TZEN=1, these backup registers can be written only with secure access; they can be read with secure or non-secure access. Protection zone 3 is defined for backup registers from BKPtR (t = BKPWSEC); they can be read or written with secure or non-secure access. If TZEN=0, protection zone 2 can be read and written with non-secure access. If BKPWSEC = 0 or BKPWSEC <= BKPRWSEC, there is no protection zone 2. If BKPWPRIV is set, BKPWSEC can be written only in privileged mode. On STM32H503 this register is TAMP_CFGR with BKPRW/BKPW at the same positions.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "bhklock",
                    description: Some(
                        "Boot hardware key lock. This bit can be read and can only be written to 1 by software. It is cleared by hardware together with the backup registers following a tamper detection event or when the product state is opened (or the readout protection is disabled). Not available on STM32H503.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 30 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "tampsec",
                    description: Some(
                        "Tamper protection (excluding monotonic counters and backup registers). Not available on STM32H503.",
                    ),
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
                    array: Some(Array::Regular(RegularArray { len: 8, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "itampmf",
                    description: Some(
                        "Internal tamper X secure interrupt masked flag. This flag is set by hardware when the internal tamper X secure interrupt is raised. ITAMP10 and ITAMP14 do not exist.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 15, stride: 1 })),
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
                    array: Some(Array::Regular(RegularArray { len: 8, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "itampf",
                    description: Some(
                        "Internal tamper X detection flag. This flag is set by hardware when a tamper detection event is detected on the internal tamper X. ITAMP10 and ITAMP14 do not exist.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 15, stride: 1 })),
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[
        Enum {
            name: "Atcksel",
            description: None,
            bit_size: 4,
            variants: &[
                EnumVariant {
                    name: "Div1",
                    description: Some("RTCCLK is selected"),
                    value: 0,
                },
                EnumVariant {
                    name: "Div1024",
                    description: Some("RTCCLK/1024 is selected"),
                    value: 10,
                },
                EnumVariant {
                    name: "Div128",
                    description: Some("RTCCLK/128 is selected"),
                    value: 7,
                },
                EnumVariant {
                    name: "Div16",
                    description: Some("RTCCLK/16 is selected"),
                    value: 4,
                },
                EnumVariant {
                    name: "Div16384",
                    description: Some("RTCCLK/16384 is selected"),
                    value: 14,
                },
                EnumVariant {
                    name: "Div2",
                    description: Some("RTCCLK/2 is selected"),
                    value: 1,
                },
                EnumVariant {
                    name: "Div2048",
                    description: Some("RTCCLK/2048 is selected"),
                    value: 11,
                },
                EnumVariant {
                    name: "Div256",
                    description: Some("RTCCLK/256 is selected"),
                    value: 8,
                },
                EnumVariant {
                    name: "Div32",
                    description: Some("RTCCLK/32 is selected"),
                    value: 5,
                },
                EnumVariant {
                    name: "Div32768",
                    description: Some("RTCCLK/32768 is selected"),
                    value: 15,
                },
                EnumVariant {
                    name: "Div4",
                    description: Some("RTCCLK/4 is selected"),
                    value: 2,
                },
                EnumVariant {
                    name: "Div4096",
                    description: Some("RTCCLK/4096 is selected"),
                    value: 12,
                },
                EnumVariant {
                    name: "Div512",
                    description: Some("RTCCLK/512 is selected"),
                    value: 9,
                },
                EnumVariant {
                    name: "Div64",
                    description: Some("RTCCLK/64 is selected"),
                    value: 6,
                },
                EnumVariant {
                    name: "Div8",
                    description: Some("RTCCLK/8 is selected"),
                    value: 3,
                },
                EnumVariant {
                    name: "Div8192",
                    description: Some("RTCCLK/8192 is selected"),
                    value: 13,
                },
            ],
        },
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
