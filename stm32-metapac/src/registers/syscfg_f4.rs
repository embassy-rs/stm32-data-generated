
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
            BlockItem {
                name: "cfgr2",
                description: Some("configuration register 2 (only on STM32F410/F412/F413/F423)"),
                array: None,
                byte_offset: 0x1c,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cfgr2"),
                }),
            },
            BlockItem {
                name: "cmpcr",
                description: Some("Compensation cell control register"),
                array: None,
                byte_offset: 0x20,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cmpcr"),
                }),
            },
            BlockItem {
                name: "cfgr",
                description: Some("configuration register (only on STM32F410/F412/F413/F423/F446)"),
                array: None,
                byte_offset: 0x2c,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cfgr"),
                }),
            },
            BlockItem {
                name: "mchdlycr",
                description: Some("DFSDM multi-channel delay control register (only on STM32F413/F423)"),
                array: None,
                byte_offset: 0x30,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Mchdlycr"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Cfgr",
            extends: None,
            description: Some("configuration register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "fmpi2c1_scl",
                    description: Some(
                        "Forces FM+ drive capability on the FMPI2C1_SCL pin selected through the GPIO port mode and alternate function registers.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "fmpi2c1_sda",
                    description: Some(
                        "Forces FM+ drive capability on the FMPI2C1_SDA pin selected through the GPIO port mode and alternate function registers.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Cfgr2",
            extends: None,
            description: Some("configuration register 2"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "cll",
                    description: Some(
                        "Core lockup lock. Enables and locks the Cortex-M LOCKUP (HardFault) output connection to the TIM1/8 Break input.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pvdl",
                    description: Some(
                        "PVD lock. Enables and locks the PVD connection to the TIM1/8 Break input, and write-protects the PVDE and PVDS bits of PWR_CR.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Cmpcr",
            extends: None,
            description: Some("Compensation cell control register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "cmp_pd",
                    description: Some("Compensation cell power-down"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ready",
                    description: Some("Compensation cell ready flag"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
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
            name: "Mchdlycr",
            extends: None,
            description: Some("DFSDM multi-channel delay control register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "bscksel",
                    description: Some(
                        "Bitstream clock source selection. 0: stopped, 1: DFSDM2 selected as bitstream clock source.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "mchdlyen1",
                    description: Some("MCHDLY clock enable for DFSDM1."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm1_d0sel",
                    description: Some(
                        "Source selection for DatIn0 of DFSDM1. 0: DFSDM1_DATIN0 pin, 1: same data as DatIn1.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm1_d2sel",
                    description: Some(
                        "Source selection for DatIn2 of DFSDM1. 0: DFSDM1_DATIN2 pin, 1: same data as DatIn3.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm1_ck02sel",
                    description: Some(
                        "Distribution of the DFSDM1 bitstream clock gated by TIM4 OC2. 0: Ckin0, 1: Ckin2.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm1_ck13sel",
                    description: Some(
                        "Distribution of the DFSDM1 bitstream clock gated by TIM4 OC1. 0: Ckin1, 1: Ckin3.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm1_cfg",
                    description: Some("Ckin source selection for DFSDM1. 0: DFSDM1_CKINy pins, 1: outputs of DM[2:1]."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 6 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm1_ckosel",
                    description: Some(
                        "Source selection for DFSDM1_CKOUT. 0: CkOut generated by DFSDM1, 1: output of M27.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 7 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "mchdlyen2",
                    description: Some("MCHDLY clock enable for DFSDM2."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm2_d0sel",
                    description: Some(
                        "Source selection for DatIn0 of DFSDM2. 0: DFSDM2_DATIN0 pin, 1: same data as DatIn1.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm2_d2sel",
                    description: Some(
                        "Source selection for DatIn2 of DFSDM2. 0: DFSDM2_DATIN2 pin, 1: same data as DatIn3.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 10 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm2_d4sel",
                    description: Some(
                        "Source selection for DatIn4 of DFSDM2. 0: DFSDM2_DATIN4 pin, 1: same data as DatIn5.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 11 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm2_d6sel",
                    description: Some(
                        "Source selection for DatIn6 of DFSDM2. 0: DFSDM2_DATIN6 pin, 1: same data as DatIn7.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 12 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm2_ck04sel",
                    description: Some(
                        "Distribution of the DFSDM2 bitstream clock gated by TIM3 OC4. 0: Ckin0, 1: Ckin4.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 13 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm2_ck15sel",
                    description: Some(
                        "Distribution of the DFSDM2 bitstream clock gated by TIM3 OC3. 0: Ckin1, 1: Ckin5.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 14 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm2_ck26sel",
                    description: Some(
                        "Distribution of the DFSDM2 bitstream clock gated by TIM3 OC2. 0: Ckin2, 1: Ckin6.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 15 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm2_ck37sel",
                    description: Some(
                        "Distribution of the DFSDM2 bitstream clock gated by TIM3 OC1. 0: Ckin3, 1: Ckin7.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm2_cfg",
                    description: Some("Ckin source selection for DFSDM2. 0: DFSDM2_CKINy pins, 1: outputs of DM[6:3]."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 17 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "dfsdm2_ckosel",
                    description: Some(
                        "Source selection for DFSDM2_CKOUT. 0: CkOut generated by DFSDM2, 1: output of M27.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 18 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Memrmp",
            extends: None,
            description: Some("memory remap register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "mem_mode",
                    description: Some("Memory mapping selection. Bit 2 only on STM32F42x/F43x/F446/F469/F479."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 3,
                    array: None,
                    enumm: Some("MemMode"),
                },
                Field {
                    name: "fb_mode",
                    description: Some("Flash bank mode selection"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "swp_fmc",
                    description: Some("FMC memory mapping swap"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 10 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("SwpFmc"),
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
                    name: "adc1dc2",
                    description: Some("ADC1 DC2 mode. Refer to AN4073 on how to use this bit."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "adc2dc2",
                    description: Some("ADC2 DC2 mode. Refer to AN4073 on how to use this bit."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 17 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "adc3dc2",
                    description: Some("ADC3 DC2 mode. Refer to AN4073 on how to use this bit."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 18 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "mii_rmii_sel",
                    description: Some("Ethernet PHY interface selection"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 23 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[
        Enum {
            name: "MemMode",
            description: None,
            bit_size: 3,
            variants: &[
                EnumVariant {
                    name: "FmcSdram",
                    description: Some("FMC/SDRAM Bank 1 mapped at 0x0000_0000"),
                    value: 4,
                },
                EnumVariant {
                    name: "Fsmc",
                    description: Some("FSMC/FMC Bank1 (NOR/PSRAM 1 and 2) mapped at 0x0000_0000"),
                    value: 2,
                },
                EnumVariant {
                    name: "MainFlash",
                    description: Some("Main Flash memory mapped at 0x0000_0000"),
                    value: 0,
                },
                EnumVariant {
                    name: "Sram",
                    description: Some("Embedded SRAM (SRAM1) mapped at 0x0000_0000"),
                    value: 3,
                },
                EnumVariant {
                    name: "SystemFlash",
                    description: Some("System Flash memory mapped at 0x0000_0000"),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "SwpFmc",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "NoSwap",
                    description: Some("No FMC memory mapping swap"),
                    value: 0,
                },
                EnumVariant {
                    name: "SdramSwap",
                    description: Some(
                        "SDRAM banks swapped with NOR/PSRAM (F7, F446, F469) or NAND bank 2/PCCARD (F42x/F43x) in the memory map",
                    ),
                    value: 1,
                },
            ],
        },
    ],
};
