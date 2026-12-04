
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Opamp",
        extends: None,
        description: Some("Operational amplifier"),
        items: &[
            BlockItem {
                name: "csr",
                description: Some("Control/status register"),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Csr"),
                }),
            },
            BlockItem {
                name: "tcmr",
                description: Some("Timer controlled mode register"),
                array: None,
                byte_offset: 0x18,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Tcmr"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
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
                    name: "usertrim",
                    description: Some("User trimming enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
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
                    name: "opahsm",
                    description: Some("High-speed mode enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 7 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "opaintoen",
                    description: Some("Internal output enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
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
                    bit_size: 5,
                    array: None,
                    enumm: Some("PgaGain"),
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
        },
        FieldSet {
            name: "Tcmr",
            extends: None,
            description: Some("OPAMP timer controlled mode register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "vms_sel",
                    description: Some(
                        "Inverting input secondary selection. If VM_SEL = 00 or 01: 0 = VINM0, 1 = VINM1. If VM_SEL = 10 or 11: 0 = internal resistor divider middle point (PGA mode), 1 = opamp output (follower mode)",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "vps_sel",
                    description: Some("Non-inverting input secondary selection"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("VpSel"),
                },
                Field {
                    name: "t1cm_en",
                    description: Some("TIM1 controlled mux mode enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "t8cm_en",
                    description: Some("TIM8 controlled mux mode enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "t20cm_en",
                    description: Some("TIM20 controlled mux mode enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "lock",
                    description: Some("TCMR lock (write-once, makes TCMR read-only until system reset)"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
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
            bit_size: 5,
            variants: &[
                EnumVariant {
                    name: "Gain16",
                    description: Some("Non-inverting gain 16"),
                    value: 3,
                },
                EnumVariant {
                    name: "Gain16FilteringVinm0",
                    description: Some("Non-inverting gain 16 with filtering on VINM0"),
                    value: 19,
                },
                EnumVariant {
                    name: "Gain16InputVinm0",
                    description: Some("Inverting gain -15 / non-inverting gain 16 with VINM0 for input or bias"),
                    value: 11,
                },
                EnumVariant {
                    name: "Gain16InputVinm0filteringVinm1",
                    description: Some(
                        "Inverting gain -15 / non-inverting gain 16 with VINM0 for input or bias, VINM1 for filtering",
                    ),
                    value: 27,
                },
                EnumVariant {
                    name: "Gain2",
                    description: Some("Non-inverting gain 2"),
                    value: 0,
                },
                EnumVariant {
                    name: "Gain2FilteringVinm0",
                    description: Some("Non-inverting gain 2 with filtering on VINM0"),
                    value: 16,
                },
                EnumVariant {
                    name: "Gain2InputVinm0",
                    description: Some("Inverting gain -1 / non-inverting gain 2 with VINM0 for input or bias"),
                    value: 8,
                },
                EnumVariant {
                    name: "Gain2InputVinm0filteringVinm1",
                    description: Some(
                        "Inverting gain -1 / non-inverting gain 2 with VINM0 for input or bias, VINM1 for filtering",
                    ),
                    value: 24,
                },
                EnumVariant {
                    name: "Gain32",
                    description: Some("Non-inverting gain 32"),
                    value: 4,
                },
                EnumVariant {
                    name: "Gain32FilteringVinm0",
                    description: Some("Non-inverting gain 32 with filtering on VINM0"),
                    value: 20,
                },
                EnumVariant {
                    name: "Gain32InputVinm0",
                    description: Some("Inverting gain -31 / non-inverting gain 32 with VINM0 for input or bias"),
                    value: 12,
                },
                EnumVariant {
                    name: "Gain32InputVinm0filteringVinm1",
                    description: Some(
                        "Inverting gain -31 / non-inverting gain 32 with VINM0 for input or bias, VINM1 for filtering",
                    ),
                    value: 28,
                },
                EnumVariant {
                    name: "Gain4",
                    description: Some("Non-inverting gain 4"),
                    value: 1,
                },
                EnumVariant {
                    name: "Gain4FilteringVinm0",
                    description: Some("Non-inverting gain 4 with filtering on VINM0"),
                    value: 17,
                },
                EnumVariant {
                    name: "Gain4InputVinm0",
                    description: Some("Inverting gain -3 / non-inverting gain 4 with VINM0 for input or bias"),
                    value: 9,
                },
                EnumVariant {
                    name: "Gain4InputVinm0filteringVinm1",
                    description: Some(
                        "Inverting gain -3 / non-inverting gain 4 with VINM0 for input or bias, VINM1 for filtering",
                    ),
                    value: 25,
                },
                EnumVariant {
                    name: "Gain64",
                    description: Some("Non-inverting gain 64"),
                    value: 5,
                },
                EnumVariant {
                    name: "Gain64FilteringVinm0",
                    description: Some("Non-inverting gain 64 with filtering on VINM0"),
                    value: 21,
                },
                EnumVariant {
                    name: "Gain64InputVinm0",
                    description: Some("Inverting gain -63 / non-inverting gain 64 with VINM0 for input or bias"),
                    value: 13,
                },
                EnumVariant {
                    name: "Gain64InputVinm0filteringVinm1",
                    description: Some(
                        "Inverting gain -63 / non-inverting gain 64 with VINM0 for input or bias, VINM1 for filtering",
                    ),
                    value: 29,
                },
                EnumVariant {
                    name: "Gain8",
                    description: Some("Non-inverting gain 8"),
                    value: 2,
                },
                EnumVariant {
                    name: "Gain8FilteringVinm0",
                    description: Some("Non-inverting gain 8 with filtering on VINM0"),
                    value: 18,
                },
                EnumVariant {
                    name: "Gain8InputVinm0",
                    description: Some("Inverting gain -7 / non-inverting gain 8 with VINM0 for input or bias"),
                    value: 10,
                },
                EnumVariant {
                    name: "Gain8InputVinm0filteringVinm1",
                    description: Some(
                        "Inverting gain -7 / non-inverting gain 8 with VINM0 for input or bias, VINM1 for filtering",
                    ),
                    value: 26,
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
                    description: Some("VINM0 connected to VINM input"),
                    value: 0,
                },
                EnumVariant {
                    name: "Vinm1",
                    description: Some("VINM1 connected to VINM input"),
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
                    description: Some("VINP0 connected to VINP input"),
                    value: 0,
                },
                EnumVariant {
                    name: "Vinp1",
                    description: Some("VINP1 connected to VINP input"),
                    value: 1,
                },
                EnumVariant {
                    name: "Vinp2",
                    description: Some("VINP2 connected to VINP input"),
                    value: 2,
                },
                EnumVariant {
                    name: "Vinp3OrDac",
                    description: Some(
                        "VINP3 pin (OPAMP2) or DAC channel (OPAMP1/6 DAC3_CH1, OPAMP3 DAC3_CH2, OPAMP4 DAC4_CH1, OPAMP5 DAC4_CH2) connected to VINP input",
                    ),
                    value: 3,
                },
            ],
        },
    ],
};
