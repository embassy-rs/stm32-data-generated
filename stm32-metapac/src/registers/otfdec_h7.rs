
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[
        Block {
            name: "Otfdec",
            extends: None,
            description: Some("On-The-Fly Decryption engine (STM32H7 AXI variant)."),
            items: &[
                BlockItem {
                    name: "region",
                    description: None,
                    array: Some(Array::Regular(RegularArray { len: 4, stride: 48 })),
                    byte_offset: 0x20,
                    inner: BlockItemInner::Block(BlockItemBlock { block: "Region" }),
                },
                BlockItem {
                    name: "isr",
                    description: Some("OTFDEC interrupt status register."),
                    array: None,
                    byte_offset: 0x300,
                    inner: BlockItemInner::Register(Register {
                        access: Access::Read,
                        bit_size: 32,
                        fieldset: Some("Isr"),
                    }),
                },
                BlockItem {
                    name: "icr",
                    description: Some("OTFDEC interrupt clear register."),
                    array: None,
                    byte_offset: 0x304,
                    inner: BlockItemInner::Register(Register {
                        access: Access::Write,
                        bit_size: 32,
                        fieldset: Some("Icr"),
                    }),
                },
                BlockItem {
                    name: "ier",
                    description: Some("OTFDEC interrupt enable register."),
                    array: None,
                    byte_offset: 0x308,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("Ier"),
                    }),
                },
            ],
        },
        Block {
            name: "Region",
            extends: None,
            description: None,
            items: &[
                BlockItem {
                    name: "cfgr",
                    description: Some("OTFDEC region x configuration register."),
                    array: None,
                    byte_offset: 0x0,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: Some("RegionCfgr"),
                    }),
                },
                BlockItem {
                    name: "startaddr",
                    description: Some("OTFDEC region x start address register."),
                    array: None,
                    byte_offset: 0x4,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: None,
                    }),
                },
                BlockItem {
                    name: "endaddr",
                    description: Some("OTFDEC region x end address register."),
                    array: None,
                    byte_offset: 0x8,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: None,
                    }),
                },
                BlockItem {
                    name: "noncer",
                    description: Some(
                        "OTFDEC region x nonce registers (NONCER0 = nonce bits 31:0, NONCER1 = bits 63:32).",
                    ),
                    array: Some(Array::Regular(RegularArray { len: 2, stride: 4 })),
                    byte_offset: 0xc,
                    inner: BlockItemInner::Register(Register {
                        access: Access::ReadWrite,
                        bit_size: 32,
                        fieldset: None,
                    }),
                },
                BlockItem {
                    name: "keyr",
                    description: Some(
                        "OTFDEC region x key registers (KEYR0 = key bits 31:0 ... KEYR3 = bits 127:96). Write-only, reads return zero.",
                    ),
                    array: Some(Array::Regular(RegularArray { len: 4, stride: 4 })),
                    byte_offset: 0x14,
                    inner: BlockItemInner::Register(Register {
                        access: Access::Write,
                        bit_size: 32,
                        fieldset: None,
                    }),
                },
            ],
        },
    ],
    fieldsets: &[
        FieldSet {
            name: "Icr",
            extends: None,
            description: Some("OTFDEC interrupt clear register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "seif",
                    description: Some(
                        "Security error interrupt flag clear This bit is written by application, and always read as 0.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "xoneif",
                    description: Some(
                        "Execute-only execute-never error interrupt flag clear This bit is written by application, and always read as 0.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "keif",
                    description: Some(
                        "Key error interrupt flag clear This bit is written by application, and always read as 0. Note: Clearing KEIF does not solve the source of the problem (bad key registers). To be able to access again any encrypted region, OTFDEC key registers must be properly initialized again.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Ier",
            extends: None,
            description: Some("OTFDEC interrupt enable register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "seie",
                    description: Some(
                        "Security error interrupt enable This bit is read and written by application. It controls the OTFDEC interrupt generation when SEIF flag status is set.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "xoneie",
                    description: Some(
                        "Execute-only execute-never error interrupt enable This bit is read and written by application. It controls the OTFDEC interrupt generation when XONEIF flag status is set.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "keie",
                    description: Some(
                        "Key error interrupt enable This bit is read and written by application. It controls the OTFDEC interrupt generation when KEIF flag status is set.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Isr",
            extends: None,
            description: Some("OTFDEC interrupt status register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "seif",
                    description: Some(
                        "Security error interrupt flag status. Set by hardware when at least one security error has been detected (illegal access to keys, illegal write on locked configuration). Cleared by writing 1 to the corresponding bit in OTFDEC_ICR.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "xoneif",
                    description: Some(
                        "Execute-only execute-never error interrupt flag status. Set by hardware when a read access and not an instruction fetch is detected on any encrypted region with MODE = 00 or 11, or when an instruction fetch is detected on any encrypted region with MODE = 01. Cleared by writing 1 to the corresponding bit in OTFDEC_ICR.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "keif",
                    description: Some(
                        "Key error interrupt flag status. Set by hardware when a read access occurs on any encrypted region following the reset of the key registers by an abort event (tamper detection, unauthorized debugger connection, untrusted boot, RDP level regression). After KEIF is set any subsequent read to any enabled encrypted region returns a zeroed value, until OTFDEC keys are initialized again. Cleared by writing 1 to the corresponding bit in OTFDEC_ICR.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "RegionCfgr",
            extends: None,
            description: Some("OTFDEC region x configuration register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "reg_en",
                    description: Some(
                        "region on-the-fly decryption enable Note: Garbage is decrypted if region context (version, key, nonce) is not valid when this bit is set.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "configlock",
                    description: Some(
                        "region config lock Note: This bit is set once. If this bit is set, it can only be reset to 0 if OTFDEC is reset. Setting this bit forces KEYLOCK bit to 1.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "keylock",
                    description: Some(
                        "region key lock Note: This bit is set once: if this bit is set, it can only be reset to 0 if the OTFDEC is reset.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "mode",
                    description: Some(
                        "operating mode. Selects the OTFDEC operating mode for this region. When MODE != 11, the standard AES encryption mode is activated. When either of the MODE bits are changed, the region key and associated CRC are zeroed.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Mode"),
                },
                Field {
                    name: "keycrc",
                    description: Some(
                        "region key 8-bit CRC When KEYLOCK = 0, KEYCRC bitfield is automatically computed by hardware while loading the key of this region in this exact sequence: KEYR0 then KEYR1 then KEYR2 then finally KEYR3 (all written once). A new computation starts as soon as a new valid sequence is initiated, and KEYCRC is read as zero until a valid sequence is completed. When KEYLOCK = 1, KEYCRC remains unchanged until the next reset. CRC computation is an 8-bit checksum using the standard CRC-8-CCITT algorithm X8 + X2 + X + 1 (according the convention). This field is read only. Note: CRC information is updated only after the last bit of the key has been written.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 8,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "reg_version",
                    description: Some(
                        "region firmware version This 16-bit bitfield must be correctly initialized before the region corresponding REG_EN bit is set in OTFDEC_RxCFGR.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 16,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[Enum {
        name: "Mode",
        description: None,
        bit_size: 2,
        variants: &[
            EnumVariant {
                name: "DataOnly",
                description: Some("Only data accesses are decrypted."),
                value: 1,
            },
            EnumVariant {
                name: "Enhanced",
                description: Some(
                    "Only instruction accesses are decrypted, and enhanced encryption mode is activated.",
                ),
                value: 3,
            },
            EnumVariant {
                name: "InstructionOnly",
                description: Some("Only instruction accesses are decrypted."),
                value: 0,
            },
            EnumVariant {
                name: "Standard",
                description: Some("All read accesses are decrypted (instruction or data)."),
                value: 2,
            },
        ],
    }],
};
