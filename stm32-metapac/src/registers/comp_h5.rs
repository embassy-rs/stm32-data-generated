
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Comp",
        extends: None,
        description: Some("Comparator (single comparator, STM32H503)."),
        items: &[
            BlockItem {
                name: "sr",
                description: Some("Comparator status register."),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("SrSingle"),
                }),
            },
            BlockItem {
                name: "icfr",
                description: Some("Comparator interrupt clear flag register."),
                array: None,
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::Write,
                    bit_size: 32,
                    fieldset: Some("IcfrSingle"),
                }),
            },
            BlockItem {
                name: "cfgr1",
                description: Some("Comparator configuration register 1."),
                array: None,
                byte_offset: 0xc,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cfgr1"),
                }),
            },
            BlockItem {
                name: "cfgr2",
                description: Some("Comparator configuration register 2."),
                array: None,
                byte_offset: 0x10,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cfgr2"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Cfgr1",
            extends: None,
            description: Some("Comparator configuration register 1."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "en",
                    description: Some("COMP channel enable."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "brgen",
                    description: Some(
                        "Scaler bridge enable. If SCALEN is set and BRGEN is reset, all four scaler outputs provide the same level VREF_COMP. If SCALEN and BRGEN are set, the four scaler outputs provide VREF_COMP, 3/4, 1/2 and 1/4 VREF_COMP.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "scalen",
                    description: Some("Voltage scaler enable. Enables the VREFINT scaler for the COMP channel."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "polarity",
                    description: Some("COMP channel polarity selection."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Polarity"),
                },
                Field {
                    name: "iten",
                    description: Some("COMP channel interrupt enable."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 6 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "hyst",
                    description: Some("COMP channel hysteresis selection."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Hysteresis"),
                },
                Field {
                    name: "pwrmode",
                    description: Some("Power mode of the COMP channel."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 12 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("PowerMode"),
                },
                Field {
                    name: "inmsel",
                    description: Some("COMP channel inverting input selection. See RM0492 Table 143."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 4,
                    array: None,
                    enumm: Some("Inm"),
                },
                Field {
                    name: "inpsel1",
                    description: Some(
                        "COMP non-inverting input selection bit 1. See RM0492 Table 142: INPSEL0 (CFGR2) = 1: COMP1_INP1; else INPSEL2/INPSEL1 = 00: COMP1_INP2, 01: COMP1_INP3, 1x: dac1_out1.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 20 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "inpsel2",
                    description: Some("COMP non-inverting input selection bit 2. See INPSEL1 and RM0492 Table 142."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 22 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "blanking",
                    description: Some("COMP channel blanking source selection."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 24 }),
                    bit_size: 4,
                    array: None,
                    enumm: Some("Blanking"),
                },
                Field {
                    name: "lock",
                    description: Some("Lock. Set by software, cleared by system reset. Makes COMP_CFGR1 read-only."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Cfgr2",
            extends: None,
            description: Some("Comparator configuration register 2."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "inpsel0",
                    description: Some("COMP non-inverting input selection bit 0. See INPSEL1 and RM0492 Table 142."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "lock",
                    description: Some("Lock. Set by software, cleared by system reset. Makes COMP_CFGR2 read-only."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "IcfrSingle",
            extends: None,
            description: Some("Comparator interrupt clear flag register."),
            bit_size: 32,
            fields: &[Field {
                name: "ccif",
                description: Some("Clear COMP channel interrupt flag. Writing 1 clears the CIF flag in COMP_SR."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                bit_size: 1,
                array: None,
                enumm: None,
            }],
        },
        FieldSet {
            name: "SrSingle",
            extends: None,
            description: Some("Comparator status register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "cval",
                    description: Some("COMP channel output status, taking POLARITY and BLANKING into account."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "cif",
                    description: Some(
                        "COMP channel interrupt flag. Set by hardware when the COMP channel output is set, cleared by writing 1 to CCIF in COMP_ICFR.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[
        Enum {
            name: "Blanking",
            description: None,
            bit_size: 4,
            variants: &[
                EnumVariant {
                    name: "Blank1",
                    description: Some("tim1_oc5."),
                    value: 1,
                },
                EnumVariant {
                    name: "Blank2",
                    description: Some("tim2_oc3."),
                    value: 2,
                },
                EnumVariant {
                    name: "Blank3",
                    description: Some("tim3_oc3."),
                    value: 3,
                },
                EnumVariant {
                    name: "Blank4",
                    description: Some("tim3_oc4."),
                    value: 4,
                },
                EnumVariant {
                    name: "Blank5",
                    description: Some("lptim1_ch2."),
                    value: 5,
                },
                EnumVariant {
                    name: "Blank6",
                    description: Some("lptim2_ch2."),
                    value: 6,
                },
                EnumVariant {
                    name: "NoBlanking",
                    description: Some("No blanking."),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Hysteresis",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "High",
                    description: Some("High hysteresis."),
                    value: 3,
                },
                EnumVariant {
                    name: "Low",
                    description: Some("Low hysteresis."),
                    value: 1,
                },
                EnumVariant {
                    name: "Medium",
                    description: Some("Medium hysteresis."),
                    value: 2,
                },
                EnumVariant {
                    name: "None",
                    description: Some("No hysteresis."),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Inm",
            description: None,
            bit_size: 4,
            variants: &[
                EnumVariant {
                    name: "Dac1",
                    description: Some("dac1_out1."),
                    value: 4,
                },
                EnumVariant {
                    name: "HalfVRef",
                    description: Some("1/2 VREFINT."),
                    value: 1,
                },
                EnumVariant {
                    name: "Inm1",
                    description: Some("COMP1_INM1 GPIO."),
                    value: 5,
                },
                EnumVariant {
                    name: "Inm2",
                    description: Some("COMP1_INM2 GPIO."),
                    value: 6,
                },
                EnumVariant {
                    name: "Inm3",
                    description: Some("COMP1_INM3 GPIO."),
                    value: 7,
                },
                EnumVariant {
                    name: "QuarterVBat",
                    description: Some("VBAT/4."),
                    value: 9,
                },
                EnumVariant {
                    name: "QuarterVRef",
                    description: Some("1/4 VREFINT."),
                    value: 0,
                },
                EnumVariant {
                    name: "ThreeQuarterVRef",
                    description: Some("3/4 VREFINT."),
                    value: 2,
                },
                EnumVariant {
                    name: "VRef",
                    description: Some("VREFINT."),
                    value: 3,
                },
                EnumVariant {
                    name: "VSense",
                    description: Some("VSENSE (temperature sensor)."),
                    value: 8,
                },
            ],
        },
        Enum {
            name: "Polarity",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "Inverted",
                    description: Some("Output is inverted."),
                    value: 1,
                },
                EnumVariant {
                    name: "NotInverted",
                    description: Some("Output is not inverted."),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "PowerMode",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "HighSpeed",
                    description: Some("High speed / high power."),
                    value: 0,
                },
                EnumVariant {
                    name: "MediumSpeed",
                    description: Some("Medium speed / medium power."),
                    value: 1,
                },
                EnumVariant {
                    name: "MediumSpeed2",
                    description: Some("Medium speed / medium power (same as MediumSpeed)."),
                    value: 2,
                },
                EnumVariant {
                    name: "UltraLow",
                    description: Some("Ultra-low power."),
                    value: 3,
                },
            ],
        },
    ],
};
