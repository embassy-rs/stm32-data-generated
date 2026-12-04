
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Comp",
        extends: None,
        description: Some("General purpose comparators."),
        items: &[BlockItem {
            name: "csr",
            description: Some("control and status register."),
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
        description: Some("control and status register."),
        bit_size: 32,
        fields: &[
            Field {
                name: "en",
                description: Some("Comparator enable."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "inp_dac",
                description: Some("Comparator non-inverting input connection to DAC output."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "pwrmode",
                description: Some(
                    "Comparator power mode (STM32F303xB/C, F358 only). COMP1/2: 00 high speed, 01 medium, 10 low, 11 ultra-low power; COMP3..7: reversed (00 ultra-low power .. 11 high speed).",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                bit_size: 2,
                array: None,
                enumm: None,
            },
            Field {
                name: "inmsel",
                description: Some(
                    "Comparator inverting input selection. INMSEL[3] (bit 22) only on COMP2/4/6 of STM32F303x6/8, F328 and F334.",
                ),
                bit_offset: BitOffset::Cursed(CursedBitOffset {
                    ranges: &[4..=6, 22..=22],
                }),
                bit_size: 4,
                array: None,
                enumm: Some("Inm"),
            },
            Field {
                name: "inpsel",
                description: Some("Comparator non-inverting input selection."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 7 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "winmode",
                description: Some("Window mode enable (available on even comparators)."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "outsel",
                description: Some("Comparator output selection."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 10 }),
                bit_size: 4,
                array: None,
                enumm: None,
            },
            Field {
                name: "polarity",
                description: Some("Comparator output polarity."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 15 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "hyst",
                description: Some("Comparator hysteresis."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                bit_size: 2,
                array: None,
                enumm: Some("Hysteresis"),
            },
            Field {
                name: "blanking",
                description: Some("Comparator blanking source."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 18 }),
                bit_size: 3,
                array: None,
                enumm: None,
            },
            Field {
                name: "value",
                description: Some("Comparator output."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 30 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "lock",
                description: Some("Comparator lock."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
        ],
    }],
    enums: &[
        Enum {
            name: "Hysteresis",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "High",
                    description: Some("High hysteresis"),
                    value: 3,
                },
                EnumVariant {
                    name: "Low",
                    description: Some("Low hysteresis"),
                    value: 1,
                },
                EnumVariant {
                    name: "Medium",
                    description: Some("Medium hysteresis"),
                    value: 2,
                },
                EnumVariant {
                    name: "None",
                    description: Some("No hysteresis"),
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
                    description: Some("PA4 or DAC1_CH1 output if enabled."),
                    value: 4,
                },
                EnumVariant {
                    name: "Dac2",
                    description: Some("PA5 or DAC1_CH2 output if enabled."),
                    value: 5,
                },
                EnumVariant {
                    name: "Dac2Ch1",
                    description: Some("DAC2_CH1 output (COMP2/4/6 of STM32F303x6/8, F328 and F334 only)."),
                    value: 8,
                },
                EnumVariant {
                    name: "HalfVRef",
                    description: Some("1/2 VREFINT."),
                    value: 1,
                },
                EnumVariant {
                    name: "Inm1",
                    description: Some(
                        "GPIO. COMP1: PA0, COMP2: PA2, COMP3: PD15, COMP4: PE8, COMP5: PD13, COMP6: PD10, COMP7: PC0.",
                    ),
                    value: 6,
                },
                EnumVariant {
                    name: "Inm2",
                    description: Some(
                        "GPIO. COMP3: PB12, COMP4: PB2, COMP5: PB10, COMP6: PB15. Reserved on COMP1/2/7.",
                    ),
                    value: 7,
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
            ],
        },
    ],
};
