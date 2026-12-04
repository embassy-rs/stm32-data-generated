
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Gpio",
        extends: None,
        description: Some("General-purpose I/Os"),
        items: &[
            BlockItem {
                name: "moder",
                description: Some("GPIO port mode register"),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Moder"),
                }),
            },
            BlockItem {
                name: "otyper",
                description: Some("GPIO port output type register"),
                array: None,
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Otyper"),
                }),
            },
            BlockItem {
                name: "ospeedr",
                description: Some("GPIO port output speed register"),
                array: None,
                byte_offset: 0x8,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Ospeedr"),
                }),
            },
            BlockItem {
                name: "pupdr",
                description: Some("GPIO port pull-up/pull-down register"),
                array: None,
                byte_offset: 0xc,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Pupdr"),
                }),
            },
            BlockItem {
                name: "idr",
                description: Some("GPIO port input data register"),
                array: None,
                byte_offset: 0x10,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Idr"),
                }),
            },
            BlockItem {
                name: "odr",
                description: Some("GPIO port output data register"),
                array: None,
                byte_offset: 0x14,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Odr"),
                }),
            },
            BlockItem {
                name: "bsrr",
                description: Some("GPIO port bit set/reset register"),
                array: None,
                byte_offset: 0x18,
                inner: BlockItemInner::Register(Register {
                    access: Access::Write,
                    bit_size: 32,
                    fieldset: Some("Bsrr"),
                }),
            },
            BlockItem {
                name: "lckr",
                description: Some("GPIO port configuration lock register"),
                array: None,
                byte_offset: 0x1c,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lckr"),
                }),
            },
            BlockItem {
                name: "afr",
                description: Some(
                    "GPIO alternate function registers. The register described in the datasheet as AFRL is index 0 in this array, and AFRH is index 1. Note that when operating on AFRH, you need to subtract 8 from any operations on the field array it contains -- the alternate function for pin 9 is at index 1, for instance.",
                ),
                array: Some(Array::Regular(RegularArray { len: 2, stride: 4 })),
                byte_offset: 0x20,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Afr"),
                }),
            },
            BlockItem {
                name: "brr",
                description: Some(
                    "GPIO port bit reset register (not available on STM32F2, F4, F7, H742/743/745/747/750/753/755/757, H72x/73x, H7A3/7B3/7B0 and L1 Cat.1/2/3)",
                ),
                array: None,
                byte_offset: 0x28,
                inner: BlockItemInner::Register(Register {
                    access: Access::Write,
                    bit_size: 32,
                    fieldset: Some("Brr"),
                }),
            },
            BlockItem {
                name: "hslvr",
                description: Some(
                    "GPIO high-speed low-voltage register (only on STM32U5, U3, H5 and WBA6 ports D/E/G)",
                ),
                array: None,
                byte_offset: 0x2c,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Hslvr"),
                }),
            },
            BlockItem {
                name: "seccfgr",
                description: Some(
                    "GPIO secure configuration register (only on STM32L5, U5, U3, H5 except H503, WBA, N6, G5 and MP1 GPIOZ)",
                ),
                array: None,
                byte_offset: 0x30,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Seccfgr"),
                }),
            },
            BlockItem {
                name: "privcfgr",
                description: Some("GPIO privileged configuration register (only on STM32N6)"),
                array: None,
                byte_offset: 0x34,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Privcfgr"),
                }),
            },
            BlockItem {
                name: "rcfglockr",
                description: Some("GPIO resource configuration lock register (only on STM32N6)"),
                array: None,
                byte_offset: 0x38,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Rcfglockr"),
                }),
            },
            BlockItem {
                name: "delayr",
                description: Some(
                    "GPIO delay registers (only on STM32N6). Index 0 is DELAYRL (pins 0-7), index 1 is DELAYRH (pins 8-15).",
                ),
                array: Some(Array::Regular(RegularArray { len: 2, stride: 4 })),
                byte_offset: 0x40,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Delayr"),
                }),
            },
            BlockItem {
                name: "advcfgr",
                description: Some(
                    "GPIO advanced configuration registers (only on STM32N6). Index 0 is ADVCFGRL (pins 0-7), index 1 is ADVCFGRH (pins 8-15).",
                ),
                array: Some(Array::Regular(RegularArray { len: 2, stride: 4 })),
                byte_offset: 0x48,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Advcfgr"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Advcfgr",
            extends: None,
            description: Some(
                "GPIO advanced configuration register (only on STM32N6). Contains 8 groups of fields, for pins 0-7 (ADVCFGRL) or pins 8-15 (ADVCFGRH).",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "dlypath",
                    description: Some(
                        "Delay path selection: 0 = delay in the output path, 1 = delay in the input path",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 8, stride: 4 })),
                    enumm: None,
                },
                Field {
                    name: "de",
                    description: Some("Input/output data double edge selection"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 8, stride: 4 })),
                    enumm: None,
                },
                Field {
                    name: "invclk",
                    description: Some(
                        "Clock inversion selection: 0 = retime on rising edge, 1 = retime on falling edge",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 8, stride: 4 })),
                    enumm: None,
                },
                Field {
                    name: "ret",
                    description: Some("Data retiming enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 8, stride: 4 })),
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Afr",
            extends: None,
            description: Some(
                "GPIO alternate function register. This contains an array of 8 fields, which correspond to pins 0-7 of the port (for AFRL) or pins 8-15 of the port (for AFRH).",
            ),
            bit_size: 32,
            fields: &[Field {
                name: "afr",
                description: Some(
                    "Alternate function selection for one of the pins controlled by this register (0-7).",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 4,
                array: Some(Array::Regular(RegularArray { len: 8, stride: 4 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Brr",
            extends: None,
            description: Some(
                "GPIO port bit reset register (not available on STM32F2, F4, F7, H742/743/745/747/750/753/755/757, H72x/73x, H7A3/7B3/7B0 and L1 Cat.1/2/3)",
            ),
            bit_size: 32,
            fields: &[Field {
                name: "br",
                description: Some("Port x reset bit y (y= 0..15)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Bsrr",
            extends: None,
            description: Some("GPIO port bit set/reset register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "bs",
                    description: Some("Port x set bit y (y= 0..15)"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "br",
                    description: Some("Port x reset bit y (y= 0..15)"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Delayr",
            extends: None,
            description: Some(
                "GPIO delay register (only on STM32N6). Contains 8 fields, for pins 0-7 (DELAYRL) or pins 8-15 (DELAYRH).",
            ),
            bit_size: 32,
            fields: &[Field {
                name: "dly",
                description: Some("Delay setup: 0 = no delay, 1 = 0.3 ns, n (2..13) = n * 0.25 ns, 14-15 = 3.25 ns"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 4,
                array: Some(Array::Regular(RegularArray { len: 8, stride: 4 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Hslvr",
            extends: None,
            description: Some("GPIO high-speed low-voltage register"),
            bit_size: 32,
            fields: &[Field {
                name: "hslv",
                description: Some("Port x high-speed low-voltage configuration (y = 0..15)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Idr",
            extends: None,
            description: Some("GPIO port input data register"),
            bit_size: 32,
            fields: &[Field {
                name: "idr",
                description: Some("Port input data (y = 0..15)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                enumm: Some("Idr"),
            }],
        },
        FieldSet {
            name: "Lckr",
            extends: None,
            description: Some("GPIO port configuration lock register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "lck",
                    description: Some("Port configuration locked"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "lckk",
                    description: Some("Port configuration lock key active"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Moder",
            extends: None,
            description: Some("GPIO port mode register"),
            bit_size: 32,
            fields: &[Field {
                name: "moder",
                description: Some("Port x configuration bits (y = 0..15)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 2,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 2 })),
                enumm: Some("Moder"),
            }],
        },
        FieldSet {
            name: "Odr",
            extends: None,
            description: Some("GPIO port output data register"),
            bit_size: 32,
            fields: &[Field {
                name: "odr",
                description: Some("Port output data (y = 0..15)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                enumm: Some("Odr"),
            }],
        },
        FieldSet {
            name: "Ospeedr",
            extends: None,
            description: Some("GPIO port output speed register"),
            bit_size: 32,
            fields: &[Field {
                name: "ospeedr",
                description: Some("Port x configuration bits (y = 0..15)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 2,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 2 })),
                enumm: Some("Ospeedr"),
            }],
        },
        FieldSet {
            name: "Otyper",
            extends: None,
            description: Some("GPIO port output type register"),
            bit_size: 32,
            fields: &[Field {
                name: "ot",
                description: Some("Port x configuration bits (y = 0..15)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                enumm: Some("Ot"),
            }],
        },
        FieldSet {
            name: "Privcfgr",
            extends: None,
            description: Some("GPIO privileged configuration register"),
            bit_size: 32,
            fields: &[Field {
                name: "priv_",
                description: Some("I/O pin y privileged-only configuration (y = 0..15)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Pupdr",
            extends: None,
            description: Some("GPIO port pull-up/pull-down register"),
            bit_size: 32,
            fields: &[Field {
                name: "pupdr",
                description: Some("Port x configuration bits (y = 0..15)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 2,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 2 })),
                enumm: Some("Pupdr"),
            }],
        },
        FieldSet {
            name: "Rcfglockr",
            extends: None,
            description: Some("GPIO resource configuration lock register"),
            bit_size: 32,
            fields: &[Field {
                name: "rlock",
                description: Some("I/O pin y resource lock, locks SECy and PRIVy until reset (y = 0..15)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Seccfgr",
            extends: None,
            description: Some("GPIO secure configuration register"),
            bit_size: 32,
            fields: &[Field {
                name: "sec",
                description: Some("I/O pin y secure configuration (y = 0..15)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                enumm: None,
            }],
        },
    ],
    enums: &[
        Enum {
            name: "Idr",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "High",
                    description: Some("Input is logic high"),
                    value: 1,
                },
                EnumVariant {
                    name: "Low",
                    description: Some("Input is logic low"),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Moder",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Alternate",
                    description: Some("Alternate function mode"),
                    value: 2,
                },
                EnumVariant {
                    name: "Analog",
                    description: Some("Analog mode"),
                    value: 3,
                },
                EnumVariant {
                    name: "Input",
                    description: Some("Input mode (reset state)"),
                    value: 0,
                },
                EnumVariant {
                    name: "Output",
                    description: Some("General purpose output mode"),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "Odr",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "High",
                    description: Some("Set output to logic high"),
                    value: 1,
                },
                EnumVariant {
                    name: "Low",
                    description: Some("Set output to logic low"),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Ospeedr",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "HighSpeed",
                    description: Some("High speed (low speed on STM32F0/F3, which only have 3 speeds)"),
                    value: 2,
                },
                EnumVariant {
                    name: "LowSpeed",
                    description: Some("Low speed"),
                    value: 0,
                },
                EnumVariant {
                    name: "MediumSpeed",
                    description: Some("Medium speed"),
                    value: 1,
                },
                EnumVariant {
                    name: "VeryHighSpeed",
                    description: Some("Very high speed (high speed on STM32F0/F3; reserved on STM32WBA)"),
                    value: 3,
                },
            ],
        },
        Enum {
            name: "Ot",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "OpenDrain",
                    description: Some("Output open-drain"),
                    value: 1,
                },
                EnumVariant {
                    name: "PushPull",
                    description: Some("Output push-pull (reset state)"),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Pupdr",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Floating",
                    description: Some("No pull-up, pull-down"),
                    value: 0,
                },
                EnumVariant {
                    name: "PullDown",
                    description: Some("Pull-down"),
                    value: 2,
                },
                EnumVariant {
                    name: "PullUp",
                    description: Some("Pull-up"),
                    value: 1,
                },
            ],
        },
    ],
};
