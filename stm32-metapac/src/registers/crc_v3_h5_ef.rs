
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Crc",
        extends: None,
        description: Some("Cyclic Redundancy Check calculation unit"),
        items: &[
            BlockItem {
                name: "dr16",
                description: Some("Data register - half-word sized"),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 16,
                    fieldset: None,
                }),
            },
            BlockItem {
                name: "dr32",
                description: Some("Data register"),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: None,
                }),
            },
            BlockItem {
                name: "dr8",
                description: Some("Data register - byte sized"),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 8,
                    fieldset: None,
                }),
            },
            BlockItem {
                name: "idr",
                description: Some("Independent Data register"),
                array: None,
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: None,
                }),
            },
            BlockItem {
                name: "cr",
                description: Some("Control register"),
                array: None,
                byte_offset: 0x8,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cr"),
                }),
            },
            BlockItem {
                name: "init",
                description: Some("Initial CRC value"),
                array: None,
                byte_offset: 0x10,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: None,
                }),
            },
            BlockItem {
                name: "pol",
                description: Some("CRC polynomial"),
                array: None,
                byte_offset: 0x14,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: None,
                }),
            },
        ],
    }],
    fieldsets: &[FieldSet {
        name: "Cr",
        extends: None,
        description: Some("Control register"),
        bit_size: 32,
        fields: &[
            Field {
                name: "reset",
                description: Some("RESET bit"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "polysize",
                description: Some("Polynomial size"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                bit_size: 2,
                array: None,
                enumm: Some("Polysize"),
            },
            Field {
                name: "rev_in",
                description: Some("Reverse input data (meaning depends on RTYPE_IN)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                bit_size: 2,
                array: None,
                enumm: Some("RevIn"),
            },
            Field {
                name: "rev_out",
                description: Some("Reverse output data (meaning depends on RTYPE_OUT)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 7 }),
                bit_size: 2,
                array: None,
                enumm: Some("RevOut"),
            },
            Field {
                name: "rtype_in",
                description: Some(
                    "Reverse type input: 0 = bit level, 1 = byte or half-word level (non-word CRC_DR writes are ignored)",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "rtype_out",
                description: Some("Reverse type output: 0 = bit level, 1 = byte or half-word level"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 10 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
        ],
    }],
    enums: &[
        Enum {
            name: "Polysize",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Polysize16",
                    description: Some("16-bit polynomial"),
                    value: 1,
                },
                EnumVariant {
                    name: "Polysize32",
                    description: Some("32-bit polynomial"),
                    value: 0,
                },
                EnumVariant {
                    name: "Polysize7",
                    description: Some("7-bit polynomial"),
                    value: 3,
                },
                EnumVariant {
                    name: "Polysize8",
                    description: Some("8-bit polynomial"),
                    value: 2,
                },
            ],
        },
        Enum {
            name: "RevIn",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Byte",
                    description: Some(
                        "Bit reversal done by byte (RTYPE_IN=0) or half-word reversal done by word (RTYPE_IN=1)",
                    ),
                    value: 1,
                },
                EnumVariant {
                    name: "HalfWord",
                    description: Some(
                        "Bit reversal done by half-word (RTYPE_IN=0) or byte reversal done by word (RTYPE_IN=1)",
                    ),
                    value: 2,
                },
                EnumVariant {
                    name: "Normal",
                    description: Some("Bit order not affected"),
                    value: 0,
                },
                EnumVariant {
                    name: "Word",
                    description: Some("Bit reversal done by word (RTYPE_IN=0) or bit order not affected (RTYPE_IN=1)"),
                    value: 3,
                },
            ],
        },
        Enum {
            name: "RevOut",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "ByteSwap",
                    description: Some(
                        "Bit order not affected (RTYPE_OUT=0) or byte reversal done by word (RTYPE_OUT=1)",
                    ),
                    value: 2,
                },
                EnumVariant {
                    name: "Normal",
                    description: Some("Bit order not affected"),
                    value: 0,
                },
                EnumVariant {
                    name: "Reversed",
                    description: Some(
                        "Bit-reversed output (RTYPE_OUT=0) or half-word reversal done by word (RTYPE_OUT=1)",
                    ),
                    value: 1,
                },
            ],
        },
    ],
};
