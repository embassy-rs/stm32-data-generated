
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
                bit_size: 16,
                fieldset: Some("Csr"),
            }),
        }],
    }],
    fieldsets: &[FieldSet {
        name: "Csr",
        extends: None,
        description: Some("control and status register."),
        bit_size: 16,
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
                description: Some("Comparator 1 non inverting input connection to DAC output. Only available on COMP1"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "pwrmode",
                description: Some("Comparator power mode."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                bit_size: 2,
                array: None,
                enumm: Some("PowerMode"),
            },
            Field {
                name: "inmsel",
                description: Some("Comparator inverting input selection."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                bit_size: 3,
                array: None,
                enumm: Some("Inm"),
            },
            Field {
                name: "winmode",
                description: Some("Window mode enable. Only available on COMP2"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 7 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "outsel",
                description: Some("Comparator output selection."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                bit_size: 3,
                array: None,
                enumm: None,
            },
            Field {
                name: "polarity",
                description: Some("Comparator output polarity."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 11 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "hyst",
                description: Some("Comparator hysteresis."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 12 }),
                bit_size: 2,
                array: None,
                enumm: Some("Hysteresis"),
            },
            Field {
                name: "value",
                description: Some("Comparator output."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 14 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "lock",
                description: Some("Comparator lock."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 15 }),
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
            bit_size: 3,
            variants: &[
                EnumVariant {
                    name: "Dac1",
                    description: Some("PA4, with DAC1_OUT1 if enabled."),
                    value: 4,
                },
                EnumVariant {
                    name: "Dac2",
                    description: Some("PA5, with DAC1_OUT2 if present and enabled."),
                    value: 5,
                },
                EnumVariant {
                    name: "HalfVRef",
                    description: Some("1/2 VREFINT."),
                    value: 1,
                },
                EnumVariant {
                    name: "Inm1",
                    description: Some("GPIO. COMP1: PA0, COMP2: PA2."),
                    value: 6,
                },
                EnumVariant {
                    name: "Inm2",
                    description: Some("PA6, with DAC2_OUT1 if enabled (STM32F37x only, reserved on STM32F0)."),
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
            name: "PowerMode",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "HighSpeed",
                    description: Some("High speed / full power."),
                    value: 0,
                },
                EnumVariant {
                    name: "LowSpeed",
                    description: Some("Low speed / low power."),
                    value: 2,
                },
                EnumVariant {
                    name: "MediumSpeed",
                    description: Some("Medium speed / medium power."),
                    value: 1,
                },
                EnumVariant {
                    name: "UltraLow",
                    description: Some("Very-low speed / ultra-low power."),
                    value: 3,
                },
            ],
        },
    ],
};
