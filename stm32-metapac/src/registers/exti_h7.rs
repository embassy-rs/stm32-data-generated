
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Exti",
        extends: None,
        description: Some("External interrupt/event controller"),
        items: &[
            BlockItem {
                name: "rtsr",
                description: Some("Rising Trigger selection register. Index 2 (lines 64-95) not on STM32H7R/S."),
                array: Some(Array::Regular(RegularArray { len: 3, stride: 32 })),
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lines"),
                }),
            },
            BlockItem {
                name: "ftsr",
                description: Some("Falling Trigger selection register. Index 2 (lines 64-95) not on STM32H7R/S."),
                array: Some(Array::Regular(RegularArray { len: 3, stride: 32 })),
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lines"),
                }),
            },
            BlockItem {
                name: "swier",
                description: Some("Software interrupt event register. Index 2 (lines 64-95) not on STM32H7R/S."),
                array: Some(Array::Regular(RegularArray { len: 3, stride: 32 })),
                byte_offset: 0x8,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lines"),
                }),
            },
            BlockItem {
                name: "d3pmr",
                description: Some("D3 pending mask register (SRDPMR on STM32H7A3/7B3/7B0). Not on STM32H7R/S."),
                array: Some(Array::Regular(RegularArray { len: 3, stride: 32 })),
                byte_offset: 0xc,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lines"),
                }),
            },
            BlockItem {
                name: "d3pcrl",
                description: Some(
                    "D3 pending clear selection register low, lines 0-15 of the bank (SRDPCRxL on STM32H7A3/7B3/7B0). Not on STM32H7R/S.",
                ),
                array: Some(Array::Regular(RegularArray { len: 3, stride: 32 })),
                byte_offset: 0x10,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("D3pcr"),
                }),
            },
            BlockItem {
                name: "d3pcrh",
                description: Some(
                    "D3 pending clear selection register high, lines 16-31 of the bank (SRDPCRxH on STM32H7A3/7B3/7B0). Not on STM32H7R/S.",
                ),
                array: Some(Array::Regular(RegularArray { len: 3, stride: 32 })),
                byte_offset: 0x14,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("D3pcr"),
                }),
            },
            BlockItem {
                name: "imr",
                description: Some("Interrupt mask register"),
                array: Some(Array::Regular(RegularArray { len: 3, stride: 16 })),
                byte_offset: 0x80,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lines"),
                }),
            },
            BlockItem {
                name: "emr",
                description: Some("Event mask register"),
                array: Some(Array::Regular(RegularArray { len: 3, stride: 16 })),
                byte_offset: 0x84,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lines"),
                }),
            },
            BlockItem {
                name: "pr",
                description: Some("Pending register. Index 2 (lines 64-95) not on STM32H7R/S."),
                array: Some(Array::Regular(RegularArray { len: 3, stride: 16 })),
                byte_offset: 0x88,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lines"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "D3pcr",
            extends: None,
            description: Some("D3 pending clear selection register, 2 bits per line"),
            bit_size: 32,
            fields: &[Field {
                name: "pcs",
                description: Some(
                    "D3 pending request clear input signal selection. 0: DMA ch6 event, 1: DMA ch7 event, 2: LPTIM4 out (LPTIM2 on STM32H7A3/7B3/7B0), 3: LPTIM5 out (LPTIM3 on STM32H7A3/7B3/7B0).",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 2,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 2 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Lines",
            extends: None,
            description: Some("EXTI lines register, 1 bit per line"),
            bit_size: 32,
            fields: &[Field {
                name: "line",
                description: Some("EXTI line"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 32, stride: 1 })),
                enumm: None,
            }],
        },
    ],
    enums: &[],
};
