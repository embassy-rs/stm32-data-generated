
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Exti",
        extends: None,
        description: Some("Extended interrupts and event controller"),
        items: &[
            BlockItem {
                name: "rtsr",
                description: Some(
                    "Rising trigger selection register. Index 1 (lines 32-63) not on STM32G031/G041/G051/G061 and STM32G0x0.",
                ),
                array: Some(Array::Regular(RegularArray { len: 2, stride: 40 })),
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lines"),
                }),
            },
            BlockItem {
                name: "ftsr",
                description: Some(
                    "Falling trigger selection register. Index 1 (lines 32-63) not on STM32G031/G041/G051/G061 and STM32G0x0.",
                ),
                array: Some(Array::Regular(RegularArray { len: 2, stride: 40 })),
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lines"),
                }),
            },
            BlockItem {
                name: "swier",
                description: Some(
                    "Software interrupt event register. Index 1 (lines 32-63) not on STM32G031/G041/G051/G061 and STM32G0x0.",
                ),
                array: Some(Array::Regular(RegularArray { len: 2, stride: 40 })),
                byte_offset: 0x8,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lines"),
                }),
            },
            BlockItem {
                name: "rpr",
                description: Some(
                    "Rising edge pending register. Index 1 (lines 32-63) not on STM32G031/G041/G051/G061 and STM32G0x0.",
                ),
                array: Some(Array::Regular(RegularArray { len: 2, stride: 40 })),
                byte_offset: 0xc,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lines"),
                }),
            },
            BlockItem {
                name: "fpr",
                description: Some(
                    "Falling edge pending register. Index 1 (lines 32-63) not on STM32G031/G041/G051/G061 and STM32G0x0.",
                ),
                array: Some(Array::Regular(RegularArray { len: 2, stride: 40 })),
                byte_offset: 0x10,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lines"),
                }),
            },
            BlockItem {
                name: "exticr",
                description: Some("External interrupt selection register."),
                array: Some(Array::Regular(RegularArray { len: 4, stride: 4 })),
                byte_offset: 0x60,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Exticr"),
                }),
            },
            BlockItem {
                name: "imr",
                description: Some("CPU wake-up with interrupt mask register. Index 1 (lines 32-63) not on STM32G0x0."),
                array: Some(Array::Regular(RegularArray { len: 2, stride: 16 })),
                byte_offset: 0x80,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lines"),
                }),
            },
            BlockItem {
                name: "emr",
                description: Some("CPU wake-up with event mask register. Index 1 (lines 32-63) not on STM32G0x0."),
                array: Some(Array::Regular(RegularArray { len: 2, stride: 16 })),
                byte_offset: 0x84,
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
            name: "Exticr",
            extends: None,
            description: Some("External interrupt selection register."),
            bit_size: 32,
            fields: &[Field {
                name: "exti",
                description: Some("EXTI GPIO port selection."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 8,
                array: Some(Array::Regular(RegularArray { len: 4, stride: 8 })),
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
