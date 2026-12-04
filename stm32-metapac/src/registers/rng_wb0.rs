
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Rng",
        extends: None,
        description: Some("Random number generator"),
        items: &[
            BlockItem {
                name: "cr",
                description: Some("configuration register"),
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
                description: Some("status flag register"),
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
                description: Some(
                    "value register (RNG_VAL). Bits 15:0 hold a 16-bit random value, bits 31:16 are reserved",
                ),
                array: None,
                byte_offset: 0x8,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: None,
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Cr",
            extends: None,
            description: Some("configuration register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "rng_dis",
                    description: Some(
                        "RNG disable. 0 = RNG enabled (reset value), 1 = RNG disabled and its oscillators powered down",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "tst_clk",
                    description: Some(
                        "RNG test clock. Writing 1 starts the detection of the RNG clock, check REVCLK afterwards. Auto-cleared, always reads as 0",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Sr",
            extends: None,
            description: Some("status flag register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "drdy",
                    description: Some("New random value ready (RNGRDY)"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "revclk",
                    description: Some(
                        "RNG clock reveal. Set 4 RNG clock cycles after TST_CLK is written if the RNG clock is present",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "fault",
                    description: Some("Fault reveal. Set when a faulty bit sequence occurs. Write 1 to clear"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[],
};
