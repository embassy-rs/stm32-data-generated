
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Rng",
        extends: None,
        description: Some("Random number generator"),
        items: &[
            BlockItem {
                name: "cr",
                description: Some("control register"),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cr"),
                }),
            },
            BlockItem {
                name: "sr",
                description: Some("status register"),
                array: None,
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Sr"),
                }),
            },
            BlockItem {
                name: "dr",
                description: Some("data register"),
                array: None,
                byte_offset: 0x8,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: None,
                }),
            },
            BlockItem {
                name: "htcr",
                description: Some(
                    "health test control register. The magic number 0x17590ABC must be written immediately before every read or write of this register",
                ),
                array: None,
                byte_offset: 0x10,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Htcr"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Cr",
            extends: None,
            description: Some("control register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "rngen",
                    description: Some("Random number generator enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ie",
                    description: Some("Interrupt enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ced",
                    description: Some("Clock error detection"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "rng_config3",
                    description: Some("RNG configuration 3"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 4,
                    array: None,
                    enumm: Some("RngConfig3"),
                },
                Field {
                    name: "nistc",
                    description: Some("NIST custom"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 12 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Nistc"),
                },
                Field {
                    name: "rng_config2",
                    description: Some("RNG configuration 2"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 13 }),
                    bit_size: 3,
                    array: None,
                    enumm: Some("RngConfig2"),
                },
                Field {
                    name: "clkdiv",
                    description: Some("Clock divider factor"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 4,
                    array: None,
                    enumm: Some("Clkdiv"),
                },
                Field {
                    name: "rng_config1",
                    description: Some("RNG configuration 1"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 20 }),
                    bit_size: 6,
                    array: None,
                    enumm: Some("RngConfig1"),
                },
                Field {
                    name: "condrst",
                    description: Some("Conditioning soft reset"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 30 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "configlock",
                    description: Some("Config Lock"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Htcr",
            extends: None,
            description: Some("Health test control register"),
            bit_size: 32,
            fields: &[Field {
                name: "htcfg",
                description: Some("Health test configuration"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 32,
                array: None,
                enumm: Some("Htcfg"),
            }],
        },
        FieldSet {
            name: "Sr",
            extends: None,
            description: Some("status register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "drdy",
                    description: Some("Data ready"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "cecs",
                    description: Some("Clock error current status"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "secs",
                    description: Some("Seed error current status"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ceis",
                    description: Some("Clock error interrupt status"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "seis",
                    description: Some("Seed error interrupt status"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 6 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[
        Enum {
            name: "Clkdiv",
            description: None,
            bit_size: 4,
            variants: &[
                EnumVariant {
                    name: "Div1024",
                    description: Some("Divide RNG clock by 2^10"),
                    value: 10,
                },
                EnumVariant {
                    name: "Div128",
                    description: Some("Divide RNG clock by 2^7"),
                    value: 7,
                },
                EnumVariant {
                    name: "Div16",
                    description: Some("Divide RNG clock by 2^4"),
                    value: 4,
                },
                EnumVariant {
                    name: "Div16384",
                    description: Some("Divide RNG clock by 2^14"),
                    value: 14,
                },
                EnumVariant {
                    name: "Div2",
                    description: Some("Divide RNG clock by 2^1"),
                    value: 1,
                },
                EnumVariant {
                    name: "Div2048",
                    description: Some("Divide RNG clock by 2^11"),
                    value: 11,
                },
                EnumVariant {
                    name: "Div256",
                    description: Some("Divide RNG clock by 2^8"),
                    value: 8,
                },
                EnumVariant {
                    name: "Div32",
                    description: Some("Divide RNG clock by 2^5"),
                    value: 5,
                },
                EnumVariant {
                    name: "Div32768",
                    description: Some("Divide RNG clock by 2^15"),
                    value: 15,
                },
                EnumVariant {
                    name: "Div4",
                    description: Some("Divide RNG clock by 2^2"),
                    value: 2,
                },
                EnumVariant {
                    name: "Div4096",
                    description: Some("Divide RNG clock by 2^12"),
                    value: 12,
                },
                EnumVariant {
                    name: "Div512",
                    description: Some("Divide RNG clock by 2^9"),
                    value: 9,
                },
                EnumVariant {
                    name: "Div64",
                    description: Some("Divide RNG clock by 2^6"),
                    value: 6,
                },
                EnumVariant {
                    name: "Div8",
                    description: Some("Divide RNG clock by 2^3"),
                    value: 3,
                },
                EnumVariant {
                    name: "Div8192",
                    description: Some("Divide RNG clock by 2^13"),
                    value: 13,
                },
                EnumVariant {
                    name: "NoDiv",
                    description: Some("Internal RNG clock after divider is similar to incoming RNG clock"),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Htcfg",
            description: None,
            bit_size: 32,
            variants: &[EnumVariant {
                name: "Magic",
                description: Some(
                    "Magic number to be written immediately before any read or write of HTCR (0x1759_0ABC). The recommended HTCR value is product-specific (0x0000_AA74 on STM32L4P5/Q5, STM32H72x/73x and STM32WL, 0x0000_A2B3 on STM32L5, 0x0000_72AC on STM32H7A3/B3/B0)",
                ),
                value: 391711420,
            }],
        },
        Enum {
            name: "Nistc",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "Custom",
                    description: Some("Custom values for NIST compliant RNG"),
                    value: 1,
                },
                EnumVariant {
                    name: "Default",
                    description: Some(
                        "Hardware default values for NIST compliant RNG. In this configuration per 128-bit output two conditioning loops are performed and 256 bits of noise source are used",
                    ),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "RngConfig1",
            description: None,
            bit_size: 6,
            variants: &[
                EnumVariant {
                    name: "ConfigB",
                    description: Some("Recommended value for configuration B (NISTC = 1, not NIST certifiable)"),
                    value: 24,
                },
                EnumVariant {
                    name: "ConfigC",
                    description: Some(
                        "Recommended value for configuration C (NISTC = 0, not NIST certifiable). Labeled configuration A in RM0432 (STM32L4P5/Q5) and RM0468 (STM32H72x/73x)",
                    ),
                    value: 15,
                },
            ],
        },
        Enum {
            name: "RngConfig2",
            description: None,
            bit_size: 3,
            variants: &[
                EnumVariant {
                    name: "ConfigBC",
                    description: Some("Recommended value for configurations B and C"),
                    value: 0,
                },
                EnumVariant {
                    name: "LowPower",
                    description: Some(
                        "Recommended instead of 0 when RNG power consumption is critical (not documented in RM0432 for STM32L4P5/Q5 nor in RM0468 for STM32H72x/73x)",
                    ),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "RngConfig3",
            description: None,
            bit_size: 4,
            variants: &[
                EnumVariant {
                    name: "ConfigB",
                    description: Some("Recommended value for configuration B (not NIST certifiable)"),
                    value: 0,
                },
                EnumVariant {
                    name: "ConfigC",
                    description: Some(
                        "Recommended value for configuration C (not NIST certifiable). Ignored by the RNG since configuration C uses NISTC = 0",
                    ),
                    value: 13,
                },
            ],
        },
    ],
};
