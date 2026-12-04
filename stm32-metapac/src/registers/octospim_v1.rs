
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Octospim",
        extends: None,
        description: Some("OctoSPI I/O manager."),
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
                name: "pcr",
                description: Some("Port n configuration register (PCR[0] is Port 1, PCR[1] is Port 2)."),
                array: Some(Array::Regular(RegularArray { len: 2, stride: 4 })),
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Pcr"),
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
                    name: "muxen",
                    description: Some(
                        "Multiplexed mode enable. This bit enables the multiplexing of the two OCTOSPIs over the same bus. Time-multiplexed mode is not supported on STM32L4R/L4S.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "req2ack_time",
                    description: Some(
                        "REQ to ACK time. In multiplexed mode (MUXEN = 1), this field defines the time between two transactions. The value is the number of OCTOSPI clock cycles - 1.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Pcr",
            extends: None,
            description: Some("Port n configuration register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "clken",
                    description: Some("CLK/NCLK enable for Port n"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "clksrc",
                    description: Some(
                        "CLK/NCLK source for Port n. 0: OCTOSPI1_CLK/NCLK (multiplexed CLK/NCLK in multiplexed mode), 1: OCTOSPI2_CLK/NCLK.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dqsen",
                    description: Some("DQS enable for Port n"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dqssrc",
                    description: Some(
                        "DQS source for Port n. 0: OCTOSPI1_DQS (multiplexed DQS in multiplexed mode), 1: OCTOSPI2_DQS.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ncsen",
                    description: Some("NCS enable for Port n"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ncssrc",
                    description: Some("NCS source for Port n. 0: OCTOSPI1_NCS, 1: OCTOSPI2_NCS."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "iolen",
                    description: Some("IO[3:0] enable for Port n"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "iolsrc",
                    description: Some("IO[3:0] source for Port n"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 17 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Iosrc"),
                },
                Field {
                    name: "iohen",
                    description: Some("IO[7:4] enable for Port n"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 24 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "iohsrc",
                    description: Some("IO[7:4] source for Port n"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 25 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Iosrc"),
                },
            ],
        },
    ],
    enums: &[Enum {
        name: "Iosrc",
        description: Some("IO source for a 4-bit IO group of Port n"),
        bit_size: 2,
        variants: &[
            EnumVariant {
                name: "Octospi1IoHigh",
                description: Some("OCTOSPI1_IO[7:4] (multiplexed IO[7:4] in multiplexed mode)"),
                value: 1,
            },
            EnumVariant {
                name: "Octospi1IoLow",
                description: Some("OCTOSPI1_IO[3:0] (multiplexed IO[3:0] in multiplexed mode)"),
                value: 0,
            },
            EnumVariant {
                name: "Octospi2IoHigh",
                description: Some("OCTOSPI2_IO[7:4] (unused in multiplexed mode)"),
                value: 3,
            },
            EnumVariant {
                name: "Octospi2IoLow",
                description: Some("OCTOSPI2_IO[3:0] (unused in multiplexed mode)"),
                value: 2,
            },
        ],
    }],
};
