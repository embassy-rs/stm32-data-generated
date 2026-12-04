
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Opamp",
        extends: None,
        description: Some("Operational amplifier"),
        items: &[BlockItem {
            name: "csr",
            description: Some("Control/status register"),
            array: None,
            byte_offset: 0x0,
            inner: BlockItemInner::Register(Register {
                access: Access::ReadWrite,
                bit_size: 32,
                fieldset: Some("Csr"),
            }),
        }],
    }],
    fieldsets: &[FieldSet {
        name: "Csr",
        extends: None,
        description: Some("Control/status register"),
        bit_size: 32,
        fields: &[
            Field {
                name: "opampen",
                description: Some("Enable"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "force_vp",
                description: Some("Force internal reference on VP (reserved for test)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "vp_sel",
                description: Some("Non-inverting input selection"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                bit_size: 2,
                array: None,
                enumm: Some("VpSel"),
            },
            Field {
                name: "vm_sel",
                description: Some("Inverting input selection"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                bit_size: 2,
                array: None,
                enumm: Some("VmSel"),
            },
            Field {
                name: "tcm_en",
                description: Some("Timer controlled Mux mode enable"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 7 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "vms_sel",
                description: Some("Inverting input secondary selection"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                bit_size: 1,
                array: None,
                enumm: Some("VmsSel"),
            },
            Field {
                name: "vps_sel",
                description: Some("Non-inverting input secondary selection"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                bit_size: 2,
                array: None,
                enumm: Some("VpSel"),
            },
            Field {
                name: "calon",
                description: Some("Calibration mode enable"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 11 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "calsel",
                description: Some("Calibration selection"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 12 }),
                bit_size: 2,
                array: None,
                enumm: Some("Calsel"),
            },
            Field {
                name: "pga_gain",
                description: Some("Gain in PGA mode"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 14 }),
                bit_size: 4,
                array: None,
                enumm: Some("PgaGain"),
            },
            Field {
                name: "usertrim",
                description: Some("User trimming enable"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 18 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "trimoffsetp",
                description: Some("Offset trimming value (PMOS)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 19 }),
                bit_size: 5,
                array: None,
                enumm: None,
            },
            Field {
                name: "trimoffsetn",
                description: Some("Offset trimming value (NMOS)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 24 }),
                bit_size: 5,
                array: None,
                enumm: None,
            },
            Field {
                name: "tstref",
                description: Some(
                    "OPAMP calibration reference voltage output control (reserved for test). Note: the F3 RMs describe the polarity inverted (0: VREFOPAMPx is output)",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 29 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "calout",
                description: Some("Calibration output"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 30 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "lock",
                description: Some("CSR lock (write-once, makes CSR read-only until system reset)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
        ],
    }],
    enums: &[
        Enum {
            name: "Calsel",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Percent10",
                    description: Some("VREFOPAMP = 10% VDDA"),
                    value: 1,
                },
                EnumVariant {
                    name: "Percent3_3",
                    description: Some("VREFOPAMP = 3.3% VDDA"),
                    value: 0,
                },
                EnumVariant {
                    name: "Percent50",
                    description: Some("VREFOPAMP = 50% VDDA"),
                    value: 2,
                },
                EnumVariant {
                    name: "Percent90",
                    description: Some("VREFOPAMP = 90% VDDA"),
                    value: 3,
                },
            ],
        },
        Enum {
            name: "PgaGain",
            description: None,
            bit_size: 4,
            variants: &[
                EnumVariant {
                    name: "Gain16",
                    description: Some("Gain 16"),
                    value: 3,
                },
                EnumVariant {
                    name: "Gain16FilteringVinm0",
                    description: Some("Gain 16, internal feedback (filtering) connected to VM0"),
                    value: 11,
                },
                EnumVariant {
                    name: "Gain16FilteringVinm1",
                    description: Some("Gain 16, internal feedback (filtering) connected to VM1"),
                    value: 15,
                },
                EnumVariant {
                    name: "Gain2",
                    description: Some("Gain 2"),
                    value: 0,
                },
                EnumVariant {
                    name: "Gain2FilteringVinm0",
                    description: Some("Gain 2, internal feedback (filtering) connected to VM0"),
                    value: 8,
                },
                EnumVariant {
                    name: "Gain2FilteringVinm1",
                    description: Some("Gain 2, internal feedback (filtering) connected to VM1"),
                    value: 12,
                },
                EnumVariant {
                    name: "Gain4",
                    description: Some("Gain 4"),
                    value: 1,
                },
                EnumVariant {
                    name: "Gain4FilteringVinm0",
                    description: Some("Gain 4, internal feedback (filtering) connected to VM0"),
                    value: 9,
                },
                EnumVariant {
                    name: "Gain4FilteringVinm1",
                    description: Some("Gain 4, internal feedback (filtering) connected to VM1"),
                    value: 13,
                },
                EnumVariant {
                    name: "Gain8",
                    description: Some("Gain 8"),
                    value: 2,
                },
                EnumVariant {
                    name: "Gain8FilteringVinm0",
                    description: Some("Gain 8, internal feedback (filtering) connected to VM0"),
                    value: 10,
                },
                EnumVariant {
                    name: "Gain8FilteringVinm1",
                    description: Some("Gain 8, internal feedback (filtering) connected to VM1"),
                    value: 14,
                },
            ],
        },
        Enum {
            name: "VmSel",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Follower",
                    description: Some("Opamp output connected to VINM (follower mode)"),
                    value: 3,
                },
                EnumVariant {
                    name: "Pga",
                    description: Some("Feedback resistor connected to VINM (PGA mode)"),
                    value: 2,
                },
                EnumVariant {
                    name: "Vinm0",
                    description: Some("VM0 (OPAMP1 PC5, OPAMP2 PC5, OPAMP3 PB10, OPAMP4 PB10)"),
                    value: 0,
                },
                EnumVariant {
                    name: "Vinm1",
                    description: Some("VM1 (OPAMP1 PA3, OPAMP2 PA5, OPAMP3 PB2, OPAMP4 PD8)"),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "VmsSel",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "Vinm0",
                    description: Some(
                        "VM0 used as inverting input when TCM_EN = 1 (OPAMP1 PC5, OPAMP2 PC5, OPAMP3 PB10, OPAMP4 PB10)",
                    ),
                    value: 0,
                },
                EnumVariant {
                    name: "Vinm1",
                    description: Some(
                        "VM1 used as inverting input when TCM_EN = 1 (OPAMP1 PA3, OPAMP2 PA5, OPAMP3 PB2, OPAMP4 PD8)",
                    ),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "VpSel",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Vinp0",
                    description: Some(
                        "VINP0 (OPAMP1 PA7, OPAMP2 PD14 (STM32F303xB/C/D/E/F358/F398 only), OPAMP3 PB13, OPAMP4 PD11; reserved on STM32F334)",
                    ),
                    value: 0,
                },
                EnumVariant {
                    name: "Vinp1",
                    description: Some("VINP1 (OPAMP1 PA5, OPAMP2 PB14, OPAMP3 PA5, OPAMP4 PB11)"),
                    value: 1,
                },
                EnumVariant {
                    name: "Vinp2",
                    description: Some("VINP2 (OPAMP1 PA3, OPAMP2 PB0, OPAMP3 PA1, OPAMP4 PA4)"),
                    value: 2,
                },
                EnumVariant {
                    name: "Vinp3",
                    description: Some("VINP3 (OPAMP1 PA1, OPAMP2 PA7, OPAMP3 PB0, OPAMP4 PB13)"),
                    value: 3,
                },
            ],
        },
    ],
};
