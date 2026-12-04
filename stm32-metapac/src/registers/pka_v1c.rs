
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Pka",
        extends: None,
        description: Some("Public key accelerator."),
        items: &[
            BlockItem {
                name: "cr",
                description: Some("PKA control register."),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cr"),
                }),
            },
            BlockItem {
                name: "sr",
                description: Some("PKA status register."),
                array: None,
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Sr"),
                }),
            },
            BlockItem {
                name: "clrfr",
                description: Some("PKA clear flag register."),
                array: None,
                byte_offset: 0x8,
                inner: BlockItemInner::Register(Register {
                    access: Access::Write,
                    bit_size: 32,
                    fieldset: Some("Clrfr"),
                }),
            },
            BlockItem {
                name: "ram",
                description: Some("PKA internal memory."),
                array: Some(Array::Regular(RegularArray { len: 894, stride: 4 })),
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
            name: "Clrfr",
            extends: None,
            description: Some("PKA clear flag register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "procendfc",
                    description: Some("Clear PKA End of Operation flag."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 17 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ramerrfc",
                    description: Some("Clear PKA RAM error flag."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 19 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "addrerrfc",
                    description: Some("Clear address error flag."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 20 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Cr",
            extends: None,
            description: Some("PKA control register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "en",
                    description: Some("PKA enable. When EN=0 PKA RAM can still be accessed by the application."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "start",
                    description: Some(
                        "Start the operation Writing 1 to this bit starts the operation which is selected by MODE[5:0], using the operands and data already written to the PKA RAM. This bit is always read as 0. START is ignored if PKA is busy.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "mode",
                    description: Some(
                        "PKA operation code. If PKA is started with a wrong opcode, it is busy for a couple of cycles, then aborts the operation.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 6,
                    array: None,
                    enumm: Some("Mode"),
                },
                Field {
                    name: "procendie",
                    description: Some("End of operation interrupt enable."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 17 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ramerrie",
                    description: Some("RAM error interrupt enable."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 19 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "addrerrie",
                    description: Some("Address error interrupt enable."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 20 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Sr",
            extends: None,
            description: Some("PKA status register."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "busy",
                    description: Some(
                        "PKA operation is in progress This bit is set to 1 whenever START bit in the PKA_CR is set. It is automatically cleared when the computation is complete, meaning that PKA RAM can be safely accessed and a new operation can be started. If PKA is started with a wrong opcode, it is busy for a couple of cycles, then it aborts automatically the operation and go back to ready (BUSY bit is set to 0).",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "procendf",
                    description: Some("PKA End of Operation flag."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 17 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ramerrf",
                    description: Some("PKA RAM error flag This bit is cleared using RAMERRFC bit in PKA_CLRFR."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 19 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "addrerrf",
                    description: Some("Address error flag This bit is cleared using ADDRERRFC bit in PKA_CLRFR."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 20 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[Enum {
        name: "Mode",
        description: None,
        bit_size: 6,
        variants: &[
            EnumVariant {
                name: "ArithmeticAdd",
                description: Some("Arithmetic addition."),
                value: 9,
            },
            EnumVariant {
                name: "ArithmeticMul",
                description: Some("Arithmetic multiplication."),
                value: 11,
            },
            EnumVariant {
                name: "ArithmeticSub",
                description: Some("Arithmetic subtraction."),
                value: 10,
            },
            EnumVariant {
                name: "Comparison",
                description: Some("Arithmetic comparison."),
                value: 12,
            },
            EnumVariant {
                name: "EccMul",
                description: Some("Montgomery parameter computation then ECC scalar multiplication."),
                value: 32,
            },
            EnumVariant {
                name: "EccMulFast",
                description: Some("ECC scalar multiplication only (Montgomery parameter must be loaded first)."),
                value: 34,
            },
            EnumVariant {
                name: "EcdsaSign",
                description: Some("ECDSA sign."),
                value: 36,
            },
            EnumVariant {
                name: "EcdsaVerification",
                description: Some("ECDSA verification."),
                value: 38,
            },
            EnumVariant {
                name: "ModularAdd",
                description: Some("Modular addition."),
                value: 14,
            },
            EnumVariant {
                name: "ModularExpFast",
                description: Some("Modular exponentiation only (Montgomery parameter must be loaded first)."),
                value: 2,
            },
            EnumVariant {
                name: "ModularInv",
                description: Some("Modular inversion."),
                value: 8,
            },
            EnumVariant {
                name: "ModularRed",
                description: Some("Modular reduction."),
                value: 13,
            },
            EnumVariant {
                name: "ModularSub",
                description: Some("Modular subtraction."),
                value: 15,
            },
            EnumVariant {
                name: "MontgomeryMul",
                description: Some("Montgomery multiplication."),
                value: 16,
            },
            EnumVariant {
                name: "MontgomeryParam",
                description: Some("Montgomery parameter computation only."),
                value: 1,
            },
            EnumVariant {
                name: "MontgomeryParamModularExp",
                description: Some("Montgomery parameter computation then modular exponentiation."),
                value: 0,
            },
            EnumVariant {
                name: "PointCheck",
                description: Some("Point on elliptic curve Fp check."),
                value: 40,
            },
            EnumVariant {
                name: "RsaCrtExp",
                description: Some("RSA CRT exponentiation."),
                value: 7,
            },
        ],
    }],
};
