
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Comp",
        extends: None,
        description: Some("Comparator."),
        items: &[BlockItem {
            name: "csr",
            description: Some("Comparator control and status register."),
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
        description: Some("Comparator control and status register."),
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
                name: "inmsel",
                description: Some("Comparator signal selector for inverting input INM."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                bit_size: 4,
                array: None,
                enumm: Some("Inm"),
            },
            Field {
                name: "inpsel",
                description: Some(
                    "Comparator signal selector for non-inverting input INP. 3 bits on COMP1, 2 bits (bit 10 reserved) on COMP2.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                bit_size: 3,
                array: None,
                enumm: None,
            },
            Field {
                name: "winmode",
                description: Some("Comparator non-inverting input selector for window mode."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 11 }),
                bit_size: 1,
                array: None,
                enumm: Some("WindowMode"),
            },
            Field {
                name: "winout",
                description: Some("Comparator output selector."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 14 }),
                bit_size: 1,
                array: None,
                enumm: Some("WindowOut"),
            },
            Field {
                name: "polarity",
                description: Some("Comparator polarity selector."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 15 }),
                bit_size: 1,
                array: None,
                enumm: Some("Polarity"),
            },
            Field {
                name: "hyst",
                description: Some("Comparator hysteresis selector."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                bit_size: 2,
                array: None,
                enumm: Some("Hysteresis"),
            },
            Field {
                name: "pwrmode",
                description: Some("Comparator power mode selector."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 18 }),
                bit_size: 2,
                array: None,
                enumm: Some("PowerMode"),
            },
            Field {
                name: "blanksel",
                description: Some("Comparator blanking source selector."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 20 }),
                bit_size: 5,
                array: None,
                enumm: Some("Blanking"),
            },
            Field {
                name: "value",
                description: Some("Comparator output status."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 30 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "lock",
                description: Some("CSR register lock (set only, cleared by system reset)."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
        ],
    }],
    enums: &[
        Enum {
            name: "Blanking",
            description: None,
            bit_size: 5,
            variants: &[
                EnumVariant {
                    name: "Blank1",
                    description: Some("TIM1 OC4."),
                    value: 1,
                },
                EnumVariant {
                    name: "Blank2",
                    description: Some("TIM1 OC5."),
                    value: 2,
                },
                EnumVariant {
                    name: "Blank3",
                    description: Some("TIM2 OC3."),
                    value: 4,
                },
                EnumVariant {
                    name: "Blank4",
                    description: Some("TIM3 OC3."),
                    value: 8,
                },
                EnumVariant {
                    name: "Blank5",
                    description: Some("TIM15 OC2."),
                    value: 16,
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
                    description: Some("DAC channel 1."),
                    value: 4,
                },
                EnumVariant {
                    name: "HalfVRef",
                    description: Some("1/2 VREFINT."),
                    value: 1,
                },
                EnumVariant {
                    name: "Inm1",
                    description: Some("COMPx_INM1 GPIO."),
                    value: 5,
                },
                EnumVariant {
                    name: "Inm2",
                    description: Some("COMPx_INM2 GPIO."),
                    value: 6,
                },
                EnumVariant {
                    name: "Inm3",
                    description: Some("COMPx_INM3 GPIO."),
                    value: 7,
                },
                EnumVariant {
                    name: "Inm4",
                    description: Some("COMPx_INM4 GPIO."),
                    value: 8,
                },
                EnumVariant {
                    name: "Inm5",
                    description: Some("COMPx_INM5 GPIO."),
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
                    description: Some("Low speed / low power."),
                    value: 3,
                },
            ],
        },
        Enum {
            name: "WindowMode",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "OtherInpsel",
                    description: Some("INP signal of the other comparator of the pair (required for window mode)."),
                    value: 1,
                },
                EnumVariant {
                    name: "ThisInpsel",
                    description: Some("Signal selected with the INPSEL bitfield of this register."),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "WindowOut",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "OwnValue",
                    description: Some("This comparator's VALUE."),
                    value: 0,
                },
                EnumVariant {
                    name: "XorValue",
                    description: Some("COMP1_VALUE XOR COMP2_VALUE (required for window mode)."),
                    value: 1,
                },
            ],
        },
    ],
};
