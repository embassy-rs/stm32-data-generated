
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Syscfg",
        extends: None,
        description: Some("System controller"),
        items: &[
            BlockItem {
                name: "die_id",
                description: Some("Die ID register"),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("DieId"),
                }),
            },
            BlockItem {
                name: "jtag_id",
                description: Some("JTAG ID register"),
                array: None,
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("JtagId"),
                }),
            },
            BlockItem {
                name: "i2c_fmp_ctrl",
                description: Some("I2C Fast-mode Plus pin capability control register"),
                array: None,
                byte_offset: 0x8,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("I2cFmpCtrl"),
                }),
            },
            BlockItem {
                name: "io_dtr",
                description: Some("I/O interrupt detection type register"),
                array: None,
                byte_offset: 0xc,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("IoDtr"),
                }),
            },
            BlockItem {
                name: "io_iber",
                description: Some("I/O interrupt edge register"),
                array: None,
                byte_offset: 0x10,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("IoIber"),
                }),
            },
            BlockItem {
                name: "io_ievr",
                description: Some("I/O interrupt polarity event register"),
                array: None,
                byte_offset: 0x14,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("IoIevr"),
                }),
            },
            BlockItem {
                name: "io_ier",
                description: Some("I/O interrupt enable register"),
                array: None,
                byte_offset: 0x18,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("IoIer"),
                }),
            },
            BlockItem {
                name: "io_iscr",
                description: Some("I/O interrupt status and clear register"),
                array: None,
                byte_offset: 0x1c,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("IoIscr"),
                }),
            },
            BlockItem {
                name: "pwrc_ier",
                description: Some("Power controller interrupt enable register"),
                array: None,
                byte_offset: 0x20,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("PwrcIer"),
                }),
            },
            BlockItem {
                name: "pwrc_iscr",
                description: Some("Power controller interrupt status and clear register"),
                array: None,
                byte_offset: 0x24,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("PwrcIscr"),
                }),
            },
            BlockItem {
                name: "gpio_swa_ctrl",
                description: Some("I/O analog switch control register (only on STM32WB06/07)"),
                array: None,
                byte_offset: 0x28,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("GpioSwaCtrl"),
                }),
            },
            BlockItem {
                name: "blerxtx_dtr",
                description: Some("MR_BLE RX/TX sequence information detection type register"),
                array: None,
                byte_offset: 0x2c,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("BlerxtxDtr"),
                }),
            },
            BlockItem {
                name: "blerxtx_iber",
                description: Some("MR_BLE RX/TX sequence information detection edge register"),
                array: None,
                byte_offset: 0x30,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("BlerxtxIber"),
                }),
            },
            BlockItem {
                name: "blerxtx_ievr",
                description: Some("MR_BLE RX/TX sequence information detection event register"),
                array: None,
                byte_offset: 0x34,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("BlerxtxIevr"),
                }),
            },
            BlockItem {
                name: "blerxtx_ier",
                description: Some("MR_BLE RX/TX sequence information detection interrupt enable register"),
                array: None,
                byte_offset: 0x38,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("BlerxtxIer"),
                }),
            },
            BlockItem {
                name: "blerxtx_iscr",
                description: Some("MR_BLE RX/TX sequence information detection status and clear register"),
                array: None,
                byte_offset: 0x3c,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("BlerxtxIscr"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "BlerxtxDtr",
            extends: None,
            description: Some("MR_BLE RX/TX sequence information detection type register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tx_dt",
                    description: Some(
                        "TX_DT: detection type on TX_SEQUENCE signal: 0: detection on edge (default). 1: detection on level.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Dt"),
                },
                Field {
                    name: "rx_dt",
                    description: Some(
                        "RX_DT: detection type on RX_SEQUENCE signal: 0: detection on edge (default). 1: detection on level.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Dt"),
                },
            ],
        },
        FieldSet {
            name: "BlerxtxIber",
            extends: None,
            description: Some("MR_BLE RX/TX sequence information detection edge register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tx_ibe",
                    description: Some(
                        "TX_IBE: interrupt edge register on TX_SEQUENCE signal: 0: detection on single edge (default). 1: detection on both edges.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Ibe"),
                },
                Field {
                    name: "rx_ibe",
                    description: Some(
                        "RX_IBE: interrupt edge register on RX_SEQUENCE signal: 0: detection on single edge (default). 1: detection on both edges.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Ibe"),
                },
            ],
        },
        FieldSet {
            name: "BlerxtxIer",
            extends: None,
            description: Some("MR_BLE RX/TX sequence information detection interrupt enable register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tx_ie",
                    description: Some(
                        "TX_IE: interrupt enable on TX_SEQUENCE signal: 0: TX_SEQUENCE interrupt is disabled (default). 1: TX_SEQUENCE interrupt is enabled.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "rx_ie",
                    description: Some(
                        "RX_IE: interrupt enable on RX_SEQUENCE signal: 0: RX_SEQUENCE interrupt is disabled (default). 1: RX_SEQUENCE interrupt is enabled.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "BlerxtxIevr",
            extends: None,
            description: Some("MR_BLE RX/TX sequence information detection event register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "tx_iev",
                    description: Some(
                        "TX_IEV: interrupt polarity event on TX_SEQUENCE signal: 0: detection on falling edge / low level (default). 1: detection on rising edge / high level.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Iev"),
                },
                Field {
                    name: "rx_iev",
                    description: Some(
                        "RX_IEV: interrupt polarity event on RX_SEQUENCE signal: 0: detection on falling edge / low level (default). 1: detection on rising edge / high level.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Iev"),
                },
            ],
        },
        FieldSet {
            name: "BlerxtxIscr",
            extends: None,
            description: Some("MR_BLE RX/TX sequence information detection status and clear register"),
            bit_size: 8,
            fields: &[
                Field {
                    name: "tx_isc",
                    description: Some(
                        "TX_ISC:interrupt status on TX_SEQUENCE signal (can be a rising or a falling edge depending on BLERXTX_IEVR and BLERXTX_IBER): 0: no activity on TX_SEQUENCE detected. 1: activity on TX_SEQUENCE occurred.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "rx_isc",
                    description: Some(
                        "RX_ISC: interrupt status on RX_SEQUENCE signal (can be a rising or a falling edge depending on BLERXTX_IEVR and BLERXTX_IBER): 0: no activity on RX_SEQUENCE detected. 1: activity on RX_SEQUENCE occurred.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "tx_isedge",
                    description: Some(
                        "Interrupt edge status on RADIO_TX_SEQUENCE signal (0 = falling edge detected, 1 = rising edge detected; only on STM32WB05/09)",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "rx_isedge",
                    description: Some(
                        "Interrupt edge status on RADIO_RX_SEQUENCE signal (0 = falling edge detected, 1 = rising edge detected; only on STM32WB05/09)",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "DieId",
            extends: None,
            description: Some("Die ID register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "revision",
                    description: Some("Cut revision (metal fix)."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 4,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "version",
                    description: Some("Cut version."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 4,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "product",
                    description: Some(
                        "Product version. May be used to discriminate several version of a same digital BLE LPH device embedding different analog versions.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 4,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "GpioSwaCtrl",
            extends: None,
            description: Some("I/O analog switch control register (only on STM32WB06/07)"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "atb1_npvd",
                    description: Some("Select the analog feature on PB14 (in analog mode) between ATB1 and PVD"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Atb1Npvd"),
                },
                Field {
                    name: "pgacap_nvin0",
                    description: Some(
                        "Select the analog feature on PB2/PB3 (in analog mode) between external capacitors for PGA and VINM/P0 for ADC",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("PgacapNvin0"),
                },
            ],
        },
        FieldSet {
            name: "I2cFmpCtrl",
            extends: None,
            description: Some("I2C Fast-mode Plus pin capability control register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "pa0_fmp",
                    description: Some("Fast-mode Plus driving capability on PA0 (I2C1_SCL)"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pa1_fmp",
                    description: Some("Fast-mode Plus driving capability on PA1 (I2C1_SDA)"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pb6_fmp",
                    description: Some(
                        "Fast-mode Plus driving capability on PB6 (I2C1_SCL on STM32WB05/09, I2C2_SCL on STM32WB06/07)",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pb7_fmp",
                    description: Some(
                        "Fast-mode Plus driving capability on PB7 (I2C1_SDA on STM32WB05/09, I2C2_SDA on STM32WB06/07)",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "IoDtr",
            extends: None,
            description: Some("I/O interrupt detection type register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "pa_dt",
                    description: Some(
                        "Interrupt detection type for port A I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: Some("Dt"),
                },
                Field {
                    name: "pb_dt",
                    description: Some(
                        "Interrupt detection type for port B I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: Some("Dt"),
                },
            ],
        },
        FieldSet {
            name: "IoIber",
            extends: None,
            description: Some("I/O interrupt edge register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "pa_ibe",
                    description: Some(
                        "Interrupt edge selection for port A I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: Some("Ibe"),
                },
                Field {
                    name: "pb_ibe",
                    description: Some(
                        "Interrupt edge selection for port B I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: Some("Ibe"),
                },
            ],
        },
        FieldSet {
            name: "IoIer",
            extends: None,
            description: Some("I/O interrupt enable register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "pa_ie",
                    description: Some(
                        "Interrupt enable for port A I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "pb_ie",
                    description: Some(
                        "Interrupt enable for port B I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "IoIevr",
            extends: None,
            description: Some("I/O interrupt polarity event register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "pa_iev",
                    description: Some(
                        "Interrupt polarity event for port A I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: Some("Iev"),
                },
                Field {
                    name: "pb_iev",
                    description: Some(
                        "Interrupt polarity event for port B I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: Some("Iev"),
                },
            ],
        },
        FieldSet {
            name: "IoIscr",
            extends: None,
            description: Some("I/O interrupt status and clear register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "pa_isc",
                    description: Some(
                        "Interrupt status (before mask) for port A I/Os, cleared by writing 1. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "pb_isc",
                    description: Some(
                        "Interrupt status (before mask) for port B I/Os, cleared by writing 1. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 16, stride: 1 })),
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "JtagId",
            extends: None,
            description: Some("JTAG ID register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "manuf_id",
                    description: Some("Manufacturer ID."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 11,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "part_number",
                    description: Some("Part number."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 12 }),
                    bit_size: 16,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "version_number",
                    description: Some("Version."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 28 }),
                    bit_size: 4,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "PwrcIer",
            extends: None,
            description: Some("Power controller interrupt enable register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "pvd_ie",
                    description: Some(
                        "PVD_IE: Programmable Voltage Detector interrupt enable. 0: PVD interrupt is disabled. 1: PVD interrupt is enabled.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "wkup_ie",
                    description: Some(
                        "WKUP_IE: Power Controller Wakeup event interrupt enable. 0: Interrupt on wakeup event seen by the PWRC is disabled. 1: Interrupt on wakeup event seen by the PWRC is enabled.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "PwrcIscr",
            extends: None,
            description: Some("Power controller interrupt status and clear register"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "pvd_isc",
                    description: Some(
                        "PVD_ISC: Programmable Voltage Detector status. 0: no pending interrupt. 1: voltage went under programmed threshold / interrupt occurred (if enabled). Cleared by writing 1 in the bit.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "wkup_isc",
                    description: Some(
                        "WKUP_ISC: Indicates the Power Controller receives a Wakeup event. 0: no pending interrupt. 1: Wakeup event on PWRC occurred / interrupt occurred (if enabled). Cleared by writing 1 in the bit. This flag will be read at 1 if a wakeup event arrives so close to the low power mode entry requests that the PWRC aborts before shutting down the system.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
    ],
    enums: &[
        Enum {
            name: "Atb1Npvd",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "Atb1",
                    description: Some("ATB1 feature selected"),
                    value: 1,
                },
                EnumVariant {
                    name: "Pvd",
                    description: Some("PVD external voltage feature selected"),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Dt",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "Edge",
                    description: Some("Edge detection"),
                    value: 0,
                },
                EnumVariant {
                    name: "Level",
                    description: Some("Level detection"),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "Ibe",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "BothEdges",
                    description: Some("Both edges detection"),
                    value: 1,
                },
                EnumVariant {
                    name: "SingleEdge",
                    description: Some("Single edge detection"),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Iev",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "FallingLow",
                    description: Some("Falling edge / low level"),
                    value: 0,
                },
                EnumVariant {
                    name: "RisingHigh",
                    description: Some("Rising edge / high level"),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "PgacapNvin0",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "PgaCap",
                    description: Some("External capacitors for PGA feature selected"),
                    value: 1,
                },
                EnumVariant {
                    name: "VinmP0",
                    description: Some("VINM/P0 feature selected"),
                    value: 0,
                },
            ],
        },
    ],
};
