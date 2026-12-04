
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Usbram",
        extends: None,
        description: Some("USB packet memory (PMA), 1024 bytes, 32-bit word access only"),
        items: &[
            BlockItem {
                name: "mem",
                description: Some("USB packet memory (PMA), 1024 bytes, 32-bit word access only"),
                array: Some(Array::Regular(RegularArray { len: 256, stride: 4 })),
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: None,
                }),
            },
            BlockItem {
                name: "txrxbd",
                description: Some(
                    "Channel/endpoint transmit buffer descriptor (CHEP_TXRXBD_n). When the channel/endpoint is double-buffered in receive mode, this word holds the receive buffer descriptor instead (RXBD layout).",
                ),
                array: Some(Array::Regular(RegularArray { len: 8, stride: 8 })),
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Txbd"),
                }),
            },
            BlockItem {
                name: "rxtxbd",
                description: Some(
                    "Channel/endpoint receive buffer descriptor (CHEP_RXTXBD_n). When the channel/endpoint is double-buffered in transmit mode, this word holds the transmit buffer descriptor instead (TXBD layout).",
                ),
                array: Some(Array::Regular(RegularArray { len: 8, stride: 8 })),
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Rxbd"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Rxbd",
            extends: None,
            description: Some("Channel/endpoint receive buffer descriptor"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "addr",
                    description: Some("Reception buffer address (bits 1:0 must be 0)"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 16,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "count",
                    description: Some("Reception byte count"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 10,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "num_block",
                    description: Some("Number of memory blocks allocated to this packet buffer"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 26 }),
                    bit_size: 5,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "blsize",
                    description: Some("Block size"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Blsize"),
                },
            ],
        },
        FieldSet {
            name: "Txbd",
            extends: None,
            description: Some("Channel/endpoint transmit buffer descriptor"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "addr",
                    description: Some("Transmission buffer address (bits 1:0 must be 0)"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 16,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "count",
                    description: Some("Transmission byte count"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 10,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[Enum {
        name: "Blsize",
        description: None,
        bit_size: 1,
        variants: &[
            EnumVariant {
                name: "Bytes2",
                description: Some("2-byte memory blocks (buffer size 2 to 62 bytes)"),
                value: 0,
            },
            EnumVariant {
                name: "Bytes32",
                description: Some("32-byte memory blocks (buffer size 32 to 1024 bytes)"),
                value: 1,
            },
        ],
    }],
};
