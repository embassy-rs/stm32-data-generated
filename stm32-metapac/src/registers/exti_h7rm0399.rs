
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[
        Block {
            name: "Cpu",
            extends: None,
            description: Some("CPU-specific EXTI registers"),
            items: &[
                BlockItem {
                    name: "imr",
                    description: Some("CPU x interrupt mask register"),
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 16 })),
                    byte_offset: 0x0,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("Lines"),
                    }),
                },
                BlockItem {
                    name: "emr",
                    description: Some("CPU x event mask register"),
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 16 })),
                    byte_offset: 0x4,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("Lines"),
                    }),
                },
                BlockItem {
                    name: "pr",
                    description: Some("CPU x pending register"),
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 16 })),
                    byte_offset: 0x8,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("Lines"),
                    }),
                },
            ],
        },
        Block {
            name: "Exti",
            extends: None,
            description: Some("External interrupt/event controller"),
            items: &[
                BlockItem {
                    name: "rtsr",
                    description: Some("Rising trigger selection register"),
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
                    description: Some("Falling trigger selection register"),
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
                    description: Some("Software interrupt event register"),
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
                    description: Some("D3 pending mask register"),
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
                    description: Some("D3 pending clear selection register low, lines 0-15 of the bank"),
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
                    description: Some("D3 pending clear selection register high, lines 16-31 of the bank"),
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 32 })),
                    byte_offset: 0x14,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("D3pcr"),
                    }),
                },
                BlockItem {
                    name: "cpu",
                    description: Some("CPU-specific registers"),
                    array: Some(Array::Regular(RegularArray { len: 2, stride: 64 })),
                    byte_offset: 0x80,
                    inner: BlockItemInner::Block(BlockItemBlock { block: "Cpu" }),
                },
            ],
        },
    ],
    fieldsets: &[
        FieldSet {
            name: "D3pcr",
            extends: None,
            description: Some("D3 pending clear selection register, 2 bits per line"),
            bit_size: 32,
            fields: &[Field {
                name: "pcs",
                description: Some(
                    "D3 pending request clear input signal selection. 0: DMA ch6 event, 1: DMA ch7 event, 2: LPTIM4 out, 3: LPTIM5 out.",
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
