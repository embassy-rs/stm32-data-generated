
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
                description: Some(
                    "Comparator non-inverting input selector for window mode. Must be kept at zero on STM32U535/545 (no window mode).",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 11 }),
                bit_size: 1,
                array: None,
                enumm: Some("WindowMode"),
            },
            Field {
                name: "winout",
                description: Some(
                    "Comparator output selector. Must be kept at zero on STM32U535/545 (no window mode).",
                ),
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
                    description: Some("COMP1: TIM1_OC5. COMP2: TIM3_OC4."),
                    value: 1,
                },
                EnumVariant {
                    name: "Blank2",
                    description: Some("COMP1: TIM2_OC3. COMP2: TIM8_OC5 (not available on STM32WBA)."),
                    value: 2,
                },
                EnumVariant {
                    name: "Blank3",
                    description: Some("COMP1: TIM3_OC3. COMP2: TIM15_OC1 (not available on STM32WBA)."),
                    value: 4,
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
                    description: Some("DAC1 channel 1 (open on STM32WBA)."),
                    value: 4,
                },
                EnumVariant {
                    name: "Dac2",
                    description: Some("DAC1 channel 2 (open on STM32WBA)."),
                    value: 5,
                },
                EnumVariant {
                    name: "HalfVRef",
                    description: Some("1/2 VREFINT."),
                    value: 1,
                },
                EnumVariant {
                    name: "Inm1",
                    description: Some("COMPx_INM1 GPIO."),
                    value: 6,
                },
                EnumVariant {
                    name: "Inm2",
                    description: Some("COMPx_INM2 GPIO (open on STM32WBA)."),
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
                    description: Some("High speed."),
                    value: 0,
                },
                EnumVariant {
                    name: "IntermediateSpeed",
                    description: Some(
                        "Intermediate speed and power on STM32WBA. Medium speed and power on STM32U5 (same as MediumSpeed).",
                    ),
                    value: 1,
                },
                EnumVariant {
                    name: "MediumSpeed",
                    description: Some("Medium speed and power."),
                    value: 2,
                },
                EnumVariant {
                    name: "UltraLow",
                    description: Some("Ultra-low power."),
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
