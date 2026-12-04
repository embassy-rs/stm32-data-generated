
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[
        Block {
            name: "Cpu",
            extends: None,
            description: Some("CPU-specific EXTI registers (index 0 = CPU1 Cortex-A7, index 1 = CPU2 Cortex-M4)"),
            items: &[
                BlockItem {
                    name: "imr",
                    description: Some("CPU x wake-up with interrupt mask register"),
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
                    description: Some(
                        "CPU x wake-up with event mask register. Only CPU2 (index 1) has it; reserved for CPU1.",
                    ),
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 16 })),
                    byte_offset: 0x4,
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
            description: Some("Extended interrupt and event controller"),
            items: &[
                BlockItem {
                    name: "rtsr",
                    description: Some("Rising trigger selection register."),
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
                    description: Some("Falling trigger selection register."),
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
                    description: Some("Software interrupt event register."),
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 32 })),
                    byte_offset: 0x8,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("Lines"),
                    }),
                },
                BlockItem {
                    name: "rpr",
                    description: Some("Rising edge pending register."),
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 32 })),
                    byte_offset: 0xc,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("Lines"),
                    }),
                },
                BlockItem {
                    name: "fpr",
                    description: Some("Falling edge pending register."),
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 32 })),
                    byte_offset: 0x10,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("Lines"),
                    }),
                },
                BlockItem {
                    name: "seccfgr",
                    description: Some("TrustZone enable register (EXTI_TZENR)."),
                    array: Some(Array::Regular(RegularArray { len: 3, stride: 32 })),
                    byte_offset: 0x14,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("Seccfgr"),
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
            name: "Exticr",
            extends: None,
            description: Some("External interrupt selection register."),
            bit_size: 32,
            fields: &[Field {
                name: "exti",
                description: Some("EXTI GPIO port selection (0x00 = PA ... 0x0A = PK, 0x0B = PZ)."),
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
        FieldSet {
            name: "Seccfgr",
            extends: None,
            description: Some("TrustZone enable register (EXTI_TZENR)."),
            bit_size: 32,
            fields: &[Field {
                name: "sec",
                description: Some("TrustZone security enable on event input x (TZENx)."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 32, stride: 1 })),
                enumm: None,
            }],
        },
    ],
    enums: &[],
};
