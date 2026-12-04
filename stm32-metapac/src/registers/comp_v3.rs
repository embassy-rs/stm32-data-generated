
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
                name: "pwrmode",
                description: Some("Comparator power mode selector."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                bit_size: 2,
                array: None,
                enumm: Some("PowerMode"),
            },
            Field {
                name: "inmsel",
                description: Some("Comparator signal selector for inverting input INM."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                bit_size: 3,
                array: None,
                enumm: Some("Inm"),
            },
            Field {
                name: "inpsel",
                description: Some(
                    "Comparator signal selector for non-inverting input INP. Bit 8 (INPSEL[1]) only on STM32L41x-L46x, WB, WL and L5 COMP1; reserved on STM32L47x-L4Ax, L4+ and L5 COMP2.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 7 }),
                bit_size: 2,
                array: None,
                enumm: None,
            },
            Field {
                name: "winmode",
                description: Some(
                    "Window mode selection bit (COMP2 only). Connects the non-inverting input of COMP2 to the one of COMP1.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                bit_size: 1,
                array: None,
                enumm: None,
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
                name: "blanking",
                description: Some("Comparator blanking source selector."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 18 }),
                bit_size: 3,
                array: None,
                enumm: Some("Blanking"),
            },
            Field {
                name: "brgen",
                description: Some("Scaler bridge enable."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 22 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "scalen",
                description: Some("Voltage scaler enable."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 23 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "inmesel",
                description: Some(
                    "Inverting input extended selection, used when INMSEL = INM2. Only on STM32L41x-L46x, WB and WL; reserved on STM32L47x-L4Ax, L4+ and L5.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 25 }),
                bit_size: 2,
                array: None,
                enumm: None,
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
            bit_size: 3,
            variants: &[
                EnumVariant {
                    name: "Blank1",
                    description: Some("COMP1: TIM1 OC5. COMP2: TIM1 OC5 on WB/WL, TIM3 OC4 on L5, reserved on L4/L4+."),
                    value: 1,
                },
                EnumVariant {
                    name: "Blank2",
                    description: Some("COMP1: TIM2 OC3. COMP2: TIM2 OC3 on WB/WL, TIM8 OC5 on L5, reserved on L4/L4+."),
                    value: 2,
                },
                EnumVariant {
                    name: "Blank3",
                    description: Some(
                        "COMP1: TIM3 OC3 on L5, reserved elsewhere. COMP2: TIM15 OC1 on L4/L4+/L5, reserved on WB/WL.",
                    ),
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
            bit_size: 3,
            variants: &[
                EnumVariant {
                    name: "Dac1",
                    description: Some("DAC channel 1 (reserved on WB)."),
                    value: 4,
                },
                EnumVariant {
                    name: "Dac2",
                    description: Some("DAC channel 2 (reserved on WB and WL)."),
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
                    description: Some("COMPx_INM2 GPIO. On STM32L41x-L46x, WB and WL the GPIO is selected by INMESEL."),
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
                    name: "MediumSpeed",
                    description: Some("Medium speed."),
                    value: 1,
                },
                EnumVariant {
                    name: "MediumSpeed2",
                    description: Some("Medium speed (same as MediumSpeed)."),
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
