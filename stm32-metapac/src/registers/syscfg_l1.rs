
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Syscfg",
        extends: None,
        description: Some("System configuration controller"),
        items: &[
            BlockItem {
                name: "memrmp",
                description: Some("memory remap register"),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Memrmp"),
                }),
            },
            BlockItem {
                name: "pmc",
                description: Some("peripheral mode configuration register"),
                array: None,
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Pmc"),
                }),
            },
            BlockItem {
                name: "exticr",
                description: Some("external interrupt configuration register"),
                array: Some(Array::Regular(RegularArray { len: 4, stride: 4 })),
                byte_offset: 0x8,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Exticr"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Exticr",
            extends: None,
            description: Some("external interrupt configuration register"),
            bit_size: 32,
            fields: &[Field {
                name: "exti",
                description: Some("EXTI x configuration"),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 4,
                array: Some(Array::Regular(RegularArray { len: 4, stride: 4 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Memrmp",
            extends: None,
            description: Some("memory remap register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "mem_mode",
                    description: Some("Memory mapping selection"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("MemMode"),
                },
                Field {
                    name: "boot_mode",
                    description: Some("Boot mode selected by the boot pins (read-only)"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("BootMode"),
                },
            ],
        },
        FieldSet {
            name: "Pmc",
            extends: None,
            description: Some("peripheral mode configuration register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "usb_pu",
                    description: Some("USB pull-up"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "lcd_capa",
                    description: Some(
                        "LCD decoupling capacitance connection. Bit 1: VLCDrail2 on PB2, bit 2: VLCDrail1 on PB12, bit 3: VLCDrail3 on PB0, bit 4: VLCDrail1 on PE11, bit 5: VLCDrail3 on PE12.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 5,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[
        Enum {
            name: "BootMode",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "MainFlash",
                    description: Some("Main Flash memory boot mode"),
                    value: 0,
                },
                EnumVariant {
                    name: "Sram",
                    description: Some("Embedded SRAM boot mode"),
                    value: 3,
                },
                EnumVariant {
                    name: "SystemFlash",
                    description: Some("System Flash memory boot mode"),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "MemMode",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Fsmc",
                    description: Some("FSMC mapped at 0x0000 0000 (only on devices with FSMC)"),
                    value: 2,
                },
                EnumVariant {
                    name: "MainFlash",
                    description: Some("Main Flash memory mapped at 0x0000 0000"),
                    value: 0,
                },
                EnumVariant {
                    name: "Sram",
                    description: Some("SRAM mapped at 0x0000 0000"),
                    value: 3,
                },
                EnumVariant {
                    name: "SystemFlash",
                    description: Some("System Flash memory mapped at 0x0000 0000"),
                    value: 1,
                },
            ],
        },
    ],
};
