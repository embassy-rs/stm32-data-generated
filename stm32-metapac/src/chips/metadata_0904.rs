
pub(crate) static PERIPHERALS: &[Peripheral] = &[
    Peripheral {
        name: "ADC1",
        address: 0x40022000,
        registers: Some(PeripheralRegisters {
            kind: "adc",
            version: "v3_n6",
            block: "ADC",
            ir: &adc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
                field: Some("ADC12SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "ADC12EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "ADC12RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "ADC12LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "INN1",
                af: None,
            },
            PeripheralPin {
                pin: "PA0",
                signal: "INP0",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PA10",
                signal: "INN10",
                af: None,
            },
            PeripheralPin {
                pin: "PA10",
                signal: "INP11",
                af: None,
            },
            PeripheralPin {
                pin: "PA11",
                signal: "INN11",
                af: None,
            },
            PeripheralPin {
                pin: "PA11",
                signal: "INP12",
                af: None,
            },
            PeripheralPin {
                pin: "PA12",
                signal: "INN12",
                af: None,
            },
            PeripheralPin {
                pin: "PA12",
                signal: "INP13",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "INP14",
                af: None,
            },
            PeripheralPin {
                pin: "PA6",
                signal: "INP3",
                af: None,
            },
            PeripheralPin {
                pin: "PA8",
                signal: "INP5",
                af: None,
            },
            PeripheralPin {
                pin: "PA9",
                signal: "INP10",
                af: None,
            },
            PeripheralPin {
                pin: "PB10",
                signal: "INN4",
                af: None,
            },
            PeripheralPin {
                pin: "PB10",
                signal: "INP8",
                af: None,
            },
            PeripheralPin {
                pin: "PB11",
                signal: "INP4",
                af: None,
            },
            PeripheralPin {
                pin: "PF11",
                signal: "INP2",
                af: None,
            },
            PeripheralPin {
                pin: "PF12",
                signal: "INN2",
                af: None,
            },
            PeripheralPin {
                pin: "PF12",
                signal: "INP6",
                af: None,
            },
            PeripheralPin {
                pin: "PF3",
                signal: "INP16",
                af: None,
            },
            PeripheralPin {
                pin: "PF4",
                signal: "INP18",
                af: None,
            },
            PeripheralPin {
                pin: "PF6",
                signal: "INP15",
                af: None,
            },
            PeripheralPin {
                pin: "PF7",
                signal: "INN5",
                af: None,
            },
            PeripheralPin {
                pin: "PF7",
                signal: "INP9",
                af: None,
            },
            PeripheralPin {
                pin: "PG15",
                signal: "INN3",
                af: None,
            },
            PeripheralPin {
                pin: "PG15",
                signal: "INP7",
                af: None,
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "ADC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(7),
            },
            PeripheralDmaChannel {
                signal: "ADC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(7),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "ADC1_2",
        }],
        afio: None,
    },
    Peripheral {
        name: "ADC12_COMMON",
        address: 0x40022300,
        registers: Some(PeripheralRegisters {
            kind: "adccommon",
            version: "v4",
            block: "ADC_COMMON",
            ir: &adccommon::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "ADC2",
        address: 0x40022100,
        registers: Some(PeripheralRegisters {
            kind: "adc",
            version: "v3_n6",
            block: "ADC",
            ir: &adc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
                field: Some("ADC12SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "ADC12EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "ADC12RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "ADC12LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "INN1",
                af: None,
            },
            PeripheralPin {
                pin: "PA0",
                signal: "INP0",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PA10",
                signal: "INN10",
                af: None,
            },
            PeripheralPin {
                pin: "PA10",
                signal: "INP11",
                af: None,
            },
            PeripheralPin {
                pin: "PA11",
                signal: "INN11",
                af: None,
            },
            PeripheralPin {
                pin: "PA11",
                signal: "INP12",
                af: None,
            },
            PeripheralPin {
                pin: "PA12",
                signal: "INN12",
                af: None,
            },
            PeripheralPin {
                pin: "PA12",
                signal: "INP13",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "INP14",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "INP18",
                af: None,
            },
            PeripheralPin {
                pin: "PA6",
                signal: "INP3",
                af: None,
            },
            PeripheralPin {
                pin: "PA8",
                signal: "INP5",
                af: None,
            },
            PeripheralPin {
                pin: "PA9",
                signal: "INP10",
                af: None,
            },
            PeripheralPin {
                pin: "PB10",
                signal: "INN4",
                af: None,
            },
            PeripheralPin {
                pin: "PB10",
                signal: "INP8",
                af: None,
            },
            PeripheralPin {
                pin: "PB11",
                signal: "INP4",
                af: None,
            },
            PeripheralPin {
                pin: "PF13",
                signal: "INP2",
                af: None,
            },
            PeripheralPin {
                pin: "PF14",
                signal: "INN2",
                af: None,
            },
            PeripheralPin {
                pin: "PF14",
                signal: "INP6",
                af: None,
            },
            PeripheralPin {
                pin: "PF6",
                signal: "INP15",
                af: None,
            },
            PeripheralPin {
                pin: "PF7",
                signal: "INN5",
                af: None,
            },
            PeripheralPin {
                pin: "PF7",
                signal: "INP9",
                af: None,
            },
            PeripheralPin {
                pin: "PG15",
                signal: "INN3",
                af: None,
            },
            PeripheralPin {
                pin: "PG15",
                signal: "INP7",
                af: None,
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "ADC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(8),
            },
            PeripheralDmaChannel {
                signal: "ADC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(8),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "ADC1_2",
        }],
        afio: None,
    },
    Peripheral {
        name: "ADF1",
        address: 0x42026000,
        registers: Some(PeripheralRegisters {
            kind: "adf",
            version: "v1",
            block: "ADF",
            ir: &adf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
                field: Some("ADF1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "ADF1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "ADF1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "ADF1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB0",
                signal: "SDI0",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "SDI0",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CCK1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "SDI0",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "SDI0",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "SDI0",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "CCK0",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "CCK1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "CCK0",
                af: Some(3),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "FLT0",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(131),
            },
            PeripheralDmaChannel {
                signal: "FLT0",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(131),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "FLT0",
            interrupt: "ADF1_FLT0",
        }],
        afio: None,
    },
    Peripheral {
        name: "BSEC",
        address: 0x46009000,
        registers: Some(PeripheralRegisters {
            kind: "bsec",
            version: "v2",
            block: "BSEC",
            ir: &bsec::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4HENR",
                field: "BSECEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4HLPENR",
                field: "BSECLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "CACHEAXI",
        address: 0x480dfc00,
        registers: Some(PeripheralRegisters {
            kind: "cacheaxi",
            version: "n6",
            block: "CACHEAXI",
            ir: &cacheaxi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Clock("HCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "CACHEAXIEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "CACHEAXIRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "CACHEAXILPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "CRC",
        address: 0x46024c00,
        registers: Some(PeripheralRegisters {
            kind: "crc",
            version: "v3_h5_ef",
            block: "CRC",
            ir: &crc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "CRCEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "CRCRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "CRCLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "CRYP",
        address: 0x44020800,
        registers: Some(PeripheralRegisters {
            kind: "cryp",
            version: "v4",
            block: "CRYP",
            ir: &cryp::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "CRYPEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB3RSTR",
                field: "CRYPRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "CRYPLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(9),
            },
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(9),
            },
            PeripheralDmaChannel {
                signal: "OUT",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(10),
            },
            PeripheralDmaChannel {
                signal: "OUT",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(10),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "CRYP",
        }],
        afio: None,
    },
    Peripheral {
        name: "CSI",
        address: 0x48006000,
        registers: Some(PeripheralRegisters {
            kind: "csi",
            version: "v1",
            block: "CSI",
            ir: &csi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK5",
            kernel_clock: Clock("PCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "APB5ENR",
                field: "CSIEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB5RSTR",
                field: "CSIRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB5LPENR",
                field: "CSILPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "CSI",
        }],
        afio: None,
    },
    Peripheral {
        name: "DBGMCU",
        address: 0x44001000,
        registers: Some(PeripheralRegisters {
            kind: "dbgmcu",
            version: "n6",
            block: "DBGMCU",
            ir: &dbgmcu::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "DCMI",
        address: 0x48028400,
        registers: Some(PeripheralRegisters {
            kind: "dcmi",
            version: "v2",
            block: "DCMI",
            ir: &dcmi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR7"),
                field: Some("PSSISEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "PSSIEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "PSSIRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "PSSILPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA1",
                signal: "D0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "D1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "D3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "D8",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "PIXCLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "D0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "D4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "D10",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "VSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "D10",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "D6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "D7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "VSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "D3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "HSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "D7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "D4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "D9",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "D13",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "D1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "D1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "D3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "HSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "D12",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "D13",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "D9",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "PIXCLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "D0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "D8",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "D3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "D5",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "D5",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "D1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "VSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "D4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "D9",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "D7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF12",
                signal: "D13",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "D10",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "HSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "HSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "D6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "PIXCLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "D12",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "D4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "D6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "HSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "D12",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "D13",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "D6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN9",
                signal: "D5",
                af: Some(10),
            },
        ],
        dma_channels: &[PeripheralDmaChannel {
            signal: "PSSI",
            channel: None,
            dmamux: None,
            remap: &[],
            dma: Some("GPDMA1"),
            request: Some(140),
        }],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "DCMI_PSSI",
        }],
        afio: None,
    },
    Peripheral {
        name: "DCMIPP",
        address: 0x48002000,
        registers: Some(PeripheralRegisters {
            kind: "dcmipp",
            version: "v2",
            block: "DCMIPP",
            ir: &dcmipp::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
                field: Some("DCMIPPSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB5ENR",
                field: "DCMIPPEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB5RSTR",
                field: "DCMIPPRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB5LPENR",
                field: "DCMIPPLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA1",
                signal: "D0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "D1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "D3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "D8",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "PIXCLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "D0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "D4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "D10",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "VSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "D10",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "D6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "D7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "VSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "D3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "HSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "D7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "D14",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "D4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "D9",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "D13",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "D1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "D1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "D3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "HSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "D15",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "D12",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "D13",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "D14",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "D9",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "PIXCLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "D0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "D8",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "D3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "D5",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "D5",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "D1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "VSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "D4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "D9",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "D7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "D15",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "D15",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF12",
                signal: "D13",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "D10",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "HSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "HSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "D6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "PIXCLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "D12",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "D4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "D6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "HSYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "D12",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "D13",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "D6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN9",
                signal: "D5",
                af: Some(10),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "DCMIPP",
        }],
        afio: None,
    },
    Peripheral {
        name: "DLYB_SDMMC1",
        address: 0x48028000,
        registers: Some(PeripheralRegisters {
            kind: "dlybsd",
            version: "v1",
            block: "DLYBSD",
            ir: &dlybsd::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "DLYB_SDMMC2",
        address: 0x48026c00,
        registers: Some(PeripheralRegisters {
            kind: "dlybsd",
            version: "v1",
            block: "DLYBSD",
            ir: &dlybsd::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "DMA2D",
        address: 0x48021000,
        registers: Some(PeripheralRegisters {
            kind: "dma2d",
            version: "v2",
            block: "DMA2D",
            ir: &dma2d::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Clock("HCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "DMA2DEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "DMA2DRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "DMA2DLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "DMA2D",
        }],
        afio: None,
    },
    Peripheral {
        name: "DTS",
        address: 0x4600a000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4HENR",
                field: "DTSEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4HRSTR",
                field: "DTSRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4HLPENR",
                field: "DTSLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "ETH1",
        address: 0x48036000,
        registers: Some(PeripheralRegisters {
            kind: "eth",
            version: "v2a",
            block: "ETH",
            ir: &eth::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("ETH1CLKSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "ETH1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "ETH1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "ETH1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PD1",
                signal: "MDC",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "MDIO",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "PHY_INTN",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "RGMII_GTX_CLK",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "TX_CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "TX_ER",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "CRS_DV",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "RGMII_RX_CTL",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "RX_DV",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "RGMII_TX_CTL",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "TX_EN",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF12",
                signal: "RGMII_TXD0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF12",
                signal: "TXD0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "RGMII_TXD1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "TXD1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "RGMII_RXD0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "RXD0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "RGMII_RXD1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "RXD1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "RGMII_CLK125",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "PPS_OUT",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "MDIO",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "COL",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "REF_CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "RGMII_RX_CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "RX_CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "RGMII_RXD2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "RXD2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "RGMII_RXD3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "RXD3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG0",
                signal: "PHY_INTN",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "MDC",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "REF_CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "RX_CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "RGMII_TXD2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "TXD2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG4",
                signal: "RGMII_TXD3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG4",
                signal: "TXD3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "RX_ER",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "CRS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "PHY_INTN",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PH5",
                signal: "MDC",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PP10",
                signal: "MDC",
                af: Some(11),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "GLOBAL",
                interrupt: "ETH1",
            },
            PeripheralInterrupt {
                signal: "LPI",
                interrupt: "ETH1",
            },
            PeripheralInterrupt {
                signal: "WKUP",
                interrupt: "ETH1",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "EXTI",
        address: 0x46025000,
        registers: Some(PeripheralRegisters {
            kind: "exti",
            version: "h5",
            block: "EXTI",
            ir: &exti::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "EXTI0",
                interrupt: "EXTI0",
            },
            PeripheralInterrupt {
                signal: "EXTI1",
                interrupt: "EXTI1",
            },
            PeripheralInterrupt {
                signal: "EXTI10",
                interrupt: "EXTI10",
            },
            PeripheralInterrupt {
                signal: "EXTI11",
                interrupt: "EXTI11",
            },
            PeripheralInterrupt {
                signal: "EXTI12",
                interrupt: "EXTI12",
            },
            PeripheralInterrupt {
                signal: "EXTI13",
                interrupt: "EXTI13",
            },
            PeripheralInterrupt {
                signal: "EXTI14",
                interrupt: "EXTI14",
            },
            PeripheralInterrupt {
                signal: "EXTI15",
                interrupt: "EXTI15",
            },
            PeripheralInterrupt {
                signal: "EXTI2",
                interrupt: "EXTI2",
            },
            PeripheralInterrupt {
                signal: "EXTI3",
                interrupt: "EXTI3",
            },
            PeripheralInterrupt {
                signal: "EXTI4",
                interrupt: "EXTI4",
            },
            PeripheralInterrupt {
                signal: "EXTI5",
                interrupt: "EXTI5",
            },
            PeripheralInterrupt {
                signal: "EXTI6",
                interrupt: "EXTI6",
            },
            PeripheralInterrupt {
                signal: "EXTI7",
                interrupt: "EXTI7",
            },
            PeripheralInterrupt {
                signal: "EXTI8",
                interrupt: "EXTI8",
            },
            PeripheralInterrupt {
                signal: "EXTI9",
                interrupt: "EXTI9",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "FDCAN1",
        address: 0x4000a000,
        registers: Some(PeripheralRegisters {
            kind: "can",
            version: "fdcan_v2",
            block: "FDCAN",
            ir: &can::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("FDCANSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1HENR",
                field: "FDCANEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1HRSTR",
                field: "FDCANRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1HLPENR",
                field: "FDCANLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA11",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "RX",
                af: Some(6),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "IT0",
                interrupt: "FDCAN1_IT0",
            },
            PeripheralInterrupt {
                signal: "IT1",
                interrupt: "FDCAN1_IT1",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "FDCAN2",
        address: 0x4000a400,
        registers: Some(PeripheralRegisters {
            kind: "can",
            version: "fdcan_v2",
            block: "FDCAN",
            ir: &can::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("FDCANSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1HENR",
                field: "FDCANEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1HRSTR",
                field: "FDCANRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1HLPENR",
                field: "FDCANLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB1",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "TX",
                af: Some(6),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "IT0",
                interrupt: "FDCAN2_IT0",
            },
            PeripheralInterrupt {
                signal: "IT1",
                interrupt: "FDCAN2_IT1",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "FDCAN3",
        address: 0x4000e800,
        registers: Some(PeripheralRegisters {
            kind: "can",
            version: "fdcan_v2",
            block: "FDCAN",
            ir: &can::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("FDCANSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1HENR",
                field: "FDCANEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1HRSTR",
                field: "FDCANRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1HLPENR",
                field: "FDCANLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PE11",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "RX",
                af: Some(6),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "IT0",
                interrupt: "FDCAN3_IT0",
            },
            PeripheralInterrupt {
                signal: "IT1",
                interrupt: "FDCAN3_IT1",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "FDCANRAM",
        address: 0x4000c000,
        registers: Some(PeripheralRegisters {
            kind: "fdcanram",
            version: "v2",
            block: "FDCANRAM",
            ir: &fdcanram::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "FMC",
        address: 0x48024000,
        registers: Some(PeripheralRegisters {
            kind: "fmc",
            version: "n6",
            block: "FMC",
            ir: &fmc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("FMCSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "FMCEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "FMCRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "FMCLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "D7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA0",
                signal: "DA7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "D6",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "DA6",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "D2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "DA2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "D1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "DA1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "D0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "DA0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "D15",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "DA15",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "D5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "DA5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "A17",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "ALE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "A13",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "NOE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "D4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "DA4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "D3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "DA3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "D13",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "DA13",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "NOE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "D11",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "DA11",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "D10",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "DA10",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "D9",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "DA9",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "D5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "DA5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "D7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "DA7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "D0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "DA0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "D2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "DA2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "A23",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "NBL1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "D13",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "DA13",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "D12",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "DA12",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "D14",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "DA14",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "D15",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "DA15",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "D1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "DA1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "D3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "DA3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "D14",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "DA14",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "CLK",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "NL",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "NE3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "D8",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "DA8",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "NE1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "NWE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "NE4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "A22",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "A6",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "A23",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "A7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "A19",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "A3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "D8",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "DA8",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "A21",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "A5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "D4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "DA4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "A9",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "A8",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "A0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "A16",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "CLE",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "A10",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "A11",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "D6",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "DA6",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "A1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "A17",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "ALE",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "A18",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "A2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "NBL0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "SDCLK",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "D9",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "DA9",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "D10",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "DA10",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "A15",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "BA1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "SDNWE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "SDNRAS",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "SDNCAS",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "NWE",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "SDNE0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "SDCKE0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "D11",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "DA11",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "D12",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "DA12",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "SDNE1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "SDCKE1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "A20",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "A4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "A12",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE9",
                signal: "A14",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE9",
                signal: "BA0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "NWAIT",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "NL",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "NE3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "NWE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "A19",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "A16",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "CLE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "A18",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "NE1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "NCE",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "NE2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "CLK",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "A21",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "A20",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "D8",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "DA8",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "NE3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "D9",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "DA9",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PN0",
                signal: "A25",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PN1",
                signal: "A24",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PN2",
                signal: "A23",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PN3",
                signal: "A22",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PO0",
                signal: "A22",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PO1",
                signal: "A23",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PO2",
                signal: "A24",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PO3",
                signal: "A25",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PO4",
                signal: "A24",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PO4",
                signal: "NBL2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PO5",
                signal: "A25",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PO5",
                signal: "NBL3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PP0",
                signal: "D16",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP1",
                signal: "D17",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP10",
                signal: "D26",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP11",
                signal: "D27",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP12",
                signal: "D28",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP13",
                signal: "D29",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP14",
                signal: "D30",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP15",
                signal: "D31",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP2",
                signal: "D18",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP3",
                signal: "D19",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP4",
                signal: "D20",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP5",
                signal: "D21",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP6",
                signal: "D22",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP7",
                signal: "D23",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP8",
                signal: "D24",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PP9",
                signal: "D25",
                af: Some(12),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "TXRX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(5),
            },
            PeripheralDmaChannel {
                signal: "BCH",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(6),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "FMC",
        }],
        afio: None,
    },
    Peripheral {
        name: "GFXMMU",
        address: 0x48030000,
        registers: Some(PeripheralRegisters {
            kind: "gfxmmu",
            version: "n6",
            block: "GFXMMU",
            ir: &gfxmmu::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Clock("HCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "GFXMMUEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "GFXMMURST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "GFXMMULPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "GFXMMU",
        }],
        afio: None,
    },
    Peripheral {
        name: "GFXTIM",
        address: 0x48004000,
        registers: Some(PeripheralRegisters {
            kind: "gfxtim",
            version: "v1",
            block: "GFXTIM",
            ir: &gfxtim::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK5",
            kernel_clock: Clock("PCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "APB5ENR",
                field: "GFXTIMEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB5RSTR",
                field: "GFXTIMRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB5LPENR",
                field: "GFXTIMLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB3",
                signal: "FCKCAL",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "LCKCAL",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "TE",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "FCKCAL",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "LCKCAL",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "FCKCAL",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "LCKCAL",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "FCKCAL",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "LCKCAL",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "TE",
                af: Some(12),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "GFXTIM",
        }],
        afio: None,
    },
    Peripheral {
        name: "GPDMA1",
        address: 0x40021000,
        registers: Some(PeripheralRegisters {
            kind: "gpdma",
            version: "v1",
            block: "GPDMA",
            ir: &gpdma::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "GPDMA1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "GPDMA1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "GPDMA1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "DCMIPP_P0_FRAMEEND",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "DCMIPP_P0_LINEEND",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "DCMIPP_P0_HSYNC",
                },
                PeripheralTriggerSource {
                    value: 3,
                    source: "DCMIPP_P0_VSYNC",
                },
                PeripheralTriggerSource {
                    value: 4,
                    source: "DCMIPP_P1_FRAMEEND",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "DCMIPP_P1_LINEEND",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "DCMIPP_P1_HSYNC",
                },
                PeripheralTriggerSource {
                    value: 7,
                    source: "DCMIPP_P1_VSYNC",
                },
                PeripheralTriggerSource {
                    value: 8,
                    source: "DCMIPP_P2_FRAMEEND",
                },
                PeripheralTriggerSource {
                    value: 9,
                    source: "DCMIPP_P2_LINEEND",
                },
                PeripheralTriggerSource {
                    value: 10,
                    source: "DCMIPP_P2_HSYNC",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "DCMIPP_P2_VSYNC",
                },
                PeripheralTriggerSource {
                    value: 12,
                    source: "DMA2D_CTC",
                },
                PeripheralTriggerSource {
                    value: 13,
                    source: "DMA2D_TC",
                },
                PeripheralTriggerSource {
                    value: 14,
                    source: "DMA2D_TW",
                },
                PeripheralTriggerSource {
                    value: 15,
                    source: "JPEG_EOC_TRG",
                },
                PeripheralTriggerSource {
                    value: 16,
                    source: "JPEG_IFNF_TRG",
                },
                PeripheralTriggerSource {
                    value: 17,
                    source: "JPEG_IFT_TRG",
                },
                PeripheralTriggerSource {
                    value: 18,
                    source: "JPEG_OFNE_TRG",
                },
                PeripheralTriggerSource {
                    value: 19,
                    source: "JPEG_OFT_TRG",
                },
                PeripheralTriggerSource {
                    value: 20,
                    source: "LTDC_LI",
                },
                PeripheralTriggerSource {
                    value: 21,
                    source: "GPU2D_FLAG0",
                },
                PeripheralTriggerSource {
                    value: 22,
                    source: "GPU2D_FLAG1",
                },
                PeripheralTriggerSource {
                    value: 23,
                    source: "GPU2D_FLAG2",
                },
                PeripheralTriggerSource {
                    value: 24,
                    source: "GPU2D_FLAG3",
                },
                PeripheralTriggerSource {
                    value: 25,
                    source: "GFXTIM_EV4",
                },
                PeripheralTriggerSource {
                    value: 26,
                    source: "GFXTIM_EV3",
                },
                PeripheralTriggerSource {
                    value: 27,
                    source: "GFXTIM_EV2",
                },
                PeripheralTriggerSource {
                    value: 28,
                    source: "GFXTIM_EV1",
                },
                PeripheralTriggerSource {
                    value: 30,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 31,
                    source: "LPTIM1_CH2",
                },
                PeripheralTriggerSource {
                    value: 32,
                    source: "LPTIM2_CH1",
                },
                PeripheralTriggerSource {
                    value: 33,
                    source: "LPTIM2_CH2",
                },
                PeripheralTriggerSource {
                    value: 34,
                    source: "LPTIM3_CH1",
                },
                PeripheralTriggerSource {
                    value: 35,
                    source: "LPTIM3_CH2",
                },
                PeripheralTriggerSource {
                    value: 36,
                    source: "LPTIM4_TRGO",
                },
                PeripheralTriggerSource {
                    value: 37,
                    source: "LPTIM5_TRGO",
                },
                PeripheralTriggerSource {
                    value: 39,
                    source: "RTC_WUT_TRG",
                },
                PeripheralTriggerSource {
                    value: 40,
                    source: "LPUART1_IT_R_WUP_ASYNC",
                },
                PeripheralTriggerSource {
                    value: 41,
                    source: "LPUART1_IT_T_WUP_ASYNC",
                },
                PeripheralTriggerSource {
                    value: 42,
                    source: "SPI6_IT",
                },
                PeripheralTriggerSource {
                    value: 44,
                    source: "TIM1_TRGO",
                },
                PeripheralTriggerSource {
                    value: 45,
                    source: "TIM1_TRGO2",
                },
                PeripheralTriggerSource {
                    value: 46,
                    source: "TIM2_TRGO",
                },
                PeripheralTriggerSource {
                    value: 47,
                    source: "TIM3_TRGO",
                },
                PeripheralTriggerSource {
                    value: 48,
                    source: "TIM4_TRGO",
                },
                PeripheralTriggerSource {
                    value: 49,
                    source: "TIM5_TRGO",
                },
                PeripheralTriggerSource {
                    value: 50,
                    source: "TIM6_TRGO",
                },
                PeripheralTriggerSource {
                    value: 51,
                    source: "TIM7_TRGO",
                },
                PeripheralTriggerSource {
                    value: 52,
                    source: "TIM8_TRGO",
                },
                PeripheralTriggerSource {
                    value: 53,
                    source: "TIM8_TRGO2",
                },
                PeripheralTriggerSource {
                    value: 57,
                    source: "TIM12_TRGO",
                },
                PeripheralTriggerSource {
                    value: 58,
                    source: "TIM15_TRGO",
                },
                PeripheralTriggerSource {
                    value: 60,
                    source: "HPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 61,
                    source: "HPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 62,
                    source: "HPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 63,
                    source: "HPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 64,
                    source: "HPDMA1_CH4_TC",
                },
                PeripheralTriggerSource {
                    value: 65,
                    source: "HPDMA1_CH5_TC",
                },
                PeripheralTriggerSource {
                    value: 66,
                    source: "HPDMA1_CH6_TC",
                },
                PeripheralTriggerSource {
                    value: 67,
                    source: "HPDMA1_CH7_TC",
                },
                PeripheralTriggerSource {
                    value: 68,
                    source: "HPDMA1_CH8_TC",
                },
                PeripheralTriggerSource {
                    value: 69,
                    source: "HPDMA1_CH9_TC",
                },
                PeripheralTriggerSource {
                    value: 70,
                    source: "HPDMA1_CH10_TC",
                },
                PeripheralTriggerSource {
                    value: 71,
                    source: "HPDMA1_CH11_TC",
                },
                PeripheralTriggerSource {
                    value: 72,
                    source: "HPDMA1_CH12_TC",
                },
                PeripheralTriggerSource {
                    value: 73,
                    source: "HPDMA1_CH13_TC",
                },
                PeripheralTriggerSource {
                    value: 74,
                    source: "HPDMA1_CH14_TC",
                },
                PeripheralTriggerSource {
                    value: 75,
                    source: "HPDMA1_CH15_TC",
                },
                PeripheralTriggerSource {
                    value: 76,
                    source: "GPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 77,
                    source: "GPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 78,
                    source: "GPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 79,
                    source: "GPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 80,
                    source: "GPDMA1_CH4_TC",
                },
                PeripheralTriggerSource {
                    value: 81,
                    source: "GPDMA1_CH5_TC",
                },
                PeripheralTriggerSource {
                    value: 82,
                    source: "GPDMA1_CH6_TC",
                },
                PeripheralTriggerSource {
                    value: 83,
                    source: "GPDMA1_CH7_TC",
                },
                PeripheralTriggerSource {
                    value: 84,
                    source: "GPDMA1_CH8_TC",
                },
                PeripheralTriggerSource {
                    value: 85,
                    source: "GPDMA1_CH9_TC",
                },
                PeripheralTriggerSource {
                    value: 86,
                    source: "GPDMA1_CH10_TC",
                },
                PeripheralTriggerSource {
                    value: 87,
                    source: "GPDMA1_CH11_TC",
                },
                PeripheralTriggerSource {
                    value: 88,
                    source: "GPDMA1_CH12_TC",
                },
                PeripheralTriggerSource {
                    value: 89,
                    source: "GPDMA1_CH13_TC",
                },
                PeripheralTriggerSource {
                    value: 90,
                    source: "GPDMA1_CH14_TC",
                },
                PeripheralTriggerSource {
                    value: 91,
                    source: "GPDMA1_CH15_TC",
                },
                PeripheralTriggerSource {
                    value: 93,
                    source: "EXTI0_TRG",
                },
                PeripheralTriggerSource {
                    value: 94,
                    source: "EXTI1_TRG",
                },
                PeripheralTriggerSource {
                    value: 95,
                    source: "EXTI2_TRG",
                },
                PeripheralTriggerSource {
                    value: 96,
                    source: "EXTI3_TRG",
                },
                PeripheralTriggerSource {
                    value: 97,
                    source: "EXTI4_TRG",
                },
                PeripheralTriggerSource {
                    value: 98,
                    source: "EXTI5_TRG",
                },
                PeripheralTriggerSource {
                    value: 99,
                    source: "EXTI6_TRG",
                },
                PeripheralTriggerSource {
                    value: 100,
                    source: "EXTI7_TRG",
                },
                PeripheralTriggerSource {
                    value: 101,
                    source: "EXTI8_TRG",
                },
                PeripheralTriggerSource {
                    value: 102,
                    source: "EXTI9_TRG",
                },
                PeripheralTriggerSource {
                    value: 103,
                    source: "EXTI10_TRG",
                },
                PeripheralTriggerSource {
                    value: 104,
                    source: "EXTI11_TRG",
                },
                PeripheralTriggerSource {
                    value: 105,
                    source: "EXTI12_TRG",
                },
                PeripheralTriggerSource {
                    value: 106,
                    source: "EXTI13_TRG",
                },
                PeripheralTriggerSource {
                    value: 107,
                    source: "EXTI14_TRG",
                },
                PeripheralTriggerSource {
                    value: 108,
                    source: "EXTI15_TRG",
                },
            ],
        }],
        interrupts: &[
            PeripheralInterrupt {
                signal: "CH0",
                interrupt: "GPDMA1_CHANNEL0",
            },
            PeripheralInterrupt {
                signal: "CH1",
                interrupt: "GPDMA1_CHANNEL1",
            },
            PeripheralInterrupt {
                signal: "CH10",
                interrupt: "GPDMA1_CHANNEL10",
            },
            PeripheralInterrupt {
                signal: "CH11",
                interrupt: "GPDMA1_CHANNEL11",
            },
            PeripheralInterrupt {
                signal: "CH12",
                interrupt: "GPDMA1_CHANNEL12",
            },
            PeripheralInterrupt {
                signal: "CH13",
                interrupt: "GPDMA1_CHANNEL13",
            },
            PeripheralInterrupt {
                signal: "CH14",
                interrupt: "GPDMA1_CHANNEL14",
            },
            PeripheralInterrupt {
                signal: "CH15",
                interrupt: "GPDMA1_CHANNEL15",
            },
            PeripheralInterrupt {
                signal: "CH2",
                interrupt: "GPDMA1_CHANNEL2",
            },
            PeripheralInterrupt {
                signal: "CH3",
                interrupt: "GPDMA1_CHANNEL3",
            },
            PeripheralInterrupt {
                signal: "CH4",
                interrupt: "GPDMA1_CHANNEL4",
            },
            PeripheralInterrupt {
                signal: "CH5",
                interrupt: "GPDMA1_CHANNEL5",
            },
            PeripheralInterrupt {
                signal: "CH6",
                interrupt: "GPDMA1_CHANNEL6",
            },
            PeripheralInterrupt {
                signal: "CH7",
                interrupt: "GPDMA1_CHANNEL7",
            },
            PeripheralInterrupt {
                signal: "CH8",
                interrupt: "GPDMA1_CHANNEL8",
            },
            PeripheralInterrupt {
                signal: "CH9",
                interrupt: "GPDMA1_CHANNEL9",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "GPIOA",
        address: 0x46020000,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "GPIOAEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "GPIOARST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "GPIOALPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "GPIOB",
        address: 0x46020400,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "GPIOBEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "GPIOBRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "GPIOBLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "GPIOC",
        address: 0x46020800,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "GPIOCEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "GPIOCRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "GPIOCLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "GPIOD",
        address: 0x46020c00,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "GPIODEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "GPIODRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "GPIODLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "GPIOE",
        address: 0x46021000,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "GPIOEEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "GPIOERST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "GPIOELPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "GPIOF",
        address: 0x46021400,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "GPIOFEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "GPIOFRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "GPIOFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "GPIOG",
        address: 0x46021800,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "GPIOGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "GPIOGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "GPIOGLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "GPIOH",
        address: 0x46021c00,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "GPIOHEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "GPIOHRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "GPIOHLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "GPION",
        address: 0x46023400,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "GPIONEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "GPIONRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "GPIONLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "GPIOO",
        address: 0x46023800,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "GPIOOEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "GPIOORST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "GPIOOLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "GPIOP",
        address: 0x46023c00,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "GPIOPEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "GPIOPRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "GPIOPLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "GPIOQ",
        address: 0x46024000,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "GPIOQEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "GPIOQRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "GPIOQLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "GPU2D",
        address: 0x48034000,
        registers: Some(PeripheralRegisters {
            kind: "gpu2d",
            version: "v1",
            block: "GPU2D",
            ir: &gpu2d::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Clock("HCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "GPU2DEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "GPU2DRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "GPU2DLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "GPU2D_ER",
            },
            PeripheralInterrupt {
                signal: "GLOBAL",
                interrupt: "GPU2D",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "HASH",
        address: 0x44020400,
        registers: Some(PeripheralRegisters {
            kind: "hash",
            version: "v3",
            block: "HASH",
            ir: &hash::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "HASHEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB3RSTR",
                field: "HASHRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "HASHLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(13),
            },
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(13),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "HASH",
        }],
        afio: None,
    },
    Peripheral {
        name: "HPDMA1",
        address: 0x48020000,
        registers: Some(PeripheralRegisters {
            kind: "gpdma",
            version: "v1",
            block: "GPDMA",
            ir: &gpdma::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Clock("HCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "HPDMA1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "HPDMA1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "HPDMA1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "DCMIPP_P0_FRAMEEND",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "DCMIPP_P0_LINEEND",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "DCMIPP_P0_HSYNC",
                },
                PeripheralTriggerSource {
                    value: 3,
                    source: "DCMIPP_P0_VSYNC",
                },
                PeripheralTriggerSource {
                    value: 4,
                    source: "DCMIPP_P1_FRAMEEND",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "DCMIPP_P1_LINEEND",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "DCMIPP_P1_HSYNC",
                },
                PeripheralTriggerSource {
                    value: 7,
                    source: "DCMIPP_P1_VSYNC",
                },
                PeripheralTriggerSource {
                    value: 8,
                    source: "DCMIPP_P2_FRAMEEND",
                },
                PeripheralTriggerSource {
                    value: 9,
                    source: "DCMIPP_P2_LINEEND",
                },
                PeripheralTriggerSource {
                    value: 10,
                    source: "DCMIPP_P2_HSYNC",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "DCMIPP_P2_VSYNC",
                },
                PeripheralTriggerSource {
                    value: 12,
                    source: "DMA2D_CTC",
                },
                PeripheralTriggerSource {
                    value: 13,
                    source: "DMA2D_TC",
                },
                PeripheralTriggerSource {
                    value: 14,
                    source: "DMA2D_TW",
                },
                PeripheralTriggerSource {
                    value: 15,
                    source: "JPEG_EOC_TRG",
                },
                PeripheralTriggerSource {
                    value: 16,
                    source: "JPEG_IFNF_TRG",
                },
                PeripheralTriggerSource {
                    value: 17,
                    source: "JPEG_IFT_TRG",
                },
                PeripheralTriggerSource {
                    value: 18,
                    source: "JPEG_OFNE_TRG",
                },
                PeripheralTriggerSource {
                    value: 19,
                    source: "JPEG_OFT_TRG",
                },
                PeripheralTriggerSource {
                    value: 20,
                    source: "LTDC_LI",
                },
                PeripheralTriggerSource {
                    value: 21,
                    source: "GPU2D_FLAG0",
                },
                PeripheralTriggerSource {
                    value: 22,
                    source: "GPU2D_FLAG1",
                },
                PeripheralTriggerSource {
                    value: 23,
                    source: "GPU2D_FLAG2",
                },
                PeripheralTriggerSource {
                    value: 24,
                    source: "GPU2D_FLAG3",
                },
                PeripheralTriggerSource {
                    value: 25,
                    source: "GFXTIM_EV4",
                },
                PeripheralTriggerSource {
                    value: 26,
                    source: "GFXTIM_EV3",
                },
                PeripheralTriggerSource {
                    value: 27,
                    source: "GFXTIM_EV2",
                },
                PeripheralTriggerSource {
                    value: 28,
                    source: "GFXTIM_EV1",
                },
                PeripheralTriggerSource {
                    value: 30,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 31,
                    source: "LPTIM1_CH2",
                },
                PeripheralTriggerSource {
                    value: 32,
                    source: "LPTIM2_CH1",
                },
                PeripheralTriggerSource {
                    value: 33,
                    source: "LPTIM2_CH2",
                },
                PeripheralTriggerSource {
                    value: 34,
                    source: "LPTIM3_CH1",
                },
                PeripheralTriggerSource {
                    value: 35,
                    source: "LPTIM3_CH2",
                },
                PeripheralTriggerSource {
                    value: 36,
                    source: "LPTIM4_TRGO",
                },
                PeripheralTriggerSource {
                    value: 37,
                    source: "LPTIM5_TRGO",
                },
                PeripheralTriggerSource {
                    value: 39,
                    source: "RTC_WUT_TRG",
                },
                PeripheralTriggerSource {
                    value: 40,
                    source: "LPUART1_IT_R_WUP_ASYNC",
                },
                PeripheralTriggerSource {
                    value: 41,
                    source: "LPUART1_IT_T_WUP_ASYNC",
                },
                PeripheralTriggerSource {
                    value: 42,
                    source: "SPI6_IT",
                },
                PeripheralTriggerSource {
                    value: 44,
                    source: "TIM1_TRGO",
                },
                PeripheralTriggerSource {
                    value: 45,
                    source: "TIM1_TRGO2",
                },
                PeripheralTriggerSource {
                    value: 46,
                    source: "TIM2_TRGO",
                },
                PeripheralTriggerSource {
                    value: 47,
                    source: "TIM3_TRGO",
                },
                PeripheralTriggerSource {
                    value: 48,
                    source: "TIM4_TRGO",
                },
                PeripheralTriggerSource {
                    value: 49,
                    source: "TIM5_TRGO",
                },
                PeripheralTriggerSource {
                    value: 50,
                    source: "TIM6_TRGO",
                },
                PeripheralTriggerSource {
                    value: 51,
                    source: "TIM7_TRGO",
                },
                PeripheralTriggerSource {
                    value: 52,
                    source: "TIM8_TRGO",
                },
                PeripheralTriggerSource {
                    value: 53,
                    source: "TIM8_TRGO2",
                },
                PeripheralTriggerSource {
                    value: 57,
                    source: "TIM12_TRGO",
                },
                PeripheralTriggerSource {
                    value: 58,
                    source: "TIM15_TRGO",
                },
                PeripheralTriggerSource {
                    value: 60,
                    source: "HPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 61,
                    source: "HPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 62,
                    source: "HPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 63,
                    source: "HPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 64,
                    source: "HPDMA1_CH4_TC",
                },
                PeripheralTriggerSource {
                    value: 65,
                    source: "HPDMA1_CH5_TC",
                },
                PeripheralTriggerSource {
                    value: 66,
                    source: "HPDMA1_CH6_TC",
                },
                PeripheralTriggerSource {
                    value: 67,
                    source: "HPDMA1_CH7_TC",
                },
                PeripheralTriggerSource {
                    value: 68,
                    source: "HPDMA1_CH8_TC",
                },
                PeripheralTriggerSource {
                    value: 69,
                    source: "HPDMA1_CH9_TC",
                },
                PeripheralTriggerSource {
                    value: 70,
                    source: "HPDMA1_CH10_TC",
                },
                PeripheralTriggerSource {
                    value: 71,
                    source: "HPDMA1_CH11_TC",
                },
                PeripheralTriggerSource {
                    value: 72,
                    source: "HPDMA1_CH12_TC",
                },
                PeripheralTriggerSource {
                    value: 73,
                    source: "HPDMA1_CH13_TC",
                },
                PeripheralTriggerSource {
                    value: 74,
                    source: "HPDMA1_CH14_TC",
                },
                PeripheralTriggerSource {
                    value: 75,
                    source: "HPDMA1_CH15_TC",
                },
                PeripheralTriggerSource {
                    value: 76,
                    source: "GPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 77,
                    source: "GPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 78,
                    source: "GPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 79,
                    source: "GPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 80,
                    source: "GPDMA1_CH4_TC",
                },
                PeripheralTriggerSource {
                    value: 81,
                    source: "GPDMA1_CH5_TC",
                },
                PeripheralTriggerSource {
                    value: 82,
                    source: "GPDMA1_CH6_TC",
                },
                PeripheralTriggerSource {
                    value: 83,
                    source: "GPDMA1_CH7_TC",
                },
                PeripheralTriggerSource {
                    value: 84,
                    source: "GPDMA1_CH8_TC",
                },
                PeripheralTriggerSource {
                    value: 85,
                    source: "GPDMA1_CH9_TC",
                },
                PeripheralTriggerSource {
                    value: 86,
                    source: "GPDMA1_CH10_TC",
                },
                PeripheralTriggerSource {
                    value: 87,
                    source: "GPDMA1_CH11_TC",
                },
                PeripheralTriggerSource {
                    value: 88,
                    source: "GPDMA1_CH12_TC",
                },
                PeripheralTriggerSource {
                    value: 89,
                    source: "GPDMA1_CH13_TC",
                },
                PeripheralTriggerSource {
                    value: 90,
                    source: "GPDMA1_CH14_TC",
                },
                PeripheralTriggerSource {
                    value: 91,
                    source: "GPDMA1_CH15_TC",
                },
                PeripheralTriggerSource {
                    value: 93,
                    source: "EXTI0_TRG",
                },
                PeripheralTriggerSource {
                    value: 94,
                    source: "EXTI1_TRG",
                },
                PeripheralTriggerSource {
                    value: 95,
                    source: "EXTI2_TRG",
                },
                PeripheralTriggerSource {
                    value: 96,
                    source: "EXTI3_TRG",
                },
                PeripheralTriggerSource {
                    value: 97,
                    source: "EXTI4_TRG",
                },
                PeripheralTriggerSource {
                    value: 98,
                    source: "EXTI5_TRG",
                },
                PeripheralTriggerSource {
                    value: 99,
                    source: "EXTI6_TRG",
                },
                PeripheralTriggerSource {
                    value: 100,
                    source: "EXTI7_TRG",
                },
                PeripheralTriggerSource {
                    value: 101,
                    source: "EXTI8_TRG",
                },
                PeripheralTriggerSource {
                    value: 102,
                    source: "EXTI9_TRG",
                },
                PeripheralTriggerSource {
                    value: 103,
                    source: "EXTI10_TRG",
                },
                PeripheralTriggerSource {
                    value: 104,
                    source: "EXTI11_TRG",
                },
                PeripheralTriggerSource {
                    value: 105,
                    source: "EXTI12_TRG",
                },
                PeripheralTriggerSource {
                    value: 106,
                    source: "EXTI13_TRG",
                },
                PeripheralTriggerSource {
                    value: 107,
                    source: "EXTI14_TRG",
                },
                PeripheralTriggerSource {
                    value: 108,
                    source: "EXTI15_TRG",
                },
            ],
        }],
        interrupts: &[
            PeripheralInterrupt {
                signal: "CH0",
                interrupt: "HPDMA1_CHANNEL0",
            },
            PeripheralInterrupt {
                signal: "CH1",
                interrupt: "HPDMA1_CHANNEL1",
            },
            PeripheralInterrupt {
                signal: "CH10",
                interrupt: "HPDMA1_CHANNEL10",
            },
            PeripheralInterrupt {
                signal: "CH11",
                interrupt: "HPDMA1_CHANNEL11",
            },
            PeripheralInterrupt {
                signal: "CH12",
                interrupt: "HPDMA1_CHANNEL12",
            },
            PeripheralInterrupt {
                signal: "CH13",
                interrupt: "HPDMA1_CHANNEL13",
            },
            PeripheralInterrupt {
                signal: "CH14",
                interrupt: "HPDMA1_CHANNEL14",
            },
            PeripheralInterrupt {
                signal: "CH15",
                interrupt: "HPDMA1_CHANNEL15",
            },
            PeripheralInterrupt {
                signal: "CH2",
                interrupt: "HPDMA1_CHANNEL2",
            },
            PeripheralInterrupt {
                signal: "CH3",
                interrupt: "HPDMA1_CHANNEL3",
            },
            PeripheralInterrupt {
                signal: "CH4",
                interrupt: "HPDMA1_CHANNEL4",
            },
            PeripheralInterrupt {
                signal: "CH5",
                interrupt: "HPDMA1_CHANNEL5",
            },
            PeripheralInterrupt {
                signal: "CH6",
                interrupt: "HPDMA1_CHANNEL6",
            },
            PeripheralInterrupt {
                signal: "CH7",
                interrupt: "HPDMA1_CHANNEL7",
            },
            PeripheralInterrupt {
                signal: "CH8",
                interrupt: "HPDMA1_CHANNEL8",
            },
            PeripheralInterrupt {
                signal: "CH9",
                interrupt: "HPDMA1_CHANNEL9",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "I2C1",
        address: 0x40005400,
        registers: Some(PeripheralRegisters {
            kind: "i2c",
            version: "v3",
            block: "I2C",
            ir: &i2c::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("I2C1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "I2C1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "I2C1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "I2C1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB5",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "SCL",
                af: Some(4),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(95),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(95),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(96),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(96),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "I2C1_ER",
            },
            PeripheralInterrupt {
                signal: "EV",
                interrupt: "I2C1_EV",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "I2C2",
        address: 0x40005800,
        registers: Some(PeripheralRegisters {
            kind: "i2c",
            version: "v3",
            block: "I2C",
            ir: &i2c::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("I2C2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "I2C2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "I2C2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "I2C2LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB10",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "SDA",
                af: Some(4),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(97),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(97),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(98),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(98),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "I2C2_ER",
            },
            PeripheralInterrupt {
                signal: "EV",
                interrupt: "I2C2_EV",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "I2C3",
        address: 0x40005c00,
        registers: Some(PeripheralRegisters {
            kind: "i2c",
            version: "v3",
            block: "I2C",
            ir: &i2c::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("I2C3SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "I2C3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "I2C3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "I2C3LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA8",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "SDA",
                af: Some(4),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(99),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(99),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(100),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(100),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "I2C3_ER",
            },
            PeripheralInterrupt {
                signal: "EV",
                interrupt: "I2C3_EV",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "I2C4",
        address: 0x46001c00,
        registers: Some(PeripheralRegisters {
            kind: "i2c",
            version: "v3",
            block: "I2C",
            ir: &i2c::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("I2C4SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4LENR",
                field: "I2C4EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4LRSTR",
                field: "I2C4RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LLPENR",
                field: "I2C4LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PC10",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "SMBA",
                af: Some(4),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(101),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(101),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(102),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(102),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "I2C4_ER",
            },
            PeripheralInterrupt {
                signal: "EV",
                interrupt: "I2C4_EV",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "I3C1",
        address: 0x40006000,
        registers: Some(PeripheralRegisters {
            kind: "i3c",
            version: "v1",
            block: "I3C",
            ir: &i3c::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("I3C1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "I3C1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "I3C1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "I3C1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA5",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "SDA",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "SCL",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "SDA",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "SCL",
                af: Some(7),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(103),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(103),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(104),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(104),
            },
            PeripheralDmaChannel {
                signal: "TC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(141),
            },
            PeripheralDmaChannel {
                signal: "TC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(141),
            },
            PeripheralDmaChannel {
                signal: "RS",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(142),
            },
            PeripheralDmaChannel {
                signal: "RS",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(142),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "I3C1_ER",
            },
            PeripheralInterrupt {
                signal: "EV",
                interrupt: "I3C1_EV",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "I3C2",
        address: 0x40006400,
        registers: Some(PeripheralRegisters {
            kind: "i3c",
            version: "v1",
            block: "I3C",
            ir: &i3c::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("I3C2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "I3C2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "I3C2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "I3C2LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA8",
                signal: "SCL",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "SDA",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "SCL",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "SDA",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "SCL",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "SDA",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PH7",
                signal: "SCL",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PH8",
                signal: "SDA",
                af: Some(2),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(105),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(105),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(106),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(106),
            },
            PeripheralDmaChannel {
                signal: "TC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(143),
            },
            PeripheralDmaChannel {
                signal: "TC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(143),
            },
            PeripheralDmaChannel {
                signal: "RS",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(144),
            },
            PeripheralDmaChannel {
                signal: "RS",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(144),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "I3C2_ER",
            },
            PeripheralInterrupt {
                signal: "EV",
                interrupt: "I3C2_EV",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "ICACHE",
        address: 0x48035000,
        registers: Some(PeripheralRegisters {
            kind: "icache",
            version: "v1_0crr",
            block: "ICACHE",
            ir: &icache::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "ICACHE",
        }],
        afio: None,
    },
    Peripheral {
        name: "IWDG",
        address: 0x46004800,
        registers: Some(PeripheralRegisters {
            kind: "iwdg",
            version: "c5",
            block: "IWDG",
            ir: &iwdg::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "IWDG",
        }],
        afio: None,
    },
    Peripheral {
        name: "JPEG",
        address: 0x48023000,
        registers: Some(PeripheralRegisters {
            kind: "jpeg",
            version: "v1",
            block: "JPEG",
            ir: &jpeg::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Clock("HCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "JPEGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "JPEGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "JPEGLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(0),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(0),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(1),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(1),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "JPEG",
        }],
        afio: None,
    },
    Peripheral {
        name: "LPTIM1",
        address: 0x40002400,
        registers: Some(PeripheralRegisters {
            kind: "lptim",
            version: "v2a",
            block: "LPTIM",
            ir: &lptim::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR12"),
                field: Some("LPTIM1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "LPTIM1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "LPTIM1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "LPTIM1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB13",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "IN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "IN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "IN1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "IN1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "ETR",
                af: Some(1),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(70),
            },
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(70),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(71),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(71),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(72),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(72),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "LPTIM1",
        }],
        afio: None,
    },
    Peripheral {
        name: "LPTIM2",
        address: 0x46002400,
        registers: Some(PeripheralRegisters {
            kind: "lptim",
            version: "v2a",
            block: "LPTIM",
            ir: &lptim::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR12"),
                field: Some("LPTIM2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4LENR",
                field: "LPTIM2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4LRSTR",
                field: "LPTIM2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LLPENR",
                field: "LPTIM2LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB10",
                signal: "IN1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "ETR",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "IN2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "ETR",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "CH1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "IN2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "CH1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "IN1",
                af: Some(3),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(73),
            },
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(73),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(74),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(74),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(75),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(75),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "LPTIM2",
        }],
        afio: None,
    },
    Peripheral {
        name: "LPTIM3",
        address: 0x46002800,
        registers: Some(PeripheralRegisters {
            kind: "lptim",
            version: "v2a",
            block: "LPTIM",
            ir: &lptim::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR12"),
                field: Some("LPTIM3SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4LENR",
                field: "LPTIM3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4LRSTR",
                field: "LPTIM3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LLPENR",
                field: "LPTIM3LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA1",
                signal: "IN1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "IN2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "ETR",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "CH1",
                af: Some(3),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(76),
            },
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(76),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(77),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(77),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(78),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(78),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "LPTIM3",
        }],
        afio: None,
    },
    Peripheral {
        name: "LPTIM4",
        address: 0x46002c00,
        registers: Some(PeripheralRegisters {
            kind: "lptim",
            version: "v2a",
            block: "LPTIM",
            ir: &lptim::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR12"),
                field: Some("LPTIM4SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4LENR",
                field: "LPTIM4EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4LRSTR",
                field: "LPTIM4RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LLPENR",
                field: "LPTIM4LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB4",
                signal: "ETR",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "OUT",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "IN1",
                af: Some(3),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "LPTIM4",
        }],
        afio: None,
    },
    Peripheral {
        name: "LPTIM5",
        address: 0x46003000,
        registers: Some(PeripheralRegisters {
            kind: "lptim",
            version: "v2a",
            block: "LPTIM",
            ir: &lptim::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR12"),
                field: Some("LPTIM5SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4LENR",
                field: "LPTIM5EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4LRSTR",
                field: "LPTIM5RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LLPENR",
                field: "LPTIM5LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PE2",
                signal: "IN1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "OUT",
                af: Some(1),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "LPTIM5",
        }],
        afio: None,
    },
    Peripheral {
        name: "LPUART1",
        address: 0x46000c00,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "LPUART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR14"),
                field: Some("LPUART1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4LENR",
                field: "LPUART1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4LRSTR",
                field: "LPUART1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LLPENR",
                field: "LPUART1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA10",
                signal: "RX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "CTS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "DE",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "RTS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "TX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "TX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "RX",
                af: Some(3),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(127),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(127),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(128),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(128),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "LPUART1",
        }],
        afio: None,
    },
    Peripheral {
        name: "LTDC",
        address: 0x48001000,
        registers: Some(PeripheralRegisters {
            kind: "ltdc",
            version: "v1_3",
            block: "LTDC",
            ir: &ltdc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("LTDCSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB5ENR",
                field: "LTDCEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB5RSTR",
                field: "LTDCRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB5LPENR",
                field: "LTDCLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "G3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "G2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "B4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "B3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "B2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "R5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "B7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CLK",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "B7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "HSYNC",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "B1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "R4",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "B6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "B5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "R1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "G7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "G6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "G5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "CLK",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "HSYNC",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "G4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "B2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "R3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "R2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "R4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "DE",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "VSYNC",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "B0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "B3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "R6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "R2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "R7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "R1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "VSYNC",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "G1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "R1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "B0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "G0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "G1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "B1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "R4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "R3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "G0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "DE",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "VSYNC",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "R6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "HSYNC",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG0",
                signal: "R0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG0",
                signal: "VSYNC",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "G1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "G4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "R6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "G0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "DE",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "B1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "B0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "R0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG4",
                signal: "B0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "B1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "B3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "G7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "R7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH3",
                signal: "B4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH4",
                signal: "R4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH6",
                signal: "B5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PN10",
                signal: "B4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PN11",
                signal: "B6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PO2",
                signal: "B7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PO3",
                signal: "G3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PO4",
                signal: "B4",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PP15",
                signal: "B5",
                af: Some(14),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "LTDC_LO_ERR",
            },
            PeripheralInterrupt {
                signal: "LO",
                interrupt: "LTDC_LO",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "LTDC_UP",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "MCE1",
        address: 0x4802b800,
        registers: Some(PeripheralRegisters {
            kind: "mce",
            version: "n6",
            block: "MCE",
            ir: &mce::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Clock("HCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "MCE1EN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "MCE1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "MCE1",
        }],
        afio: None,
    },
    Peripheral {
        name: "MCE2",
        address: 0x4802bc00,
        registers: Some(PeripheralRegisters {
            kind: "mce",
            version: "n6",
            block: "MCE",
            ir: &mce::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Clock("HCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "MCE2EN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "MCE2LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "MCE2",
        }],
        afio: None,
    },
    Peripheral {
        name: "MCE3",
        address: 0x4802c000,
        registers: Some(PeripheralRegisters {
            kind: "mce",
            version: "n6",
            block: "MCE",
            ir: &mce::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Clock("HCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "MCE3EN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "MCE3LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "MCE3",
        }],
        afio: None,
    },
    Peripheral {
        name: "MCE4",
        address: 0x4802e000,
        registers: Some(PeripheralRegisters {
            kind: "mce",
            version: "n6",
            block: "MCE",
            ir: &mce::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Clock("HCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "MCE4EN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "MCE4LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "MCE4",
        }],
        afio: None,
    },
    Peripheral {
        name: "MDF1",
        address: 0x42025000,
        registers: Some(PeripheralRegisters {
            kind: "mdf",
            version: "u5",
            block: "MDF",
            ir: &mdf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR5"),
                field: Some("MDF1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "MDF1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "MDF1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "MDF1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB0",
                signal: "SDI2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "SDI1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "CKI1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CCK1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "SDI1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "CKI1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "SDI1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "CKI3",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "SDI3",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "SDI1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "SDI4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "CKI5",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "SDI5",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "CCK0",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "CKI2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "CKI0",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "SDI0",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE9",
                signal: "CKI4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "SDI3",
                af: Some(4),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "FLT0",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(132),
            },
            PeripheralDmaChannel {
                signal: "FLT0",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(132),
            },
            PeripheralDmaChannel {
                signal: "FLT1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(133),
            },
            PeripheralDmaChannel {
                signal: "FLT1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(133),
            },
            PeripheralDmaChannel {
                signal: "FLT2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(134),
            },
            PeripheralDmaChannel {
                signal: "FLT2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(134),
            },
            PeripheralDmaChannel {
                signal: "FLT3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(135),
            },
            PeripheralDmaChannel {
                signal: "FLT3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(135),
            },
            PeripheralDmaChannel {
                signal: "FLT4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(136),
            },
            PeripheralDmaChannel {
                signal: "FLT4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(136),
            },
            PeripheralDmaChannel {
                signal: "FLT5",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(137),
            },
            PeripheralDmaChannel {
                signal: "FLT5",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(137),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "FLT0",
                interrupt: "MDF1_FLT0",
            },
            PeripheralInterrupt {
                signal: "FLT1",
                interrupt: "MDF1_FLT1",
            },
            PeripheralInterrupt {
                signal: "FLT2",
                interrupt: "MDF1_FLT2",
            },
            PeripheralInterrupt {
                signal: "FLT3",
                interrupt: "MDF1_FLT3",
            },
            PeripheralInterrupt {
                signal: "FLT4",
                interrupt: "MDF1_FLT4",
            },
            PeripheralInterrupt {
                signal: "FLT5",
                interrupt: "MDF1_FLT5",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "MDIOS",
        address: 0x40009400,
        registers: Some(PeripheralRegisters {
            kind: "mdios",
            version: "v1",
            block: "MDIOS",
            ir: &mdios::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1HENR",
                field: "MDIOSEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1HRSTR",
                field: "MDIOSRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1HLPENR",
                field: "MDIOSLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA10",
                signal: "MDIO",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "MDIO",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "MDC",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "MDC",
                af: Some(10),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "GLOBAL",
                interrupt: "MDIOS",
            },
            PeripheralInterrupt {
                signal: "WKUP",
                interrupt: "MDIOS",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "NPU",
        address: 0x480e0000,
        registers: Some(PeripheralRegisters {
            kind: "npu",
            version: "v1",
            block: "NPU",
            ir: &npu::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Clock("HCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "NPUEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "NPURST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "NPULPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "NPU0",
                interrupt: "NPU0",
            },
            PeripheralInterrupt {
                signal: "NPU1",
                interrupt: "NPU1",
            },
            PeripheralInterrupt {
                signal: "NPU2",
                interrupt: "NPU2",
            },
            PeripheralInterrupt {
                signal: "NPU3",
                interrupt: "NPU3",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "OTG1PHYCTL",
        address: 0x4803fc00,
        registers: Some(PeripheralRegisters {
            kind: "usbphyc",
            version: "n6",
            block: "USBPHYC",
            ir: &usbphyc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR6"),
                field: Some("OTGPHY1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "OTGPHY1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "OTGPHY1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "OTGPHY1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "OTG2PHYCTL",
        address: 0x480c0000,
        registers: Some(PeripheralRegisters {
            kind: "usbphyc",
            version: "n6",
            block: "USBPHYC",
            ir: &usbphyc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR6"),
                field: Some("OTGPHY2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "OTGPHY2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "OTGPHY2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "OTGPHY2LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "PKA",
        address: 0x44022000,
        registers: Some(PeripheralRegisters {
            kind: "pka",
            version: "v1a",
            block: "PKA",
            ir: &pka::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "PKAEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB3RSTR",
                field: "PKARST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "PKALPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "PKA",
        }],
        afio: None,
    },
    Peripheral {
        name: "PSSI",
        address: 0x48026400,
        registers: Some(PeripheralRegisters {
            kind: "pssi",
            version: "v2",
            block: "PSSI",
            ir: &pssi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR7"),
                field: Some("PSSISEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "PSSIEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "PSSIRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "PSSILPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA1",
                signal: "D0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "D1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "D3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "D8",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "PDCK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "D0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "D4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "D10",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "RDY",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "D10",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "D6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "D7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "RDY",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "D3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "DE",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "D7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "D14",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "D4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "D9",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "D13",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "D1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "D1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "D3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "DE",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "D15",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "D12",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "D13",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "D14",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "D9",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "PDCK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "D0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "D8",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "D3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "D5",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "D5",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "D1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "RDY",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "D4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "D9",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "D7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "D15",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "D15",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF12",
                signal: "D13",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "D10",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "DE",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "DE",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "D6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "PDCK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "D12",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "D4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "D6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "DE",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "D12",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "D13",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "D11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "D6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN9",
                signal: "D5",
                af: Some(10),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "DCMI_PSSI",
        }],
        afio: None,
    },
    Peripheral {
        name: "PWR",
        address: 0x46024800,
        registers: Some(PeripheralRegisters {
            kind: "pwr",
            version: "n6",
            block: "PWR",
            ir: &pwr::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "PWREN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "PWRRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "PWRLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "WKUP1",
                af: None,
            },
            PeripheralPin {
                pin: "PA10",
                signal: "CSLEEP",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "WKUP2",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CSTOP",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PC13",
                signal: "WKUP3",
                af: None,
            },
            PeripheralPin {
                pin: "PD2",
                signal: "WKUP4",
                af: None,
            },
            PeripheralPin {
                pin: "PG8",
                signal: "PVD_IN",
                af: None,
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RAMCFG",
        address: 0x42023000,
        registers: Some(PeripheralRegisters {
            kind: "ramcfg",
            version: "n6",
            block: "RAMCFG",
            ir: &ramcfg::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "RAMCFGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "RAMCFGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "RAMCFGLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BKP",
                interrupt: "BKP_ECC",
            },
            PeripheralInterrupt {
                signal: "ECC",
                interrupt: "BKP_ECC",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "RCC",
        address: 0x46028000,
        registers: Some(PeripheralRegisters {
            kind: "rcc",
            version: "n6",
            block: "RCC",
            ir: &rcc::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[
            PeripheralPin {
                pin: "PA8",
                signal: "MCO_1",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PC14",
                signal: "OSC32_IN",
                af: None,
            },
            PeripheralPin {
                pin: "PC15",
                signal: "OSC32_OUT",
                af: None,
            },
            PeripheralPin {
                pin: "PC9",
                signal: "MCO_2",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PH0",
                signal: "OSC_IN",
                af: None,
            },
            PeripheralPin {
                pin: "PH1",
                signal: "OSC_OUT",
                af: None,
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "CRS",
                interrupt: "RCC_S",
            },
            PeripheralInterrupt {
                signal: "GLOBAL",
                interrupt: "RCC",
            },
            PeripheralInterrupt {
                signal: "RCC",
                interrupt: "RCC_S",
            },
            PeripheralInterrupt {
                signal: "WAKEUP",
                interrupt: "RCC_S",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "RIFSC",
        address: 0x44024000,
        registers: Some(PeripheralRegisters {
            kind: "rifsc",
            version: "n6",
            block: "RIFSC",
            ir: &rifsc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RIFSCEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RIFSCLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "IAC",
        }],
        afio: None,
    },
    Peripheral {
        name: "RISAF1",
        address: 0x44026000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF11",
        address: 0x44030000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF12",
        address: 0x44031000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF13",
        address: 0x44032000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF14",
        address: 0x44033000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF15",
        address: 0x44034000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF2",
        address: 0x44027000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF21",
        address: 0x44035000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF22",
        address: 0x44036000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF23",
        address: 0x44037000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF3",
        address: 0x44028000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF4",
        address: 0x44029000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF5",
        address: 0x4402a000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF6",
        address: 0x4402b000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF7",
        address: 0x4402c000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF8",
        address: 0x4402d000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RISAF9",
        address: 0x4402e000,
        registers: Some(PeripheralRegisters {
            kind: "risaf",
            version: "n6",
            block: "RISAF",
            ir: &risaf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RISAFEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RISAFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RNG",
        address: 0x44020000,
        registers: Some(PeripheralRegisters {
            kind: "rng",
            version: "v3",
            block: "RNG",
            ir: &rng::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "RNGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB3RSTR",
                field: "RNGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "RNGLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "RNG",
        }],
        afio: None,
    },
    Peripheral {
        name: "RTC",
        address: 0x46004000,
        registers: Some(PeripheralRegisters {
            kind: "rtc",
            version: "v3_u5",
            block: "RTC",
            ir: &rtc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR7"),
                field: Some("RTCSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4LENR",
                field: "RTCAPBEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4LRSTR",
                field: "RTCRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LLPENR",
                field: "RTCAPBLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB2",
                signal: "OUT2",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PC13",
                signal: "OUT1",
                af: None,
            },
            PeripheralPin {
                pin: "PC13",
                signal: "TS",
                af: None,
            },
            PeripheralPin {
                pin: "PG8",
                signal: "REFIN",
                af: Some(0),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ALARM",
                interrupt: "RTC_S",
            },
            PeripheralInterrupt {
                signal: "SSRU",
                interrupt: "RTC_S",
            },
            PeripheralInterrupt {
                signal: "STAMP",
                interrupt: "RTC_S",
            },
            PeripheralInterrupt {
                signal: "TAMP",
                interrupt: "RTC_S",
            },
            PeripheralInterrupt {
                signal: "TIMESTAMP",
                interrupt: "RTC_S",
            },
            PeripheralInterrupt {
                signal: "WKUP",
                interrupt: "RTC_S",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "SAES",
        address: 0x44021000,
        registers: Some(PeripheralRegisters {
            kind: "saes",
            version: "n6",
            block: "SAES",
            ir: &saes::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Clock("HCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "SAESEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB3RSTR",
                field: "SAESRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "SAESLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "OUT",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(11),
            },
            PeripheralDmaChannel {
                signal: "OUT",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(11),
            },
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(12),
            },
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(12),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "SAES",
        }],
        afio: None,
    },
    Peripheral {
        name: "SAI1",
        address: 0x42005800,
        registers: Some(PeripheralRegisters {
            kind: "sai",
            version: "v4_2pdm",
            block: "SAI",
            ir: &sai::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR7"),
                field: Some("SAI1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "SAI1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "SAI1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "SAI1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA3",
                signal: "SD_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "D2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "FS_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "D1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "SD_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CK2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "SCK_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "D1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "SD_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "D1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "SCK_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "D3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "D1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "SD_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "CK1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "MCLK_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "SD_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "D3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "SCK_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "MCLK_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "FS_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "MCLK_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "SCK_B",
                af: Some(6),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "A",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(91),
            },
            PeripheralDmaChannel {
                signal: "A",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(91),
            },
            PeripheralDmaChannel {
                signal: "B",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(92),
            },
            PeripheralDmaChannel {
                signal: "B",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(92),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "A",
                interrupt: "SAI1_A",
            },
            PeripheralInterrupt {
                signal: "B",
                interrupt: "SAI1_B",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "SAI2",
        address: 0x42005c00,
        registers: Some(PeripheralRegisters {
            kind: "sai",
            version: "v4_2pdm",
            block: "SAI",
            ir: &sai::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR7"),
                field: Some("SAI2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "SAI2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "SAI2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "SAI2LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "SD_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "MCLK_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "FS_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "SCK_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "FS_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "MCLK_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "FS_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "SD_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "FS_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "SCK_A",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "MCLK_A",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "SD_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "SCK_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "FS_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "MCLK_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "SD_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "SD_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "SD_A",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "FS_A",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "MCLK_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PQ2",
                signal: "SCK_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PQ5",
                signal: "FS_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PQ6",
                signal: "SD_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PQ7",
                signal: "MCLK_B",
                af: Some(10),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "A",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(93),
            },
            PeripheralDmaChannel {
                signal: "A",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(93),
            },
            PeripheralDmaChannel {
                signal: "B",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(94),
            },
            PeripheralDmaChannel {
                signal: "B",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(94),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "A",
                interrupt: "SAI2_A",
            },
            PeripheralInterrupt {
                signal: "B",
                interrupt: "SAI2_B",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "SDMMC1",
        address: 0x48027000,
        registers: Some(PeripheralRegisters {
            kind: "sdmmc",
            version: "v3",
            block: "SDMMC",
            ir: &sdmmc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR8"),
                field: Some("SDMMC1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "SDMMC1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "SDMMC1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "SDMMC1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PC1",
                signal: "CDIR",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "D5",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "D2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "D3",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "CK",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "D0DIR",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "D6",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "D123DIR",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "D7",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "D0",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "D1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "D0",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "D0",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "CMD",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "CKIN",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "D4",
                af: Some(10),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "SDMMC1",
        }],
        afio: None,
    },
    Peripheral {
        name: "SDMMC2",
        address: 0x48026800,
        registers: Some(PeripheralRegisters {
            kind: "sdmmc",
            version: "v3",
            block: "SDMMC",
            ir: &sdmmc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR8"),
                field: Some("SDMMC2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "SDMMC2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "SDMMC2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "SDMMC2LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "CMD",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "D6",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "D3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "D0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "D2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "D2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "D5",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "CK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "CMD",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "D0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "D1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "D6",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "D7",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "CK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "D7",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "D3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "D1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "D4",
                af: Some(11),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "SDMMC2",
        }],
        afio: None,
    },
    Peripheral {
        name: "SPDIFRX1",
        address: 0x40004000,
        registers: Some(PeripheralRegisters {
            kind: "spdifrx",
            version: "h7",
            block: "SPDIFRX",
            ir: &spdifrx::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR9"),
                field: Some("SPDIFRX1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "SPDIFRX1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "SPDIFRX1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "SPDIFRX1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB15",
                signal: "IN2",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "IN3",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "IN0",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "IN0",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "IN2",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "IN3",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "IN1",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "IN1",
                af: Some(8),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CS",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(129),
            },
            PeripheralDmaChannel {
                signal: "CS",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(129),
            },
            PeripheralDmaChannel {
                signal: "DT",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(130),
            },
            PeripheralDmaChannel {
                signal: "DT",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(130),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "SPI1",
        address: 0x42003000,
        registers: Some(PeripheralRegisters {
            kind: "spi",
            version: "v5_i2s",
            block: "SPI",
            ir: &spi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR9"),
                field: Some("SPI1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "SPI1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "SPI1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "SPI1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA15",
                signal: "I2S_WS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "I2S_CK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "I2S_SDI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "I2S_SDO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "I2S_SDI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "I2S_SDO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "I2S_SDI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "I2S_CK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "I2S_CK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "I2S_SDO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "I2S_WS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "I2S_MCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "I2S_WS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "RDY",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "I2S_CK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "RDY",
                af: Some(10),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(79),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(79),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(80),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(80),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "SPI1",
        }],
        afio: None,
    },
    Peripheral {
        name: "SPI2",
        address: 0x40003800,
        registers: Some(PeripheralRegisters {
            kind: "spi",
            version: "v5_i2s",
            block: "SPI",
            ir: &spi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR9"),
                field: Some("SPI2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "SPI2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "SPI2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "SPI2LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA11",
                signal: "I2S_WS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "I2S_CK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "I2S_CK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "I2S_CK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "I2S_WS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "I2S_WS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "I2S_WS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "I2S_SDI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "I2S_MCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "I2S_SDI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "I2S_SDO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "I2S_SDI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "I2S_SDO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "I2S_CK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "I2S_CK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "I2S_SDO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PP8",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PP9",
                signal: "MOSI",
                af: Some(5),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(81),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(81),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(82),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(82),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "SPI2",
        }],
        afio: None,
    },
    Peripheral {
        name: "SPI3",
        address: 0x40003c00,
        registers: Some(PeripheralRegisters {
            kind: "spi",
            version: "v5_i2s",
            block: "SPI",
            ir: &spi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR9"),
                field: Some("SPI3SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "SPI3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "SPI3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "SPI3LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA15",
                signal: "I2S_WS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "I2S_SDO",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "MOSI",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "I2S_SDI",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "MISO",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "I2S_SDO",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "MOSI",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "I2S_CK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "SCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "I2S_CK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "SCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "I2S_SDI",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "MISO",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "I2S_SDO",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "MOSI",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "I2S_SDO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "I2S_MCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "I2S_WS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "I2S_WS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "NSS",
                af: Some(6),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(83),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(83),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(84),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(84),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "SPI3",
        }],
        afio: None,
    },
    Peripheral {
        name: "SPI4",
        address: 0x42003400,
        registers: Some(PeripheralRegisters {
            kind: "spi",
            version: "v5_i2s",
            block: "SPI",
            ir: &spi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR9"),
                field: Some("SPI4SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "SPI4EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "SPI4RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "SPI4LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB0",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "RDY",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "RDY",
                af: Some(6),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(85),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(85),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(86),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(86),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "SPI4",
        }],
        afio: None,
    },
    Peripheral {
        name: "SPI5",
        address: 0x42005000,
        registers: Some(PeripheralRegisters {
            kind: "spi",
            version: "v5_i2s",
            block: "SPI",
            ir: &spi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR9"),
                field: Some("SPI5SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "SPI5EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "SPI5RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "SPI5LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA3",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF12",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "RDY",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH5",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH6",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH7",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH8",
                signal: "MISO",
                af: Some(5),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(87),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(87),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(88),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(88),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "SPI5",
        }],
        afio: None,
    },
    Peripheral {
        name: "SPI6",
        address: 0x46001400,
        registers: Some(PeripheralRegisters {
            kind: "spi",
            version: "v5_i2s",
            block: "SPI",
            ir: &spi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR9"),
                field: Some("SPI6SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4LENR",
                field: "SPI6EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4LRSTR",
                field: "SPI6RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LLPENR",
                field: "SPI6LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "I2S_WS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA0",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "I2S_WS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "I2S_CK",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "SCK",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "I2S_SDI",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "MISO",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "I2S_SDO",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "MOSI",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "I2S_CK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "I2S_WS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "I2S_SDI",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "MISO",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "I2S_SDO",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "MOSI",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "I2S_CK",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "SCK",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "I2S_CK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "I2S_SDI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "I2S_WS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "NSS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "I2S_MCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "I2S_SDO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "MOSI",
                af: Some(5),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(89),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(89),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(90),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(90),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "SPI6",
        }],
        afio: None,
    },
    Peripheral {
        name: "SYSCFG",
        address: 0x46008000,
        registers: Some(PeripheralRegisters {
            kind: "syscfg",
            version: "n6",
            block: "SYSCFG",
            ir: &syscfg::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4HENR",
                field: "SYSCFGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4HRSTR",
                field: "SYSCFGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4HLPENR",
                field: "SYSCFGLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "TAMP",
        address: 0x46004400,
        registers: Some(PeripheralRegisters {
            kind: "tamp",
            version: "n6",
            block: "TAMP",
            ir: &tamp::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[
            PeripheralPin {
                pin: "PC13",
                signal: "IN1",
                af: None,
            },
            PeripheralPin {
                pin: "PC13",
                signal: "OUT2",
                af: None,
            },
            PeripheralPin {
                pin: "PD4",
                signal: "IN7",
                af: None,
            },
            PeripheralPin {
                pin: "PD4",
                signal: "OUT8",
                af: None,
            },
            PeripheralPin {
                pin: "PD8",
                signal: "IN3",
                af: None,
            },
            PeripheralPin {
                pin: "PD8",
                signal: "OUT4",
                af: None,
            },
            PeripheralPin {
                pin: "PD9",
                signal: "IN5",
                af: None,
            },
            PeripheralPin {
                pin: "PD9",
                signal: "OUT6",
                af: None,
            },
            PeripheralPin {
                pin: "PE0",
                signal: "IN6",
                af: None,
            },
            PeripheralPin {
                pin: "PE0",
                signal: "OUT5",
                af: None,
            },
            PeripheralPin {
                pin: "PH4",
                signal: "IN4",
                af: None,
            },
            PeripheralPin {
                pin: "PH4",
                signal: "OUT3",
                af: None,
            },
            PeripheralPin {
                pin: "PQ7",
                signal: "IN2",
                af: None,
            },
            PeripheralPin {
                pin: "PQ7",
                signal: "OUT1",
                af: None,
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "TAMP",
        }],
        afio: None,
    },
    Peripheral {
        name: "TIM1",
        address: 0x42000000,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_ADV",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Clock("PCLK2_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "TIM1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "TIM1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "TIM1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA10",
                signal: "CH3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "CH4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "CH4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "CH3N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "CH4N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "BKIN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "CH4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "CH2N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "CH3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "BKIN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "CH4N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "CH2N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "CH3N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "CH3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "CH4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "CH2N",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE9",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "CH3N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "CH3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "CH2N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG0",
                signal: "CH4N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "CH4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG4",
                signal: "BKIN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "CH3N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "ETR",
                af: Some(1),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(14),
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(14),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(15),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(15),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(16),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(16),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(17),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(17),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(18),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(18),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(19),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(19),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(20),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(20),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM1_BRK",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM1_CC",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM1_TRG_COM",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM1_TRG_COM",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM1_UP",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM10",
        address: 0x40003000,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_1CH",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "TIM10EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "TIM10RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "TIM10LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[PeripheralPin {
            pin: "PA5",
            signal: "CH1",
            af: Some(10),
        }],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM10",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM10",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM10",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM10",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM10",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM10",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM10",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM10",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM11",
        address: 0x40003400,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_1CH",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "TIM11EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "TIM11RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "TIM11LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[PeripheralPin {
            pin: "PA8",
            signal: "CH1",
            af: Some(9),
        }],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM11",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM11",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM11",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM11",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM11",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM11",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM11",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM11",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM12",
        address: 0x40001800,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_2CH",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "TIM12EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "TIM12RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "TIM12LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PC4",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG0",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "CH2",
                af: Some(2),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM12",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM12",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM12",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM12",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM12",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM12",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM12",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM12",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM13",
        address: 0x40001c00,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_1CH",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "TIM13EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "TIM13RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "TIM13LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA6",
                signal: "CH1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "CH1",
                af: Some(10),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM13",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM13",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM13",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM13",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM13",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM13",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM13",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM13",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM14",
        address: 0x40002000,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_1CH",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "TIM14EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "TIM14RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "TIM14LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA7",
                signal: "CH1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "CH1",
                af: Some(11),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM14",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM14",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM14",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM14",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM14",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM14",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM14",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM14",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM15",
        address: 0x42004000,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_2CH_CMP",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Clock("PCLK2_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "TIM15EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "TIM15RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "TIM15LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "BKIN",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "CH1N",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "CH1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "CH1N",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CH1",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "CH2",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "CH1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "CH1N",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "CH2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "CH1N",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "BKIN",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "CH2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "BKIN",
                af: Some(4),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(56),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(56),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(57),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(57),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(58),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(58),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(59),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(59),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(60),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(60),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM15",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM15",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM15",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM15",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM15",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM15",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM15",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM15",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM16",
        address: 0x42004400,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_1CH_CMP",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Clock("PCLK2_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "TIM16EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "TIM16RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "TIM16LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA3",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "CH1",
                af: Some(1),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(61),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(61),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(62),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(62),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(63),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(63),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM16",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM16",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM16",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM16",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM16",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM16",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM16",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM16",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM17",
        address: 0x42004800,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_1CH_CMP",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Clock("PCLK2_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "TIM17EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "TIM17RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "TIM17LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB5",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "BKIN",
                af: Some(1),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(64),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(64),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(65),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(65),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(66),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(66),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM17",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM17",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM17",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM17",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM17",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM17",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM17",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM17",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM18",
        address: 0x42003c00,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_BASIC",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Clock("PCLK2_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "TIM18EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "TIM18RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "TIM18LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(67),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(67),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(68),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(68),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(69),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(69),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM18",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM18",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM18",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM18",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM18",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM18",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM18",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM18",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM2",
        address: 0x40000000,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_GP32",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "TIM2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "TIM2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "TIM2LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "CH3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "CH3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "CH4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "CH4",
                af: Some(1),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(21),
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(21),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(22),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(22),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(23),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(23),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(24),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(24),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(25),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(25),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(26),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(26),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM2",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM2",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM2",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM2",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM2",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM2",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM2",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM2",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM3",
        address: 0x40000400,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_GP16",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "TIM3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "TIM3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "TIM3LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA6",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "ETR",
                af: Some(2),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(27),
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(27),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(28),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(28),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(29),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(29),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(30),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(30),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(31),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(31),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(32),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(32),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM3",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM3",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM3",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM3",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM3",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM3",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM3",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM3",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM4",
        address: 0x40000800,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_GP32",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "TIM4EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "TIM4RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "TIM4LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PC1",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "CH3",
                af: Some(2),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(33),
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(33),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(34),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(34),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(35),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(35),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(36),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(36),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(37),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(37),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(38),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(38),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM4",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM4",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM4",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM4",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM4",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM4",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM4",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM4",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM5",
        address: 0x40000c00,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_GP32",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "TIM5EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "TIM5RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "TIM5LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "CH4",
                af: Some(2),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(39),
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(39),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(40),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(40),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(41),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(41),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(42),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(42),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(43),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(43),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(44),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(44),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM5",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM5",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM5",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM5",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM5",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM5",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM5",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM5",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM6",
        address: 0x40001000,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_BASIC",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "TIM6EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "TIM6RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "TIM6LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(45),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(45),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM6",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM6",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM6",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM6",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM6",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM6",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM6",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM6",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM7",
        address: 0x40001400,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_BASIC",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "TIM7EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "TIM7RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "TIM7LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(46),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(46),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM7",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM7",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM7",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM7",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM7",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM7",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM7",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM7",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM8",
        address: 0x42000400,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_ADV",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Clock("PCLK2_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "TIM8EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "TIM8RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "TIM8LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB13",
                signal: "CH3N",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "CH4N",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PQ0",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PQ1",
                signal: "BKIN",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PQ2",
                signal: "BKIN2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PQ3",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PQ4",
                signal: "CH1N",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PQ5",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PQ6",
                signal: "CH2N",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PQ7",
                signal: "CH3",
                af: Some(2),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(47),
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(47),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(48),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(48),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(49),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(49),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(50),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(50),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(51),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(51),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(52),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(52),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(53),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(53),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM8_BRK",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM8_CC",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM8_TRG_COM",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM8_TRG_COM",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM8_UP",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "TIM9",
        address: 0x42004c00,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v2",
            block: "TIM_2CH",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Clock("PCLK2_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "TIM9EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "TIM9RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "TIM9LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "CH1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "CH1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "CH1",
                af: Some(3),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM9",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM9",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM9",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM9",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM9",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM9",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM9",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM9",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "UART4",
        address: 0x40004c00,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "USART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR13"),
                field: Some("UART4SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "UART4EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "UART4RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "UART4LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "DE",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "DE",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "RX",
                af: Some(8),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(113),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(113),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(114),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(114),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "UART4",
        }],
        afio: None,
    },
    Peripheral {
        name: "UART5",
        address: 0x40005000,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "USART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR13"),
                field: Some("UART5SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "UART5EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "UART5RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "UART5LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB12",
                signal: "RX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "RX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "TX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "DE",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "RTS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "CTS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "TX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "TX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "TX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "RX",
                af: Some(11),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(115),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(115),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(116),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(116),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "UART5",
        }],
        afio: None,
    },
    Peripheral {
        name: "UART7",
        address: 0x40007800,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "USART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR13"),
                field: Some("UART7SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "UART7EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "UART7RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "UART7LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA15",
                signal: "TX",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "RX",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "TX",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "RX",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE9",
                signal: "DE",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE9",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "DE",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PH3",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PH4",
                signal: "TX",
                af: Some(8),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(119),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(119),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(120),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(120),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "UART7",
        }],
        afio: None,
    },
    Peripheral {
        name: "UART8",
        address: 0x40007c00,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "USART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR13"),
                field: Some("UART8SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "UART8EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "UART8RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "UART8LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PE0",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "DE",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "CTS",
                af: Some(8),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(121),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(121),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(122),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(122),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "UART8",
        }],
        afio: None,
    },
    Peripheral {
        name: "UART9",
        address: 0x42001800,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "USART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR14"),
                field: Some("UART9SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "UART9EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "UART9RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "UART9LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PD0",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG0",
                signal: "RX",
                af: Some(7),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(123),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(123),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(124),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(124),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "UART9",
        }],
        afio: None,
    },
    Peripheral {
        name: "UCPD1",
        address: 0x4000fc00,
        registers: Some(PeripheralRegisters {
            kind: "ucpd",
            version: "v1",
            block: "UCPD",
            ir: &ucpd::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1HENR",
                field: "UCPD1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1HRSTR",
                field: "UCPD1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1HLPENR",
                field: "UCPD1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PC8",
                signal: "FRSTX1",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "FRSTX2",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "FRSTX1",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "FRSTX1",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "FRSTX2",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "FRSTX2",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "FRSTX1",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "FRSTX2",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "FRSTX1",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "FRSTX1",
                af: Some(6),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(138),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(138),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(139),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(139),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "UCPD1",
        }],
        afio: None,
    },
    Peripheral {
        name: "UID",
        address: 0x46009014,
        registers: Some(PeripheralRegisters {
            kind: "uid",
            version: "v1",
            block: "UID",
            ir: &uid::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "USART1",
        address: 0x42001000,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "USART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR13"),
                field: Some("USART1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "USART1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "USART1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "USART1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA10",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "TX",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF12",
                signal: "RX",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "TX",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "CTS",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "DE",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "RTS",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "RX",
                af: Some(4),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(107),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(107),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(108),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(108),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "USART1",
        }],
        afio: None,
    },
    Peripheral {
        name: "USART10",
        address: 0x42001c00,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "USART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR14"),
                field: Some("USART10SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "USART10EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "USART10RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "USART10LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB13",
                signal: "CTS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "CK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "CK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "RTS",
                af: Some(6),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(125),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(125),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(126),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(126),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "USART10",
        }],
        afio: None,
    },
    Peripheral {
        name: "USART2",
        address: 0x40004400,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "USART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR13"),
                field: Some("USART2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "USART2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "USART2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "USART2LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA0",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "DE",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "NSS",
                af: Some(7),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(109),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(109),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(110),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(110),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "USART2",
        }],
        afio: None,
    },
    Peripheral {
        name: "USART3",
        address: 0x40004800,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "USART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR13"),
                field: Some("USART3SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "USART3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "USART3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "USART3LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB10",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "CK",
                af: Some(3),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(111),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(111),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(112),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(112),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "USART3",
        }],
        afio: None,
    },
    Peripheral {
        name: "USART6",
        address: 0x42001400,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "USART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR13"),
                field: Some("USART6SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "USART6EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "USART6RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "USART6LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA4",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "CK",
                af: Some(7),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(117),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(117),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(118),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(118),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "USART6",
        }],
        afio: None,
    },
    Peripheral {
        name: "USB1_OTG_HS",
        address: 0x48040000,
        registers: Some(PeripheralRegisters {
            kind: "otg",
            version: "v1",
            block: "OTG",
            ir: &otg::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR6"),
                field: Some("OTGPHY1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "OTG1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "OTG1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "OTG1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "EP1_IN",
                interrupt: "USB1_OTG_HS",
            },
            PeripheralInterrupt {
                signal: "EP1_OUT",
                interrupt: "USB1_OTG_HS",
            },
            PeripheralInterrupt {
                signal: "GLOBAL",
                interrupt: "USB1_OTG_HS",
            },
            PeripheralInterrupt {
                signal: "WKUP",
                interrupt: "USB1_OTG_HS",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "USB2_OTG_HS",
        address: 0x48080000,
        registers: Some(PeripheralRegisters {
            kind: "otg",
            version: "v1",
            block: "OTG",
            ir: &otg::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR6"),
                field: Some("OTGPHY2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "OTG2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "OTG2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "OTG2LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "EP1_IN",
                interrupt: "USB2_OTG_HS",
            },
            PeripheralInterrupt {
                signal: "EP1_OUT",
                interrupt: "USB2_OTG_HS",
            },
            PeripheralInterrupt {
                signal: "GLOBAL",
                interrupt: "USB2_OTG_HS",
            },
            PeripheralInterrupt {
                signal: "WKUP",
                interrupt: "USB2_OTG_HS",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "VENC",
        address: 0x48005000,
        registers: Some(PeripheralRegisters {
            kind: "venc",
            version: "v1",
            block: "VENC",
            ir: &venc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK5",
            kernel_clock: Clock("PCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "APB5ENR",
                field: "VENCEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB5RSTR",
                field: "VENCRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB5LPENR",
                field: "VENCLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "VENC",
        }],
        afio: None,
    },
    Peripheral {
        name: "VREFBUF",
        address: 0x46003c00,
        registers: Some(PeripheralRegisters {
            kind: "vrefbuf",
            version: "v2a4",
            block: "VREFBUF",
            ir: &vrefbuf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4LENR",
                field: "VREFBUFEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4LRSTR",
                field: "VREFBUFRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LLPENR",
                field: "VREFBUFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "VREFINTCAL",
        address: 0x460091b8,
        registers: Some(PeripheralRegisters {
            kind: "vrefintcal",
            version: "v1",
            block: "VREFINTCAL",
            ir: &vrefintcal::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "WWDG",
        address: 0x40002c00,
        registers: Some(PeripheralRegisters {
            kind: "wwdg",
            version: "v2",
            block: "WWDG",
            ir: &wwdg::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "WWDGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "WWDGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "WWDGLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "GLOBAL",
                interrupt: "WWDG",
            },
            PeripheralInterrupt {
                signal: "RST",
                interrupt: "WWDG",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "XSPI1",
        address: 0x48025000,
        registers: Some(PeripheralRegisters {
            kind: "xspi",
            version: "v1",
            block: "XSPI",
            ir: &xspi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR6"),
                field: Some("XSPI1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "XSPI1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "XSPI1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "XSPI1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "XSPI1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(2),
            },
            PeripheralDmaChannel {
                signal: "XSPI1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(2),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "XSPI1",
        }],
        afio: None,
    },
    Peripheral {
        name: "XSPI2",
        address: 0x4802a000,
        registers: Some(PeripheralRegisters {
            kind: "xspi",
            version: "v1",
            block: "XSPI",
            ir: &xspi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR6"),
                field: Some("XSPI2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "XSPI2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "XSPI2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "XSPI2LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "XSPI2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(3),
            },
            PeripheralDmaChannel {
                signal: "XSPI2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(3),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "XSPI2",
        }],
        afio: None,
    },
    Peripheral {
        name: "XSPI3",
        address: 0x4802d000,
        registers: Some(PeripheralRegisters {
            kind: "xspi",
            version: "v1",
            block: "XSPI",
            ir: &xspi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR6"),
                field: Some("XSPI3SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "XSPI3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "XSPI3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "XSPI3LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "XSPI3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(4),
            },
            PeripheralDmaChannel {
                signal: "XSPI3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: Some(4),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "XSPI3",
        }],
        afio: None,
    },
    Peripheral {
        name: "XSPIM",
        address: 0x4802b400,
        registers: Some(PeripheralRegisters {
            kind: "xspim",
            version: "v1",
            block: "XSPIM",
            ir: &xspim::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Clock("HCLK5"),
            enable: Some(PeripheralRccRegister {
                register: "AHB5ENR",
                field: "XSPIMEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB5RSTR",
                field: "XSPIMRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB5LPENR",
                field: "XSPIMLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PN0",
                signal: "P2_DQS0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN1",
                signal: "P2_NCS1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN10",
                signal: "P2_IO6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN11",
                signal: "P2_IO7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN12",
                signal: "P2_NCS2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN2",
                signal: "P2_IO0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN3",
                signal: "P2_IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN4",
                signal: "P2_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN5",
                signal: "P2_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN6",
                signal: "P2_CLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN7",
                signal: "P2_NCLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN8",
                signal: "P2_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PN9",
                signal: "P2_IO5",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PO0",
                signal: "P1_NCS1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PO1",
                signal: "P1_NCS2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PO2",
                signal: "P1_DQS0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PO3",
                signal: "P1_DQS1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PO4",
                signal: "P1_CLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PO5",
                signal: "P1_NCLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP0",
                signal: "P1_IO0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP1",
                signal: "P1_IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP10",
                signal: "P1_IO10",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP11",
                signal: "P1_IO11",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP12",
                signal: "P1_IO12",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP13",
                signal: "P1_IO13",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP14",
                signal: "P1_IO14",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP15",
                signal: "P1_IO15",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP2",
                signal: "P1_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP3",
                signal: "P1_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP4",
                signal: "P1_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP5",
                signal: "P1_IO5",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP6",
                signal: "P1_IO6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP7",
                signal: "P1_IO7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP8",
                signal: "P1_IO8",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PP9",
                signal: "P1_IO9",
                af: Some(9),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
];
pub(crate) static INTERRUPTS: &[Interrupt] = &[
    Interrupt {
        name: "PVD_PVM",
        number: 0,
    },
    Interrupt { name: "DTS", number: 2 },
    Interrupt { name: "RCC", number: 3 },
    Interrupt {
        name: "LOCKUP",
        number: 4,
    },
    Interrupt {
        name: "CACHE_ECC",
        number: 5,
    },
    Interrupt {
        name: "TCM_ECC",
        number: 6,
    },
    Interrupt {
        name: "BKP_ECC",
        number: 7,
    },
    Interrupt { name: "FPU", number: 8 },
    Interrupt {
        name: "RTC_S",
        number: 10,
    },
    Interrupt {
        name: "TAMP",
        number: 11,
    },
    Interrupt {
        name: "RIFSC_TAMPER",
        number: 12,
    },
    Interrupt {
        name: "IAC",
        number: 13,
    },
    Interrupt {
        name: "RCC_S",
        number: 14,
    },
    Interrupt {
        name: "RTC",
        number: 16,
    },
    Interrupt {
        name: "IWDG",
        number: 18,
    },
    Interrupt {
        name: "WWDG",
        number: 19,
    },
    Interrupt {
        name: "EXTI0",
        number: 20,
    },
    Interrupt {
        name: "EXTI1",
        number: 21,
    },
    Interrupt {
        name: "EXTI2",
        number: 22,
    },
    Interrupt {
        name: "EXTI3",
        number: 23,
    },
    Interrupt {
        name: "EXTI4",
        number: 24,
    },
    Interrupt {
        name: "EXTI5",
        number: 25,
    },
    Interrupt {
        name: "EXTI6",
        number: 26,
    },
    Interrupt {
        name: "EXTI7",
        number: 27,
    },
    Interrupt {
        name: "EXTI8",
        number: 28,
    },
    Interrupt {
        name: "EXTI9",
        number: 29,
    },
    Interrupt {
        name: "EXTI10",
        number: 30,
    },
    Interrupt {
        name: "EXTI11",
        number: 31,
    },
    Interrupt {
        name: "EXTI12",
        number: 32,
    },
    Interrupt {
        name: "EXTI13",
        number: 33,
    },
    Interrupt {
        name: "EXTI14",
        number: 34,
    },
    Interrupt {
        name: "EXTI15",
        number: 35,
    },
    Interrupt {
        name: "SAES",
        number: 36,
    },
    Interrupt {
        name: "CRYP",
        number: 37,
    },
    Interrupt {
        name: "PKA",
        number: 38,
    },
    Interrupt {
        name: "HASH",
        number: 39,
    },
    Interrupt {
        name: "RNG",
        number: 40,
    },
    Interrupt {
        name: "MCE1",
        number: 42,
    },
    Interrupt {
        name: "MCE2",
        number: 43,
    },
    Interrupt {
        name: "MCE3",
        number: 44,
    },
    Interrupt {
        name: "MCE4",
        number: 45,
    },
    Interrupt {
        name: "ADC1_2",
        number: 46,
    },
    Interrupt {
        name: "CSI",
        number: 47,
    },
    Interrupt {
        name: "DCMIPP",
        number: 48,
    },
    Interrupt {
        name: "PAHB_ERR",
        number: 52,
    },
    Interrupt {
        name: "NPU0",
        number: 53,
    },
    Interrupt {
        name: "NPU1",
        number: 54,
    },
    Interrupt {
        name: "NPU2",
        number: 55,
    },
    Interrupt {
        name: "NPU3",
        number: 56,
    },
    Interrupt {
        name: "CACHEAXI",
        number: 57,
    },
    Interrupt {
        name: "LTDC_LO",
        number: 58,
    },
    Interrupt {
        name: "LTDC_LO_ERR",
        number: 59,
    },
    Interrupt {
        name: "DMA2D",
        number: 60,
    },
    Interrupt {
        name: "JPEG",
        number: 61,
    },
    Interrupt {
        name: "VENC",
        number: 62,
    },
    Interrupt {
        name: "GFXMMU",
        number: 63,
    },
    Interrupt {
        name: "GFXTIM",
        number: 64,
    },
    Interrupt {
        name: "GPU2D",
        number: 65,
    },
    Interrupt {
        name: "GPU2D_ER",
        number: 66,
    },
    Interrupt {
        name: "ICACHE",
        number: 67,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL0",
        number: 68,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL1",
        number: 69,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL2",
        number: 70,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL3",
        number: 71,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL4",
        number: 72,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL5",
        number: 73,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL6",
        number: 74,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL7",
        number: 75,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL8",
        number: 76,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL9",
        number: 77,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL10",
        number: 78,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL11",
        number: 79,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL12",
        number: 80,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL13",
        number: 81,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL14",
        number: 82,
    },
    Interrupt {
        name: "HPDMA1_CHANNEL15",
        number: 83,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL0",
        number: 84,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL1",
        number: 85,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL2",
        number: 86,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL3",
        number: 87,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL4",
        number: 88,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL5",
        number: 89,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL6",
        number: 90,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL7",
        number: 91,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL8",
        number: 92,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL9",
        number: 93,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL10",
        number: 94,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL11",
        number: 95,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL12",
        number: 96,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL13",
        number: 97,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL14",
        number: 98,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL15",
        number: 99,
    },
    Interrupt {
        name: "I2C1_EV",
        number: 100,
    },
    Interrupt {
        name: "I2C1_ER",
        number: 101,
    },
    Interrupt {
        name: "I2C2_EV",
        number: 102,
    },
    Interrupt {
        name: "I2C2_ER",
        number: 103,
    },
    Interrupt {
        name: "I2C3_EV",
        number: 104,
    },
    Interrupt {
        name: "I2C3_ER",
        number: 105,
    },
    Interrupt {
        name: "I2C4_EV",
        number: 106,
    },
    Interrupt {
        name: "I2C4_ER",
        number: 107,
    },
    Interrupt {
        name: "I3C1_EV",
        number: 108,
    },
    Interrupt {
        name: "I3C1_ER",
        number: 109,
    },
    Interrupt {
        name: "I3C2_EV",
        number: 110,
    },
    Interrupt {
        name: "I3C2_ER",
        number: 111,
    },
    Interrupt {
        name: "TIM1_BRK",
        number: 112,
    },
    Interrupt {
        name: "TIM1_UP",
        number: 113,
    },
    Interrupt {
        name: "TIM1_TRG_COM",
        number: 114,
    },
    Interrupt {
        name: "TIM1_CC",
        number: 115,
    },
    Interrupt {
        name: "TIM2",
        number: 116,
    },
    Interrupt {
        name: "TIM3",
        number: 117,
    },
    Interrupt {
        name: "TIM4",
        number: 118,
    },
    Interrupt {
        name: "TIM5",
        number: 119,
    },
    Interrupt {
        name: "TIM6",
        number: 120,
    },
    Interrupt {
        name: "TIM7",
        number: 121,
    },
    Interrupt {
        name: "TIM8_BRK",
        number: 122,
    },
    Interrupt {
        name: "TIM8_UP",
        number: 123,
    },
    Interrupt {
        name: "TIM8_TRG_COM",
        number: 124,
    },
    Interrupt {
        name: "TIM8_CC",
        number: 125,
    },
    Interrupt {
        name: "TIM9",
        number: 126,
    },
    Interrupt {
        name: "TIM10",
        number: 127,
    },
    Interrupt {
        name: "TIM11",
        number: 128,
    },
    Interrupt {
        name: "TIM12",
        number: 129,
    },
    Interrupt {
        name: "TIM13",
        number: 130,
    },
    Interrupt {
        name: "TIM14",
        number: 131,
    },
    Interrupt {
        name: "TIM15",
        number: 132,
    },
    Interrupt {
        name: "TIM16",
        number: 133,
    },
    Interrupt {
        name: "TIM17",
        number: 134,
    },
    Interrupt {
        name: "TIM18",
        number: 135,
    },
    Interrupt {
        name: "LPTIM1",
        number: 136,
    },
    Interrupt {
        name: "LPTIM2",
        number: 137,
    },
    Interrupt {
        name: "LPTIM3",
        number: 138,
    },
    Interrupt {
        name: "LPTIM4",
        number: 139,
    },
    Interrupt {
        name: "LPTIM5",
        number: 140,
    },
    Interrupt {
        name: "ADF1_FLT0",
        number: 141,
    },
    Interrupt {
        name: "MDF1_FLT0",
        number: 142,
    },
    Interrupt {
        name: "MDF1_FLT1",
        number: 143,
    },
    Interrupt {
        name: "MDF1_FLT2",
        number: 144,
    },
    Interrupt {
        name: "MDF1_FLT3",
        number: 145,
    },
    Interrupt {
        name: "MDF1_FLT4",
        number: 146,
    },
    Interrupt {
        name: "MDF1_FLT5",
        number: 147,
    },
    Interrupt {
        name: "SAI1_A",
        number: 148,
    },
    Interrupt {
        name: "SAI1_B",
        number: 149,
    },
    Interrupt {
        name: "SAI2_A",
        number: 150,
    },
    Interrupt {
        name: "SAI2_B",
        number: 151,
    },
    Interrupt {
        name: "SPDIFRX1",
        number: 152,
    },
    Interrupt {
        name: "SPI1",
        number: 153,
    },
    Interrupt {
        name: "SPI2",
        number: 154,
    },
    Interrupt {
        name: "SPI3",
        number: 155,
    },
    Interrupt {
        name: "SPI4",
        number: 156,
    },
    Interrupt {
        name: "SPI5",
        number: 157,
    },
    Interrupt {
        name: "SPI6",
        number: 158,
    },
    Interrupt {
        name: "USART1",
        number: 159,
    },
    Interrupt {
        name: "USART2",
        number: 160,
    },
    Interrupt {
        name: "USART3",
        number: 161,
    },
    Interrupt {
        name: "UART4",
        number: 162,
    },
    Interrupt {
        name: "UART5",
        number: 163,
    },
    Interrupt {
        name: "USART6",
        number: 164,
    },
    Interrupt {
        name: "UART7",
        number: 165,
    },
    Interrupt {
        name: "UART8",
        number: 166,
    },
    Interrupt {
        name: "UART9",
        number: 167,
    },
    Interrupt {
        name: "USART10",
        number: 168,
    },
    Interrupt {
        name: "LPUART1",
        number: 169,
    },
    Interrupt {
        name: "XSPI1",
        number: 170,
    },
    Interrupt {
        name: "XSPI2",
        number: 171,
    },
    Interrupt {
        name: "XSPI3",
        number: 172,
    },
    Interrupt {
        name: "FMC",
        number: 173,
    },
    Interrupt {
        name: "SDMMC1",
        number: 174,
    },
    Interrupt {
        name: "SDMMC2",
        number: 175,
    },
    Interrupt {
        name: "UCPD1",
        number: 176,
    },
    Interrupt {
        name: "USB1_OTG_HS",
        number: 177,
    },
    Interrupt {
        name: "USB2_OTG_HS",
        number: 178,
    },
    Interrupt {
        name: "ETH1",
        number: 179,
    },
    Interrupt {
        name: "FDCAN1_IT0",
        number: 180,
    },
    Interrupt {
        name: "FDCAN1_IT1",
        number: 181,
    },
    Interrupt {
        name: "FDCAN2_IT0",
        number: 182,
    },
    Interrupt {
        name: "FDCAN2_IT1",
        number: 183,
    },
    Interrupt {
        name: "FDCAN3_IT0",
        number: 184,
    },
    Interrupt {
        name: "FDCAN3_IT1",
        number: 185,
    },
    Interrupt {
        name: "FDCAN_CU",
        number: 186,
    },
    Interrupt {
        name: "MDIOS",
        number: 187,
    },
    Interrupt {
        name: "DCMI_PSSI",
        number: 188,
    },
    Interrupt {
        name: "WAKEUP_PIN",
        number: 189,
    },
    Interrupt {
        name: "CTI_INT0",
        number: 190,
    },
    Interrupt {
        name: "CTI_INT1",
        number: 191,
    },
    Interrupt {
        name: "LTDC_UP",
        number: 193,
    },
    Interrupt {
        name: "LTDC_UP_ERR",
        number: 194,
    },
];
pub(crate) static DMA_CHANNELS: &[DmaChannel] = &[
    DmaChannel {
        name: "GPDMA1_CH0",
        dma: "GPDMA1",
        channel: 0,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA1_CH1",
        dma: "GPDMA1",
        channel: 1,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA1_CH2",
        dma: "GPDMA1",
        channel: 2,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA1_CH3",
        dma: "GPDMA1",
        channel: 3,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA1_CH4",
        dma: "GPDMA1",
        channel: 4,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA1_CH5",
        dma: "GPDMA1",
        channel: 5,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA1_CH6",
        dma: "GPDMA1",
        channel: 6,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA1_CH7",
        dma: "GPDMA1",
        channel: 7,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA1_CH8",
        dma: "GPDMA1",
        channel: 8,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA1_CH9",
        dma: "GPDMA1",
        channel: 9,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA1_CH10",
        dma: "GPDMA1",
        channel: 10,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA1_CH11",
        dma: "GPDMA1",
        channel: 11,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA1_CH12",
        dma: "GPDMA1",
        channel: 12,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(true),
    },
    DmaChannel {
        name: "GPDMA1_CH13",
        dma: "GPDMA1",
        channel: 13,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(true),
    },
    DmaChannel {
        name: "GPDMA1_CH14",
        dma: "GPDMA1",
        channel: 14,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(true),
    },
    DmaChannel {
        name: "GPDMA1_CH15",
        dma: "GPDMA1",
        channel: 15,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(true),
    },
    DmaChannel {
        name: "HPDMA1_CH0",
        dma: "HPDMA1",
        channel: 0,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "HPDMA1_CH1",
        dma: "HPDMA1",
        channel: 1,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "HPDMA1_CH2",
        dma: "HPDMA1",
        channel: 2,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "HPDMA1_CH3",
        dma: "HPDMA1",
        channel: 3,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "HPDMA1_CH4",
        dma: "HPDMA1",
        channel: 4,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "HPDMA1_CH5",
        dma: "HPDMA1",
        channel: 5,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "HPDMA1_CH6",
        dma: "HPDMA1",
        channel: 6,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "HPDMA1_CH7",
        dma: "HPDMA1",
        channel: 7,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "HPDMA1_CH8",
        dma: "HPDMA1",
        channel: 8,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "HPDMA1_CH9",
        dma: "HPDMA1",
        channel: 9,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "HPDMA1_CH10",
        dma: "HPDMA1",
        channel: 10,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "HPDMA1_CH11",
        dma: "HPDMA1",
        channel: 11,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "HPDMA1_CH12",
        dma: "HPDMA1",
        channel: 12,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(true),
    },
    DmaChannel {
        name: "HPDMA1_CH13",
        dma: "HPDMA1",
        channel: 13,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(true),
    },
    DmaChannel {
        name: "HPDMA1_CH14",
        dma: "HPDMA1",
        channel: 14,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(true),
    },
    DmaChannel {
        name: "HPDMA1_CH15",
        dma: "HPDMA1",
        channel: 15,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(true),
    },
];
pub(crate) static PINS: &[Pin] = &[
    Pin { name: "PA0" },
    Pin { name: "PA1" },
    Pin { name: "PA2" },
    Pin { name: "PA3" },
    Pin { name: "PA4" },
    Pin { name: "PA5" },
    Pin { name: "PA6" },
    Pin { name: "PA7" },
    Pin { name: "PA8" },
    Pin { name: "PA9" },
    Pin { name: "PA10" },
    Pin { name: "PA11" },
    Pin { name: "PA12" },
    Pin { name: "PA13" },
    Pin { name: "PA14" },
    Pin { name: "PA15" },
    Pin { name: "PB0" },
    Pin { name: "PB1" },
    Pin { name: "PB2" },
    Pin { name: "PB3" },
    Pin { name: "PB4" },
    Pin { name: "PB5" },
    Pin { name: "PB6" },
    Pin { name: "PB7" },
    Pin { name: "PB8" },
    Pin { name: "PB9" },
    Pin { name: "PB10" },
    Pin { name: "PB11" },
    Pin { name: "PB12" },
    Pin { name: "PB13" },
    Pin { name: "PB14" },
    Pin { name: "PB15" },
    Pin { name: "PC0" },
    Pin { name: "PC1" },
    Pin { name: "PC2" },
    Pin { name: "PC3" },
    Pin { name: "PC4" },
    Pin { name: "PC5" },
    Pin { name: "PC6" },
    Pin { name: "PC7" },
    Pin { name: "PC8" },
    Pin { name: "PC9" },
    Pin { name: "PC10" },
    Pin { name: "PC11" },
    Pin { name: "PC12" },
    Pin { name: "PC13" },
    Pin { name: "PC14" },
    Pin { name: "PC15" },
    Pin { name: "PD0" },
    Pin { name: "PD1" },
    Pin { name: "PD2" },
    Pin { name: "PD3" },
    Pin { name: "PD4" },
    Pin { name: "PD5" },
    Pin { name: "PD6" },
    Pin { name: "PD7" },
    Pin { name: "PD8" },
    Pin { name: "PD9" },
    Pin { name: "PD10" },
    Pin { name: "PD11" },
    Pin { name: "PD12" },
    Pin { name: "PD13" },
    Pin { name: "PD14" },
    Pin { name: "PD15" },
    Pin { name: "PE0" },
    Pin { name: "PE1" },
    Pin { name: "PE2" },
    Pin { name: "PE3" },
    Pin { name: "PE4" },
    Pin { name: "PE5" },
    Pin { name: "PE6" },
    Pin { name: "PE7" },
    Pin { name: "PE8" },
    Pin { name: "PE9" },
    Pin { name: "PE10" },
    Pin { name: "PE11" },
    Pin { name: "PE12" },
    Pin { name: "PE13" },
    Pin { name: "PE14" },
    Pin { name: "PE15" },
    Pin { name: "PF0" },
    Pin { name: "PF1" },
    Pin { name: "PF2" },
    Pin { name: "PF3" },
    Pin { name: "PF4" },
    Pin { name: "PF5" },
    Pin { name: "PF6" },
    Pin { name: "PF7" },
    Pin { name: "PF8" },
    Pin { name: "PF9" },
    Pin { name: "PF10" },
    Pin { name: "PF11" },
    Pin { name: "PF12" },
    Pin { name: "PF13" },
    Pin { name: "PF14" },
    Pin { name: "PF15" },
    Pin { name: "PG0" },
    Pin { name: "PG1" },
    Pin { name: "PG2" },
    Pin { name: "PG3" },
    Pin { name: "PG4" },
    Pin { name: "PG5" },
    Pin { name: "PG6" },
    Pin { name: "PG7" },
    Pin { name: "PG8" },
    Pin { name: "PG9" },
    Pin { name: "PG10" },
    Pin { name: "PG11" },
    Pin { name: "PG12" },
    Pin { name: "PG13" },
    Pin { name: "PG14" },
    Pin { name: "PG15" },
    Pin { name: "PH0" },
    Pin { name: "PH1" },
    Pin { name: "PH2" },
    Pin { name: "PH3" },
    Pin { name: "PH4" },
    Pin { name: "PH5" },
    Pin { name: "PH6" },
    Pin { name: "PH7" },
    Pin { name: "PH8" },
    Pin { name: "PH9" },
    Pin { name: "PN0" },
    Pin { name: "PN1" },
    Pin { name: "PN2" },
    Pin { name: "PN3" },
    Pin { name: "PN4" },
    Pin { name: "PN5" },
    Pin { name: "PN6" },
    Pin { name: "PN7" },
    Pin { name: "PN8" },
    Pin { name: "PN9" },
    Pin { name: "PN10" },
    Pin { name: "PN11" },
    Pin { name: "PN12" },
    Pin { name: "PO0" },
    Pin { name: "PO1" },
    Pin { name: "PO2" },
    Pin { name: "PO3" },
    Pin { name: "PO4" },
    Pin { name: "PO5" },
    Pin { name: "PP0" },
    Pin { name: "PP1" },
    Pin { name: "PP2" },
    Pin { name: "PP3" },
    Pin { name: "PP4" },
    Pin { name: "PP5" },
    Pin { name: "PP6" },
    Pin { name: "PP7" },
    Pin { name: "PP8" },
    Pin { name: "PP9" },
    Pin { name: "PP10" },
    Pin { name: "PP11" },
    Pin { name: "PP12" },
    Pin { name: "PP13" },
    Pin { name: "PP14" },
    Pin { name: "PP15" },
    Pin { name: "PQ0" },
    Pin { name: "PQ1" },
    Pin { name: "PQ2" },
    Pin { name: "PQ3" },
    Pin { name: "PQ4" },
    Pin { name: "PQ5" },
    Pin { name: "PQ6" },
    Pin { name: "PQ7" },
];
#[path = "../registers/adc_v3_n6.rs"]
pub mod adc;
#[path = "../registers/adccommon_v4.rs"]
pub mod adccommon;
#[path = "../registers/adf_v1.rs"]
pub mod adf;
#[path = "../registers/bsec_v2.rs"]
pub mod bsec;
#[path = "../registers/cacheaxi_n6.rs"]
pub mod cacheaxi;
#[path = "../registers/can_fdcan_v2.rs"]
pub mod can;
#[path = "../registers/crc_v3_h5_ef.rs"]
pub mod crc;
#[path = "../registers/cryp_v4.rs"]
pub mod cryp;
#[path = "../registers/csi_v1.rs"]
pub mod csi;
#[path = "../registers/dbgmcu_n6.rs"]
pub mod dbgmcu;
#[path = "../registers/dcmi_v2.rs"]
pub mod dcmi;
#[path = "../registers/dcmipp_v2.rs"]
pub mod dcmipp;
#[path = "../registers/dlybsd_v1.rs"]
pub mod dlybsd;
#[path = "../registers/dma2d_v2.rs"]
pub mod dma2d;
#[path = "../registers/eth_v2a.rs"]
pub mod eth;
#[path = "../registers/exti_h5.rs"]
pub mod exti;
#[path = "../registers/fdcanram_v2.rs"]
pub mod fdcanram;
#[path = "../registers/fmc_n6.rs"]
pub mod fmc;
#[path = "../registers/gfxmmu_n6.rs"]
pub mod gfxmmu;
#[path = "../registers/gfxtim_v1.rs"]
pub mod gfxtim;
#[path = "../registers/gpdma_v1.rs"]
pub mod gpdma;
#[path = "../registers/gpio_v2.rs"]
pub mod gpio;
#[path = "../registers/gpu2d_v1.rs"]
pub mod gpu2d;
#[path = "../registers/hash_v3.rs"]
pub mod hash;
#[path = "../registers/i2c_v3.rs"]
pub mod i2c;
#[path = "../registers/i3c_v1.rs"]
pub mod i3c;
#[path = "../registers/icache_v1_0crr.rs"]
pub mod icache;
#[path = "../registers/iwdg_c5.rs"]
pub mod iwdg;
#[path = "../registers/jpeg_v1.rs"]
pub mod jpeg;
#[path = "../registers/lptim_v2a.rs"]
pub mod lptim;
#[path = "../registers/ltdc_v1_3.rs"]
pub mod ltdc;
#[path = "../registers/mce_n6.rs"]
pub mod mce;
#[path = "../registers/mdf_u5.rs"]
pub mod mdf;
#[path = "../registers/mdios_v1.rs"]
pub mod mdios;
#[path = "../registers/npu_v1.rs"]
pub mod npu;
#[path = "../registers/otg_v1.rs"]
pub mod otg;
#[path = "../registers/pka_v1a.rs"]
pub mod pka;
#[path = "../registers/pssi_v2.rs"]
pub mod pssi;
#[path = "../registers/pwr_n6.rs"]
pub mod pwr;
#[path = "../registers/ramcfg_n6.rs"]
pub mod ramcfg;
#[path = "../registers/rcc_n6.rs"]
pub mod rcc;
#[path = "../registers/rifsc_n6.rs"]
pub mod rifsc;
#[path = "../registers/risaf_n6.rs"]
pub mod risaf;
#[path = "../registers/rng_v3.rs"]
pub mod rng;
#[path = "../registers/rtc_v3_u5.rs"]
pub mod rtc;
#[path = "../registers/saes_n6.rs"]
pub mod saes;
#[path = "../registers/sai_v4_2pdm.rs"]
pub mod sai;
#[path = "../registers/sdmmc_v3.rs"]
pub mod sdmmc;
#[path = "../registers/spdifrx_h7.rs"]
pub mod spdifrx;
#[path = "../registers/spi_v5_i2s.rs"]
pub mod spi;
#[path = "../registers/syscfg_n6.rs"]
pub mod syscfg;
#[path = "../registers/tamp_n6.rs"]
pub mod tamp;
#[path = "../registers/timer_v2.rs"]
pub mod timer;
#[path = "../registers/ucpd_v1.rs"]
pub mod ucpd;
#[path = "../registers/uid_v1.rs"]
pub mod uid;
#[path = "../registers/usart_v4.rs"]
pub mod usart;
#[path = "../registers/usbphyc_n6.rs"]
pub mod usbphyc;
#[path = "../registers/venc_v1.rs"]
pub mod venc;
#[path = "../registers/vrefbuf_v2a4.rs"]
pub mod vrefbuf;
#[path = "../registers/vrefintcal_v1.rs"]
pub mod vrefintcal;
#[path = "../registers/wwdg_v2.rs"]
pub mod wwdg;
#[path = "../registers/xspi_v1.rs"]
pub mod xspi;
#[path = "../registers/xspim_v1.rs"]
pub mod xspim;
