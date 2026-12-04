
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
                    "Rising trigger selection register. Index 2 (lines 64-95) only on STM32H543/553 and STM32H5E/H5F.",
                ),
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
                description: Some(
                    "Falling trigger selection register. Index 2 (lines 64-95) only on STM32H543/553 and STM32H5E/H5F.",
                ),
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
                description: Some(
                    "Software interrupt event register. Index 2 (lines 64-95) only on STM32H543/553 and STM32H5E/H5F.",
                ),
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
                description: Some(
                    "Rising edge pending register. Index 2 (lines 64-95) only on STM32H543/553 and STM32H5E/H5F.",
                ),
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
                description: Some(
                    "Falling edge pending register. Index 2 (lines 64-95) only on STM32H543/553 and STM32H5E/H5F.",
                ),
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
                description: Some(
                    "Security configuration register. Index 2 (lines 64-95) only on STM32H543/553 and STM32H5E/H5F.",
                ),
                array: Some(Array::Regular(RegularArray { len: 3, stride: 32 })),
                byte_offset: 0x14,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Seccfgr"),
                }),
            },
            BlockItem {
                name: "privcfgr",
                description: Some(
                    "Privilege configuration register. Index 2 (lines 64-95) only on STM32H543/553 and STM32H5E/H5F.",
                ),
                array: Some(Array::Regular(RegularArray { len: 3, stride: 32 })),
                byte_offset: 0x18,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Privcfgr"),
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
                name: "lockr",
                description: Some("Lock register."),
                array: None,
                byte_offset: 0x70,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Lockr"),
                }),
            },
            BlockItem {
                name: "imr",
                description: Some(
                    "CPU wake-up with interrupt mask register. Index 2 (lines 64-95) only on STM32H543/553 and STM32H5E/H5F.",
                ),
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
                description: Some(
                    "CPU wake-up with event mask register. Index 2 (lines 64-95) only on STM32H543/553 and STM32H5E/H5F.",
                ),
                array: Some(Array::Regular(RegularArray { len: 3, stride: 16 })),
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
        FieldSet {
            name: "Lockr",
            extends: None,
            description: Some("Lock register."),
            bit_size: 32,
            fields: &[Field {
                name: "lock",
                description: Some(
                    "Global security and privilege configuration registers (SECCFGR and PRIVCFGR) lock. Written once after reset.",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: None,
                enumm: None,
            }],
        },
        FieldSet {
            name: "Privcfgr",
            extends: None,
            description: Some("Privilege configuration register."),
            bit_size: 32,
            fields: &[Field {
                name: "priv_",
                description: Some("Privilege enable on event input x."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 32, stride: 1 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Seccfgr",
            extends: None,
            description: Some("Security configuration register."),
            bit_size: 32,
            fields: &[Field {
                name: "sec",
                description: Some("Security enable on event input x."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 32, stride: 1 })),
                enumm: None,
            }],
        },
    ],
    enums: &[],
};
