
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Pka",
        extends: None,
        description: Some("Public key accelerator (ECC scalar multiplication)."),
        items: &[
            BlockItem {
                name: "csr",
                description: Some("PKA command and status register."),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Csr"),
                }),
            },
            BlockItem {
                name: "isr",
                description: Some("PKA interrupt status register."),
                array: None,
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Isr"),
                }),
            },
            BlockItem {
                name: "ien",
                description: Some("PKA interrupt enable register."),
                array: None,
                byte_offset: 0x8,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Ien"),
                }),
            },
            BlockItem {
                name: "ram",
                description: Some("PKA internal memory."),
                array: Some(Array::Regular(RegularArray { len: 256, stride: 4 })),
                byte_offset: 0x400,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: None,
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Csr",
            extends: None,
            description: Some("PKA command and status register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "go",
                    description: Some(
                        "PKA start processing command. Writing 1 starts the engine. This bit must be written back to zero before the end of the calculation.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ready",
                    description: Some(
                        "PKA readiness status. 0 - the PKA is still computing, 1 - the PKA is ready to start a new calculation.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sft_rst",
                    description: Some(
                        "PKA software reset. Writing 1 resets the PKA block, writing 0 releases the reset. The PKA RAM content is not changed.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 7 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Ien",
            extends: None,
            description: Some("PKA interrupt enable register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "ready_en",
                    description: Some("READY interrupt enable."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ramerr_en",
                    description: Some("RAM access error interrupt enable."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "adderr_en",
                    description: Some("AHB address error interrupt enable."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Isr",
            extends: None,
            description: Some(
                "PKA interrupt status register. To clear a pending interrupt, write 1 then 0 to the corresponding bit.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "proc_end",
                    description: Some("PKA process ending interrupt. Set when PKA_CSR.READY rises."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ram_err",
                    description: Some(
                        "RAM read/write access error interrupt (PKA RAM accessed while the PKA was computing).",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "add_err",
                    description: Some("AHB address error interrupt (PKA RAM accessed in an unmapped address range)."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[],
};
