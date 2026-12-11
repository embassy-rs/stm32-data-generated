
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Syscfg",
        extends: None,
        description: Some("SBS register block"),
        items: &[
            BlockItem {
                name: "hdplcr",
                description: Some("SBS temporal isolation control register"),
                array: None,
                byte_offset: 0x10,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Hdplcr"),
                }),
            },
            BlockItem {
                name: "hdplsr",
                description: Some("SBS temporal isolation status register"),
                array: None,
                byte_offset: 0x14,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Hdplsr"),
                }),
            },
            BlockItem {
                name: "nexthdplcr",
                description: Some("SBS next HDPL control register"),
                array: None,
                byte_offset: 0x18,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Nexthdplcr"),
                }),
            },
            BlockItem {
                name: "dbgcr",
                description: Some("SBS debug control register"),
                array: None,
                byte_offset: 0x20,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Dbgcr"),
                }),
            },
            BlockItem {
                name: "dbglockr",
                description: Some("SBS debug lock register"),
                array: None,
                byte_offset: 0x24,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Dbglockr"),
                }),
            },
            BlockItem {
                name: "rsscmdr",
                description: Some("SBS RSS command register"),
                array: None,
                byte_offset: 0x34,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Rsscmdr"),
                }),
            },
            BlockItem {
                name: "epochselcr",
                description: Some("SBS EPOCH selection control register"),
                array: None,
                byte_offset: 0xa0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Epochselcr"),
                }),
            },
            BlockItem {
                name: "seccfgr",
                description: Some("SBS security mode configuration control register"),
                array: None,
                byte_offset: 0xc0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Seccfgr"),
                }),
            },
            BlockItem {
                name: "pmcr",
                description: Some("SBS product mode and configuration register"),
                array: None,
                byte_offset: 0x100,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Pmcr"),
                }),
            },
            BlockItem {
                name: "fpuimr",
                description: Some("SBS FPU interrupt mask register"),
                array: None,
                byte_offset: 0x104,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Fpuimr"),
                }),
            },
            BlockItem {
                name: "mesr",
                description: Some("SBS memory erase status register"),
                array: None,
                byte_offset: 0x108,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Mesr"),
                }),
            },
            BlockItem {
                name: "cccsr",
                description: Some("SBS compensation cell for I/Os control and status register"),
                array: None,
                byte_offset: 0x110,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cccsr"),
                }),
            },
            BlockItem {
                name: "ccvalr",
                description: Some("SBS compensation cell for I/Os value register"),
                array: None,
                byte_offset: 0x114,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Ccvalr"),
                }),
            },
            BlockItem {
                name: "ccswcr",
                description: Some("SBS compensation cell for I/Os software code register"),
                array: None,
                byte_offset: 0x118,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Ccswcr"),
                }),
            },
            BlockItem {
                name: "cfgr2",
                description: Some("SBS Class B register"),
                array: None,
                byte_offset: 0x120,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cfgr2"),
                }),
            },
            BlockItem {
                name: "cnslckr",
                description: Some("SBS CPU non-secure lock register"),
                array: None,
                byte_offset: 0x144,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cnslckr"),
                }),
            },
            BlockItem {
                name: "cslckr",
                description: Some("SBS CPU secure lock register"),
                array: None,
                byte_offset: 0x148,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cslckr"),
                }),
            },
            BlockItem {
                name: "eccnmir",
                description: Some("SBS flift ECC NMI mask register"),
                array: None,
                byte_offset: 0x14c,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Eccnmir"),
                }),
            },
            BlockItem {
                name: "otghsphytuner2",
                description: Some("SBS OTG_HS PHY tune register 2 (only on STM32H5E5/H5F5)."),
                array: None,
                byte_offset: 0x154,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Otghsphytuner2"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Cccsr",
            extends: None,
            description: Some("SBS compensation cell for I/Os control and status register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "en1",
                    description: Some(
                        "enable compensation cell for VDDIO power rail This bit enables the I/O compensation cell.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "cs1",
                    description: Some(
                        "code selection for VDDIO power rail (reset value set to 1) This bit selects the code to be applied for the I/O compensation cell.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Cs"),
                },
                Field {
                    name: "en2",
                    description: Some("enable compensation cell for VDDIO2 power rail."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "cs2",
                    description: Some("code selection for VDDIO2 power rail (reset value set to 1)."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Cs"),
                },
                Field {
                    name: "rdy1",
                    description: Some(
                        "VDDIO compensation cell ready flag This bit provides the status of the compensation cell.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "rdy2",
                    description: Some("VDDIO2 compensation cell ready flag."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Ccswcr",
            extends: None,
            description: Some("SBS compensation cell for I/Os software code register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "sw_ansrc1",
                    description: Some(
                        "NMOS compensation code for VDD power rails This bitfield is written by software to define an I/O compensation cell code for NMOS transistors of the VDD power rail. This code is applied to the I/O when CS1 is set in SBS_CCSR.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 4,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sw_apsrc1",
                    description: Some(
                        "PMOS compensation code for the VDD power rails This bitfield is written by software to define an I/O compensation cell code for PMOS transistors of the VDDIO power rail. This code is applied to the I/O when CS1 is set in SBS_CCSR.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 4,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sw_ansrc2",
                    description: Some(
                        "NMOS compensation code for VDDIO power rails This bitfield is written by software to define an I/O compensation cell code for NMOS transistors of the VDD power rail. This code is applied to the I/O when CS2 is set in SBS_CCSR.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 4,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sw_apsrc2",
                    description: Some(
                        "PMOS compensation code for the VDDIO power rails This bitfield is written by software to define an I/O compensation cell code for PMOS transistors of the VDDIO power rail. This code is applied to the I/O when CS2 is set in SBS_CCSR.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 12 }),
                    bit_size: 4,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Ccvalr",
            extends: None,
            description: Some("SBS compensation cell for I/Os value register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "ansrc1",
                    description: Some(
                        "compensation value for the NMOS transistor This value is provided by the cell and must be interpreted by the processor to compensate the slew rate in the functional range.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 4,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "apsrc1",
                    description: Some(
                        "compensation value for the PMOS transistor This value is provided by the cell and must be interpreted by the processor to compensate the slew rate in the functional range.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 4,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ansrc2",
                    description: Some(
                        "Compensation value for the NMOS transistor This value is provided by the cell and must be interpreted by the processor to compensate the slew rate in the functional range.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 4,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "apsrc2",
                    description: Some(
                        "compensation value for the PMOS transistor This value is provided by the cell and must be interpreted by the processor to compensate the slew rate in the functional range.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 12 }),
                    bit_size: 4,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Cfgr2",
            extends: None,
            description: Some("SBS Class B register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "cll",
                    description: Some(
                        "core lockup lock This bit is set by software and cleared only by a system reset. It can be used to enable and lock the lockup (HardFault) output of Cortex-M33 with TIM1/8/15/16/17 break inputs.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sel",
                    description: Some(
                        "SRAM ECC error lock This bit is set by software and cleared only by a system reset. It can be used to enable and lock the SRAM double ECC error signal with break input of TIM1/8/15/16/17.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pvdl",
                    description: Some(
                        "PVD lock This bit is set by software and cleared only by a system reset. It can be used to enable and lock the PVD connection with TIM1/8/15/16/17 break inputs.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "eccl",
                    description: Some(
                        "ECC lock This bit is set and cleared by software. It can be used to enable and lock the Flash memory double ECC error with break input of TIM1/8/15/6/17.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Cnslckr",
            extends: None,
            description: Some("SBS CPU non-secure lock register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "locknsvtor",
                    description: Some(
                        "VTOR_NS register lock This bit is set by software and cleared only by a system reset.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "locknsmpu",
                    description: Some(
                        "non-secure MPU register lock This bit is set by software and cleared only by a system reset. When set, this bit disables write access to non-secure MPU_CTRL_NS, MPU_RNR_NS and MPU_RBAR_NS registers.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Cslckr",
            extends: None,
            description: Some("SBS CPU secure lock register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "locksvtaircr",
                    description: Some(
                        "VTOR_S and AIRCR register lock This bit is set by software and cleared only by a system reset. When set, this bit disables write access to VTOR_S register, PRIS and BFHFNMINS bits in the AIRCR register.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "locksmpu",
                    description: Some(
                        "secure MPU registers lock This bit is set by software and cleared only by a system reset. When set, this bit disables write access to secure MPU_CTRL, MPU_RNR and MPU_RBAR registers.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "locksau",
                    description: Some(
                        "SAU registers lock This bit is set by software and cleared only by a system reset. When set, this bit disables write access to SAU_CTRL, SAU_RNR, SAU_RBAR and SAU_RLAR registers.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Dbgcr",
            extends: None,
            description: Some("SBS debug control register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "ap_unlock",
                    description: Some("access port unlock Write 0xB4 to this bitfield to open the device access port."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dbg_unlock",
                    description: Some(
                        "debug unlock when DBG_AUTH_HDPL is reached Write 0xB4 to this bitfield to open the debug when HDPL in SBS_HDPLSR equals to DBG_AUTH_HDPL in this register.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dbg_auth_hdpl",
                    description: Some(
                        "authenticated debug temporal isolation level Writing to this bitfield defines at which HDPL the authenticated debug opens. Note: Writing any other values is ignored. Reading any other value means the debug never opens.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 8,
                    array: None,
                    enumm: Some("DbgAuthHdpl"),
                },
                Field {
                    name: "dbg_auth_sec",
                    description: Some(
                        "control debug opening secure/non-secure Write 0xB4 to this bitfield to open debug for secure and non-secure. Writing any other values only open non-secure.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 24 }),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Dbglockr",
            extends: None,
            description: Some("SBS debug lock register"),
            bit_size: 32,
            fields: &[Field {
                name: "dbgcfg_lock",
                description: Some(
                    "debug configuration lock Reading this bitfield returns 0x6A if the bitfield value is different from 0xB4. 0xC3 is the recommended value to lock the debug configuration using this bitfield. Other: Writes to SBS_DBGCR ignored",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 8,
                array: None,
                enumm: Some("DbgcfgLock"),
            }],
        },
        FieldSet {
            name: "Eccnmir",
            extends: None,
            description: Some("SBS flift ECC NMI mask register"),
            bit_size: 32,
            fields: &[Field {
                name: "eccnmi_mask_en",
                description: Some("NMI behavior setup when a double ECC error occurs on flitf data part"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: None,
                enumm: None,
            }],
        },
        FieldSet {
            name: "Epochselcr",
            extends: None,
            description: Some("SBS EPOCH selection control register"),
            bit_size: 32,
            fields: &[Field {
                name: "epoch_sel",
                description: Some(
                    "select EPOCH value to be sent to the SAES 1x: EPOCH forced to zero (value used to retrieve PUF reference value at boot time)",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 2,
                array: None,
                enumm: Some("EpochSel"),
            }],
        },
        FieldSet {
            name: "Fpuimr",
            extends: None,
            description: Some("SBS FPU interrupt mask register"),
            bit_size: 32,
            fields: &[Field {
                name: "fpu_ie",
                description: Some(
                    "FPU interrupt enable Set and cleared by software to enable the Cortex-M33 FPU interrupts FPU_IE[5]: inexact interrupt enable (interrupt disabled at reset) FPU_IE[4]: input abnormal interrupt enable FPU_IE[3]: overflow interrupt enable FPU_IE[2]: underflow interrupt enable FPU_IE[1]: divide-by-zero interrupt enable FPU_IE[0]: invalid operation interrupt enable",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 6,
                array: None,
                enumm: None,
            }],
        },
        FieldSet {
            name: "Hdplcr",
            extends: None,
            description: Some("SBS temporal isolation control register"),
            bit_size: 32,
            fields: &[Field {
                name: "incr_hdpl",
                description: Some("increment HDPL value Other: all other values allow a HDPL level increment."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 8,
                array: None,
                enumm: Some("IncrHdpl"),
            }],
        },
        FieldSet {
            name: "Hdplsr",
            extends: None,
            description: Some("SBS temporal isolation status register"),
            bit_size: 32,
            fields: &[Field {
                name: "hdpl",
                description: Some(
                    "temporal isolation level This bitfield returns the current temporal isolation level.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 8,
                array: None,
                enumm: Some("Hdpl"),
            }],
        },
        FieldSet {
            name: "Mesr",
            extends: None,
            description: Some("SBS memory erase status register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "mclr",
                    description: Some(
                        "erase after reset status This bit shows the status of the protection for SRAM2, BKPRAM, ICACHE, DCACHE, ICACHE and PKA. It is set by hardware and reset by software",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ipmee",
                    description: Some(
                        "end-of-erase status for ICACHE and PKA RAM This bit shows the status of the protection for ICACHE and PKA. It is set by hardware and reset by software.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Nexthdplcr",
            extends: None,
            description: Some("SBS next HDPL control register"),
            bit_size: 32,
            fields: &[Field {
                name: "nexthdpl",
                description: Some(
                    "index to point to a higher HDPL than the current one Index to add to the current HDPL to point (through OBK-HDPL) to the next secure storage areas (OBK-HDPL = HDPL + NEXTHDPL). See for more details.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 2,
                array: None,
                enumm: None,
            }],
        },
        FieldSet {
            name: "Otghsphytuner2",
            extends: None,
            description: Some("SBS OTG_HS PHY tune register 2."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "compdistune",
                    description: Some("Disconnect threshold adjustment."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 3,
                    array: None,
                    enumm: Some("Compdistune"),
                },
                Field {
                    name: "sqrxtune",
                    description: Some("Squelch threshold adjustment."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 3,
                    array: None,
                    enumm: Some("Sqrxtune"),
                },
                Field {
                    name: "txpreempamptune",
                    description: Some("High-speed (HS) transmitter preemphasis current control."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 13 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Txpreempamptune"),
                },
            ],
        },
        FieldSet {
            name: "Pmcr",
            extends: None,
            description: Some("SBS product mode and configuration register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "pb6_fmp",
                    description: Some("Fast-mode Plus driving capability activation on PB6."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pb7_fmp",
                    description: Some("Fast-mode Plus driving capability activation on PB7."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 17 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pb8_fmp",
                    description: Some("Fast-mode Plus driving capability activation on PB8."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 18 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pb9_fmp",
                    description: Some("Fast-mode Plus driving capability activation on PB9."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 19 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "eth_sel_phy",
                    description: Some("Ethernet PHY interface selection Other: reserved"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 21 }),
                    bit_size: 4,
                    array: None,
                    enumm: Some("EthSelPhy"),
                },
                Field {
                    name: "ethintpol",
                    description: Some("ETH external PHY interrupt polarity configuration."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 25 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Ethintpol"),
                },
                Field {
                    name: "ethpdack",
                    description: Some("ETH power-down acknowledge."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 26 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ethtxlpi",
                    description: Some("ETH TxLPI status."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 27 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Rsscmdr",
            extends: None,
            description: Some("SBS RSS command register"),
            bit_size: 32,
            fields: &[Field {
                name: "rsscmd",
                description: Some(
                    "RSS command The application can use this bitfield to pass on a command to the RSS, executed at the next reset. When RSSCMD ≠ 0 and PRODUCT_STATE is in Open, then the system always boots on RSS whatever is the boot pin value.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 16,
                array: None,
                enumm: None,
            }],
        },
        FieldSet {
            name: "Seccfgr",
            extends: None,
            description: Some("SBS security mode configuration control register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "sbssec",
                    description: Some(
                        "SBS clock control, memory-erase status register and compensation cell register security enable",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "classbsec",
                    description: Some("ClassB security enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "fpusec",
                    description: Some(
                        "FPU security enable Note: This bit can only be written through privilege transaction.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[
        Enum {
            name: "Compdistune",
            description: None,
            bit_size: 3,
            variants: &[
                EnumVariant {
                    name: "Plus5_9percent",
                    description: Some("+5.9% (recommended value)"),
                    value: 2,
                },
                EnumVariant {
                    name: "ZeroPercent",
                    description: Some("0% (default value)"),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "Cs",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "Cell",
                    description: Some("Code from the cell (available in the SBS_CCVR)"),
                    value: 0,
                },
                EnumVariant {
                    name: "Software",
                    description: Some("Code from SBS_CCCR"),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "DbgAuthHdpl",
            description: None,
            bit_size: 8,
            variants: &[
                EnumVariant {
                    name: "Hdpl1",
                    description: Some("HDPL1"),
                    value: 81,
                },
                EnumVariant {
                    name: "Hdpl2",
                    description: Some("HDPL2"),
                    value: 138,
                },
                EnumVariant {
                    name: "Hdpl3",
                    description: Some("HDPL3"),
                    value: 111,
                },
            ],
        },
        Enum {
            name: "DbgcfgLock",
            description: None,
            bit_size: 8,
            variants: &[
                EnumVariant {
                    name: "Allowed",
                    description: Some("Writes to SBS_DBGCR allowed (default)"),
                    value: 180,
                },
                EnumVariant {
                    name: "Locked",
                    description: Some(
                        "Recommended value to lock the debug configuration (any value other than 0xB4 locks it)",
                    ),
                    value: 195,
                },
            ],
        },
        Enum {
            name: "EpochSel",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "NsEpoch",
                    description: Some("NS_EPOCH (non-secure) counter input selected"),
                    value: 0,
                },
                EnumVariant {
                    name: "SecEpoch",
                    description: Some("SEC_EPOCH counter input selected"),
                    value: 1,
                },
                EnumVariant {
                    name: "Zero",
                    description: Some("EPOCH forced to zero (value 3 also forces zero)"),
                    value: 2,
                },
            ],
        },
        Enum {
            name: "EthSelPhy",
            description: None,
            bit_size: 4,
            variants: &[
                EnumVariant {
                    name: "MiiGmii",
                    description: Some("GMII or MII"),
                    value: 0,
                },
                EnumVariant {
                    name: "Rmii",
                    description: Some("RMII"),
                    value: 4,
                },
            ],
        },
        Enum {
            name: "Ethintpol",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "ActiveHigh",
                    description: Some("active high."),
                    value: 0,
                },
                EnumVariant {
                    name: "ActiveLow",
                    description: Some("active low."),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "Hdpl",
            description: None,
            bit_size: 8,
            variants: &[
                EnumVariant {
                    name: "Hdpl0",
                    description: Some("HDPL0, RSS"),
                    value: 180,
                },
                EnumVariant {
                    name: "Hdpl1",
                    description: Some("HDPL1, iRoT"),
                    value: 81,
                },
                EnumVariant {
                    name: "Hdpl2",
                    description: Some("HDPL2, uRoT"),
                    value: 138,
                },
                EnumVariant {
                    name: "Hdpl3",
                    description: Some("HDPL3, application (secure/non-secure)"),
                    value: 111,
                },
            ],
        },
        Enum {
            name: "IncrHdpl",
            description: None,
            bit_size: 8,
            variants: &[
                EnumVariant {
                    name: "Increment",
                    description: Some("recommended value to increment HDPL level by one"),
                    value: 106,
                },
                EnumVariant {
                    name: "NoIncrement",
                    description: Some("no increment"),
                    value: 180,
                },
            ],
        },
        Enum {
            name: "Sqrxtune",
            description: None,
            bit_size: 3,
            variants: &[
                EnumVariant {
                    name: "Plus15percent",
                    description: Some("+15% (recommended value)"),
                    value: 0,
                },
                EnumVariant {
                    name: "ZeroPercent",
                    description: Some("0% (default value)"),
                    value: 3,
                },
            ],
        },
        Enum {
            name: "Txpreempamptune",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Disable",
                    description: Some("HS transmitter preemphasis circuit disabled"),
                    value: 0,
                },
                EnumVariant {
                    name: "X1",
                    description: Some("HS transmitter preemphasis circuit sources 1x preemphasis current"),
                    value: 1,
                },
                EnumVariant {
                    name: "X2",
                    description: Some("HS transmitter preemphasis circuit sources 2x preemphasis current"),
                    value: 2,
                },
                EnumVariant {
                    name: "X3",
                    description: Some("HS transmitter preemphasis circuit sources 3x preemphasis current"),
                    value: 3,
                },
            ],
        },
    ],
};
