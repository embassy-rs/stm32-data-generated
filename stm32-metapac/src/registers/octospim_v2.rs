
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Octospim",
        extends: None,
        description: Some("OCTOSPI I/O manager."),
        items: &[BlockItem {
            name: "cr",
            description: Some("control register"),
            array: None,
            byte_offset: 0x0,
            inner: BlockItemInner::Register(Register {
                access: Access::ReadWrite,
                bit_size: 32,
                fieldset: Some("Cr"),
            }),
        }],
    }],
    fieldsets: &[FieldSet {
        name: "Cr",
        extends: None,
        description: Some("control register"),
        bit_size: 32,
        fields: &[
            Field {
                name: "muxen",
                description: Some(
                    "Multiplexed mode enable. This bit enables the multiplexing of the two OCTOSPIs over the same bus.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "mode",
                description: Some(
                    "Multiplexing mode. 0: if MUXEN = 0 direct mode, if MUXEN = 1 arbitration mode to output Port 1. 1: if MUXEN = 0 swapped mode, if MUXEN = 1 arbitration mode to output Port 2.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "cssel_ovr_en",
                description: Some(
                    "Chip select selector override enable. When set, CSSEL_OVR_O overwrites the CSSEL signal values coming from OCTOSPI1 and OCTOSPI2.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                bit_size: 1,
                array: None,
                enumm: None,
            },
            Field {
                name: "cssel_ovr_o",
                description: Some(
                    "Chip select selector override setting for OCTOSPIn (CSSEL_OVR_O[0] is OCTOSPI1, CSSEL_OVR_O[1] is OCTOSPI2).",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 2, stride: 1 })),
                enumm: Some("Cssel"),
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
    }],
    enums: &[Enum {
        name: "Cssel",
        description: Some("Chip select selector"),
        bit_size: 1,
        variants: &[
            EnumVariant {
                name: "Ncs1",
                description: Some("Chip select is sent to NCS1"),
                value: 0,
            },
            EnumVariant {
                name: "Ncs2",
                description: Some("Chip select is sent to NCS2"),
                value: 1,
            },
        ],
    }],
};
