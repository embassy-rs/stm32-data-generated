
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Lpgpio",
        extends: None,
        description: Some("Low-power general-purpose I/Os"),
        items: &[
            BlockItem {
                name: "moder",
                description: Some("LPGPIO port mode register"),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Moder"),
                }),
            },
            BlockItem {
                name: "idr",
                description: Some("LPGPIO port input data register"),
                array: None,
                byte_offset: 0x10,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Idr"),
                }),
            },
            BlockItem {
                name: "odr",
                description: Some("LPGPIO port output data register"),
                array: None,
                byte_offset: 0x14,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Odr"),
                }),
            },
            BlockItem {
                name: "bsrr",
                description: Some("LPGPIO port bit set/reset register"),
                array: None,
                byte_offset: 0x18,
                inner: BlockItemInner::Register(Register {
                    access: Access::Write,
                    bit_size: 32,
                    fieldset: Some("Bsrr"),
                }),
            },
            BlockItem {
                name: "brr",
                description: Some("LPGPIO port bit reset register"),
                array: None,
                byte_offset: 0x28,
                inner: BlockItemInner::Register(Register {
                    access: Access::Write,
                    bit_size: 32,
                    fieldset: Some("Brr"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Brr",
            extends: None,
            description: Some("LPGPIO port bit reset register"),
            bit_size: 32,
            fields: &[Field {
                name: "br",
                description: Some("Reset I/O pin y (resets ODy)"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Bsrr",
            extends: None,
            description: Some("LPGPIO port bit set/reset register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "bs",
                    description: Some("Set I/O pin y (sets ODy)"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "br",
                    description: Some("Reset I/O pin y (resets ODy)"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Idr",
            extends: None,
            description: Some("LPGPIO port input data register"),
            bit_size: 32,
            fields: &[Field {
                name: "id",
                description: Some("Input data I/O pin y"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Moder",
            extends: None,
            description: Some("LPGPIO port mode register"),
            bit_size: 32,
            fields: &[Field {
                name: "mode",
                description: Some("Configuration I/O pin y"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                enumm: Some("Mode"),
            }],
        },
        FieldSet {
            name: "Odr",
            extends: None,
            description: Some("LPGPIO port output data register"),
            bit_size: 32,
            fields: &[Field {
                name: "od",
                description: Some("Output data I/O pin y"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                enumm: None,
            }],
        },
    ],
    enums: &[Enum {
        name: "Mode",
        description: None,
        bit_size: 1,
        variants: &[
            EnumVariant {
                name: "Input",
                description: Some("Input mode"),
                value: 0,
            },
            EnumVariant {
                name: "Output",
                description: Some("Output mode"),
                value: 1,
            },
        ],
    }],
};
