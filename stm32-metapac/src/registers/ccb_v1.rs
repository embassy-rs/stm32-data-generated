
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Ccb",
        extends: None,
        description: Some("Coupling and chaining bridge"),
        items: &[
            BlockItem {
                name: "cr",
                description: Some("CCB control register"),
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
                description: Some("CCB status register"),
                array: None,
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Sr"),
                }),
            },
            BlockItem {
                name: "reftagr",
                description: Some("CCB reference tag register"),
                array: Some(Array::Regular(RegularArray { len: 4, stride: 4 })),
                byte_offset: 0x10,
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
            name: "Cr",
            extends: None,
            description: Some("CCB control register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "ccop",
                    description: Some("Coupling and chaining operation"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 8,
                    array: None,
                    enumm: Some("Ccop"),
                },
                Field {
                    name: "iprst",
                    description: Some("CCB reset"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 31 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Sr",
            extends: None,
            description: Some("CCB status register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "opstep",
                    description: Some("Operation step"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 5,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "operr",
                    description: Some("Operation error"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 6,
                    array: None,
                    enumm: Some("Operr"),
                },
                Field {
                    name: "busy",
                    description: Some("CCB busy"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "tamp_evt",
                    description: Some("Tamper event flag"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 24 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 6, stride: 1 })),
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[
        Enum {
            name: "Ccop",
            description: None,
            bit_size: 8,
            variants: &[
                EnumVariant {
                    name: "EccMulBlobCreateCpu",
                    description: Some("ECC scalar multiplication blob creation with private key from the CPU."),
                    value: 128,
                },
                EnumVariant {
                    name: "EccMulBlobCreateRng",
                    description: Some("ECC scalar multiplication blob creation with private key from the RNG."),
                    value: 130,
                },
                EnumVariant {
                    name: "EccMulBlobUse",
                    description: Some(
                        "ECC scalar multiplication blob use, or ECDSA signature blob use for public key computation.",
                    ),
                    value: 129,
                },
                EnumVariant {
                    name: "EcdsaSignBlobCreateCpu",
                    description: Some("ECDSA signature blob creation with private key from the CPU."),
                    value: 192,
                },
                EnumVariant {
                    name: "EcdsaSignBlobCreateRng",
                    description: Some("ECDSA signature blob creation with private key from the RNG."),
                    value: 194,
                },
                EnumVariant {
                    name: "EcdsaSignBlobUse",
                    description: Some("ECDSA signature blob use for ECDSA signature."),
                    value: 195,
                },
                EnumVariant {
                    name: "ModExpBlobCreateCpu",
                    description: Some("Modular exponentiation blob creation with private key from the CPU."),
                    value: 68,
                },
                EnumVariant {
                    name: "ModExpBlobUse",
                    description: Some("Modular exponentiation blob use."),
                    value: 69,
                },
            ],
        },
        Enum {
            name: "Operr",
            description: None,
            bit_size: 6,
            variants: &[
                EnumVariant {
                    name: "AhbError",
                    description: Some("Unexpected AHB error when OPSTEP > 0x0."),
                    value: 22,
                },
                EnumVariant {
                    name: "CcbClockGated",
                    description: Some("RCC gated the CCB clock when OPSTEP > 0x0."),
                    value: 5,
                },
                EnumVariant {
                    name: "CcbReset",
                    description: Some("CCB RCC reset detected when OPSTEP > 0x0."),
                    value: 1,
                },
                EnumVariant {
                    name: "NoError",
                    description: Some("No error detected during protected PKA operation."),
                    value: 0,
                },
                EnumVariant {
                    name: "PkaClockGated",
                    description: Some("RCC gated the PKA clock when OPSTEP > 0x0."),
                    value: 7,
                },
                EnumVariant {
                    name: "PkaLmf",
                    description: Some("LMF = 1 in PKA_SR (only ECDSA verification available)."),
                    value: 23,
                },
                EnumVariant {
                    name: "PkaMode",
                    description: Some("MODE in PKA_CR does not match the expected value."),
                    value: 27,
                },
                EnumVariant {
                    name: "PkaNotEnabled",
                    description: Some("EN = 0 in PKA_CR when OPSTEP > 0x2 (except 0x12)."),
                    value: 20,
                },
                EnumVariant {
                    name: "PkaNotInitok",
                    description: Some("INITOK = 0 in PKA_SR when OPSTEP > 0x2 (except 0x12)."),
                    value: 21,
                },
                EnumVariant {
                    name: "PkaReset",
                    description: Some("PKA RCC reset detected when OPSTEP > 0x0."),
                    value: 3,
                },
                EnumVariant {
                    name: "ProtectionInconsistent",
                    description: Some(
                        "Security/privilege protections of SAES, PKA, RNG and CCB inconsistent or changed when OPSTEP > 0x0.",
                    ),
                    value: 26,
                },
                EnumVariant {
                    name: "ReftagZero",
                    description: Some("CCB_REFTAGRx registers are equal to 0 when OPSTEP > 0x12."),
                    value: 24,
                },
                EnumVariant {
                    name: "RngClockGated",
                    description: Some("RCC gated the RNG clock when OPSTEP > 0x0."),
                    value: 8,
                },
                EnumVariant {
                    name: "RngReset",
                    description: Some("RNG RCC reset detected when OPSTEP > 0x0."),
                    value: 4,
                },
                EnumVariant {
                    name: "SaesBusy",
                    description: Some("BUSY = 1 in SAES_SR when OPSTEP = 0x18 or 0x19."),
                    value: 19,
                },
                EnumVariant {
                    name: "SaesChmod",
                    description: Some(
                        "CHMOD is not GCM in SAES_CR, or SAES not enabled, or KEYVALID cleared when GCMPH > 0x0.",
                    ),
                    value: 14,
                },
                EnumVariant {
                    name: "SaesClockGated",
                    description: Some("RCC gated the SAES clock when OPSTEP > 0x0."),
                    value: 6,
                },
                EnumVariant {
                    name: "SaesGcmph",
                    description: Some("GCMPH not correct (not incremented) in SAES_CR."),
                    value: 17,
                },
                EnumVariant {
                    name: "SaesIv1trivial",
                    description: Some("Random in SAES_IV1 is trivial (all 0s or all 1s) when OPSTEP = 0x2."),
                    value: 9,
                },
                EnumVariant {
                    name: "SaesIv2trivial",
                    description: Some("Random in SAES_IV2 is trivial (all 0s or all 1s) when OPSTEP = 0x2."),
                    value: 10,
                },
                EnumVariant {
                    name: "SaesIv3trivial",
                    description: Some("Random in SAES_IV3 is trivial (all 0s or all 1s) when OPSTEP = 0x2."),
                    value: 11,
                },
                EnumVariant {
                    name: "SaesKeysel",
                    description: Some("KEYSEL is not 0x1 or 0x4 in SAES_CR."),
                    value: 16,
                },
                EnumVariant {
                    name: "SaesKeysize",
                    description: Some("KEYSIZE is not 256 bits in SAES_CR."),
                    value: 13,
                },
                EnumVariant {
                    name: "SaesKmod",
                    description: Some("KMOD is not wrapped key mode in SAES_CR."),
                    value: 15,
                },
                EnumVariant {
                    name: "SaesMode",
                    description: Some("MODE in SAES_CR does not match the expected value."),
                    value: 18,
                },
                EnumVariant {
                    name: "SaesReset",
                    description: Some("SAES RCC reset detected when OPSTEP > 0x0."),
                    value: 2,
                },
                EnumVariant {
                    name: "Step0timeout",
                    description: Some("OPSTEP end-step event not found at OPSTEP = 0x0."),
                    value: 28,
                },
                EnumVariant {
                    name: "Step12timeout",
                    description: Some("OPSTEP end-step event not found at OPSTEP = 0x12."),
                    value: 33,
                },
                EnumVariant {
                    name: "Step13timeout",
                    description: Some("OPSTEP end-step event not found at OPSTEP = 0x13."),
                    value: 34,
                },
                EnumVariant {
                    name: "Step17timeout",
                    description: Some("OPSTEP end-step event not found at OPSTEP = 0x17."),
                    value: 35,
                },
                EnumVariant {
                    name: "Step1timeout",
                    description: Some("OPSTEP end-step event not found at OPSTEP = 0x1."),
                    value: 29,
                },
                EnumVariant {
                    name: "Step2timeout",
                    description: Some("OPSTEP end-step event not found at OPSTEP = 0x2."),
                    value: 30,
                },
                EnumVariant {
                    name: "Step3timeout",
                    description: Some("OPSTEP end-step event not found at OPSTEP = 0x3."),
                    value: 31,
                },
                EnumVariant {
                    name: "StepATimeout",
                    description: Some("OPSTEP end-step event not found at OPSTEP = 0xA."),
                    value: 32,
                },
                EnumVariant {
                    name: "TagMismatch",
                    description: Some(
                        "SAES GCM tag comparison with CCB_REFTAG failed when OPSTEP = 0x17, or a register other than SAES_DOUT was read.",
                    ),
                    value: 12,
                },
            ],
        },
    ],
};
