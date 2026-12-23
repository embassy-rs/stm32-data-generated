
pub(crate) static PERIPHERALS: &[Peripheral] = &[
    Peripheral {
        name: "ADC1",
        address: 0x48026000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
                field: Some("ADCSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "ADC12EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB3RSTR",
                field: "ADC12RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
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
                signal: "INN0",
                af: None,
            },
            PeripheralPin {
                pin: "PA0",
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "INN1",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "INP2",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "INN2",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "INP3",
                af: None,
            },
            PeripheralPin {
                pin: "PA3",
                signal: "INN3",
                af: None,
            },
            PeripheralPin {
                pin: "PA3",
                signal: "INP4",
                af: None,
            },
            PeripheralPin {
                pin: "PB0",
                signal: "INN14",
                af: None,
            },
            PeripheralPin {
                pin: "PB0",
                signal: "INP15",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "INN11",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "INP12",
                af: None,
            },
            PeripheralPin {
                pin: "PB11",
                signal: "INN13",
                af: None,
            },
            PeripheralPin {
                pin: "PB11",
                signal: "INP14",
                af: None,
            },
            PeripheralPin {
                pin: "PB12",
                signal: "INN10",
                af: None,
            },
            PeripheralPin {
                pin: "PB12",
                signal: "INP11",
                af: None,
            },
            PeripheralPin {
                pin: "PB14",
                signal: "INN12",
                af: None,
            },
            PeripheralPin {
                pin: "PB14",
                signal: "INP13",
                af: None,
            },
            PeripheralPin {
                pin: "PC0",
                signal: "INN5",
                af: None,
            },
            PeripheralPin {
                pin: "PC0",
                signal: "INP6",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "INN6",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "INP7",
                af: None,
            },
            PeripheralPin {
                pin: "PC2",
                signal: "INN7",
                af: None,
            },
            PeripheralPin {
                pin: "PC2",
                signal: "INP8",
                af: None,
            },
            PeripheralPin {
                pin: "PC3",
                signal: "INN8",
                af: None,
            },
            PeripheralPin {
                pin: "PC3",
                signal: "INP9",
                af: None,
            },
            PeripheralPin {
                pin: "PF15",
                signal: "INP0",
                af: None,
            },
            PeripheralPin {
                pin: "PF2",
                signal: "INN4",
                af: None,
            },
            PeripheralPin {
                pin: "PF2",
                signal: "INP5",
                af: None,
            },
            PeripheralPin {
                pin: "PH0",
                signal: "INN9",
                af: None,
            },
            PeripheralPin {
                pin: "PH0",
                signal: "INP10",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "ADC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "ADC1",
        }],
        afio: None,
    },
    Peripheral {
        name: "ADC12_COMMON",
        address: 0x48026300,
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
        address: 0x48026100,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
                field: Some("ADCSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "ADC12EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB3RSTR",
                field: "ADC12RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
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
                signal: "INN0",
                af: None,
            },
            PeripheralPin {
                pin: "PA0",
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "INN1",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "INP2",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "INN16",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "INP17",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "INN12",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "INP13",
                af: None,
            },
            PeripheralPin {
                pin: "PA6",
                signal: "INN2",
                af: None,
            },
            PeripheralPin {
                pin: "PA6",
                signal: "INP3",
                af: None,
            },
            PeripheralPin {
                pin: "PA7",
                signal: "INN3",
                af: None,
            },
            PeripheralPin {
                pin: "PA7",
                signal: "INP4",
                af: None,
            },
            PeripheralPin {
                pin: "PB11",
                signal: "INN13",
                af: None,
            },
            PeripheralPin {
                pin: "PB11",
                signal: "INP14",
                af: None,
            },
            PeripheralPin {
                pin: "PB15",
                signal: "INN14",
                af: None,
            },
            PeripheralPin {
                pin: "PB15",
                signal: "INP15",
                af: None,
            },
            PeripheralPin {
                pin: "PB2",
                signal: "INN11",
                af: None,
            },
            PeripheralPin {
                pin: "PB2",
                signal: "INP12",
                af: None,
            },
            PeripheralPin {
                pin: "PC0",
                signal: "INN5",
                af: None,
            },
            PeripheralPin {
                pin: "PC0",
                signal: "INP6",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "INN6",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "INP7",
                af: None,
            },
            PeripheralPin {
                pin: "PC2",
                signal: "INN7",
                af: None,
            },
            PeripheralPin {
                pin: "PC2",
                signal: "INP8",
                af: None,
            },
            PeripheralPin {
                pin: "PC3",
                signal: "INN8",
                af: None,
            },
            PeripheralPin {
                pin: "PC3",
                signal: "INP9",
                af: None,
            },
            PeripheralPin {
                pin: "PC4",
                signal: "INN4",
                af: None,
            },
            PeripheralPin {
                pin: "PC4",
                signal: "INP5",
                af: None,
            },
            PeripheralPin {
                pin: "PC5",
                signal: "INN10",
                af: None,
            },
            PeripheralPin {
                pin: "PC5",
                signal: "INP11",
                af: None,
            },
            PeripheralPin {
                pin: "PH1",
                signal: "INN9",
                af: None,
            },
            PeripheralPin {
                pin: "PH1",
                signal: "INP10",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "ADC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "ADC2",
        }],
        afio: None,
    },
    Peripheral {
        name: "ADC3",
        address: 0x48026400,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
                field: Some("ADCSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "ADC34EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB3RSTR",
                field: "ADC34RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "ADC34LPEN",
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
                signal: "INN11",
                af: None,
            },
            PeripheralPin {
                pin: "PB0",
                signal: "INP12",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "INN0",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PB10",
                signal: "INP0",
                af: None,
            },
            PeripheralPin {
                pin: "PB13",
                signal: "INN4",
                af: None,
            },
            PeripheralPin {
                pin: "PB13",
                signal: "INP5",
                af: None,
            },
            PeripheralPin {
                pin: "PD10",
                signal: "INN6",
                af: None,
            },
            PeripheralPin {
                pin: "PD10",
                signal: "INP7",
                af: None,
            },
            PeripheralPin {
                pin: "PD13",
                signal: "INN9",
                af: None,
            },
            PeripheralPin {
                pin: "PD13",
                signal: "INP10",
                af: None,
            },
            PeripheralPin {
                pin: "PD14",
                signal: "INN10",
                af: None,
            },
            PeripheralPin {
                pin: "PD14",
                signal: "INP11",
                af: None,
            },
            PeripheralPin {
                pin: "PD8",
                signal: "INN5",
                af: None,
            },
            PeripheralPin {
                pin: "PD8",
                signal: "INP6",
                af: None,
            },
            PeripheralPin {
                pin: "PD9",
                signal: "INN14",
                af: None,
            },
            PeripheralPin {
                pin: "PD9",
                signal: "INP15",
                af: None,
            },
            PeripheralPin {
                pin: "PE12",
                signal: "INN15",
                af: None,
            },
            PeripheralPin {
                pin: "PE12",
                signal: "INP16",
                af: None,
            },
            PeripheralPin {
                pin: "PE13",
                signal: "INN2",
                af: None,
            },
            PeripheralPin {
                pin: "PE13",
                signal: "INP3",
                af: None,
            },
            PeripheralPin {
                pin: "PE14",
                signal: "INN3",
                af: None,
            },
            PeripheralPin {
                pin: "PE14",
                signal: "INP4",
                af: None,
            },
            PeripheralPin {
                pin: "PE15",
                signal: "INN1",
                af: None,
            },
            PeripheralPin {
                pin: "PE15",
                signal: "INP2",
                af: None,
            },
            PeripheralPin {
                pin: "PE7",
                signal: "INN12",
                af: None,
            },
            PeripheralPin {
                pin: "PE7",
                signal: "INP13",
                af: None,
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "ADC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "ADC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "ADC3",
        }],
        afio: None,
    },
    Peripheral {
        name: "ADC34_COMMON",
        address: 0x48026700,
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
        name: "ADC4",
        address: 0x48026500,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
                field: Some("ADCSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "ADC34EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB3RSTR",
                field: "ADC34RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "ADC34LPEN",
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
                signal: "INN8",
                af: None,
            },
            PeripheralPin {
                pin: "PB10",
                signal: "INP9",
                af: None,
            },
            PeripheralPin {
                pin: "PB12",
                signal: "INN2",
                af: None,
            },
            PeripheralPin {
                pin: "PB12",
                signal: "INP3",
                af: None,
            },
            PeripheralPin {
                pin: "PB13",
                signal: "INN7",
                af: None,
            },
            PeripheralPin {
                pin: "PB13",
                signal: "INP8",
                af: None,
            },
            PeripheralPin {
                pin: "PB14",
                signal: "INN3",
                af: None,
            },
            PeripheralPin {
                pin: "PB14",
                signal: "INP4",
                af: None,
            },
            PeripheralPin {
                pin: "PB15",
                signal: "INN4",
                af: None,
            },
            PeripheralPin {
                pin: "PB15",
                signal: "INP5",
                af: None,
            },
            PeripheralPin {
                pin: "PD10",
                signal: "INN6",
                af: None,
            },
            PeripheralPin {
                pin: "PD10",
                signal: "INP7",
                af: None,
            },
            PeripheralPin {
                pin: "PD13",
                signal: "INN9",
                af: None,
            },
            PeripheralPin {
                pin: "PD13",
                signal: "INP10",
                af: None,
            },
            PeripheralPin {
                pin: "PD14",
                signal: "INN10",
                af: None,
            },
            PeripheralPin {
                pin: "PD14",
                signal: "INP11",
                af: None,
            },
            PeripheralPin {
                pin: "PD15",
                signal: "INP0",
                af: None,
            },
            PeripheralPin {
                pin: "PD8",
                signal: "INN11",
                af: None,
            },
            PeripheralPin {
                pin: "PD8",
                signal: "INP12",
                af: None,
            },
            PeripheralPin {
                pin: "PD9",
                signal: "INN12",
                af: None,
            },
            PeripheralPin {
                pin: "PD9",
                signal: "INP13",
                af: None,
            },
            PeripheralPin {
                pin: "PE12",
                signal: "INN15",
                af: None,
            },
            PeripheralPin {
                pin: "PE12",
                signal: "INP16",
                af: None,
            },
            PeripheralPin {
                pin: "PE14",
                signal: "INN0",
                af: None,
            },
            PeripheralPin {
                pin: "PE14",
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PE15",
                signal: "INN1",
                af: None,
            },
            PeripheralPin {
                pin: "PE15",
                signal: "INP2",
                af: None,
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "ADC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "ADC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "ADC4",
        }],
        afio: None,
    },
    Peripheral {
        name: "ADF1",
        address: 0x4002f000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
                field: Some("ADF1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "ADF1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "ADF1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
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
                pin: "PA12",
                signal: "SDI0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CCK0",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "CCK1",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "SDI0",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "CCK0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "CCK1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "CCK0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "CCK1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "SDI0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "CCK0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "CCK1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "SDI0",
                af: Some(13),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "FLT0",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "FLT0",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "COMP1",
        address: 0x58007000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "COMP12EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "COMP12RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
                field: "COMP12LPEN",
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
                signal: "INM2",
                af: None,
            },
            PeripheralPin {
                pin: "PA0",
                signal: "OUT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "INM1",
                af: None,
            },
            PeripheralPin {
                pin: "PA6",
                signal: "OUT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "INP2",
                af: None,
            },
            PeripheralPin {
                pin: "PB7",
                signal: "OUT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "OUT",
                af: Some(13),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "WKUP",
            interrupt: "COMP1",
        }],
        afio: None,
    },
    Peripheral {
        name: "COMP2",
        address: 0x58007200,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "COMP12EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "COMP12RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
                field: "COMP12LPEN",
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
                pin: "PA12",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "INM2",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "INP2",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "INM1",
                af: None,
            },
            PeripheralPin {
                pin: "PA7",
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PA7",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "INP3",
                af: None,
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "WKUP",
            interrupt: "COMP2",
        }],
        afio: None,
    },
    Peripheral {
        name: "COMP3",
        address: 0x58007400,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "COMP34EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "COMP34RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
                field: "COMP34LPEN",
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
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "INM1",
                af: None,
            },
            PeripheralPin {
                pin: "PB15",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "INM2",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "INP2",
                af: None,
            },
            PeripheralPin {
                pin: "PC2",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "INP3",
                af: None,
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "WKUP",
            interrupt: "COMP3",
        }],
        afio: None,
    },
    Peripheral {
        name: "COMP4",
        address: 0x58007600,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "COMP34EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "COMP34RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
                field: "COMP34LPEN",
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
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "OUT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "OUT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "INM2",
                af: None,
            },
            PeripheralPin {
                pin: "PB5",
                signal: "OUT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "INP3",
                af: None,
            },
            PeripheralPin {
                pin: "PE7",
                signal: "INP2",
                af: None,
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "WKUP",
            interrupt: "COMP4",
        }],
        afio: None,
    },
    Peripheral {
        name: "COMP5",
        address: 0x58007800,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "COMP56EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "COMP56RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
                field: "COMP56LPEN",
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
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "INM1",
                af: None,
            },
            PeripheralPin {
                pin: "PB13",
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PC7",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "INM2",
                af: None,
            },
            PeripheralPin {
                pin: "PE14",
                signal: "INP2",
                af: None,
            },
            PeripheralPin {
                pin: "PI2",
                signal: "OUT",
                af: Some(14),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "WKUP",
            interrupt: "COMP5",
        }],
        afio: None,
    },
    Peripheral {
        name: "COMP6",
        address: 0x58007a00,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "COMP56EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "COMP56RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
                field: "COMP56LPEN",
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
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PB15",
                signal: "INM2",
                af: None,
            },
            PeripheralPin {
                pin: "PC6",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "INM1",
                af: None,
            },
            PeripheralPin {
                pin: "PE15",
                signal: "INP2",
                af: None,
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "WKUP",
            interrupt: "COMP6",
        }],
        afio: None,
    },
    Peripheral {
        name: "COMP7",
        address: 0x58007c00,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "COMP78EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "COMP78RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
                field: "COMP78LPEN",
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
                signal: "INM2",
                af: None,
            },
            PeripheralPin {
                pin: "PB14",
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PB6",
                signal: "OUT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "OUT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "OUT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "INP2",
                af: None,
            },
            PeripheralPin {
                pin: "PD15",
                signal: "INM1",
                af: None,
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "WKUP",
            interrupt: "COMP7",
        }],
        afio: None,
    },
    Peripheral {
        name: "COMP8",
        address: 0x58007e00,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "COMP78EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "COMP78RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
                field: "COMP78LPEN",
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
                signal: "INP2",
                af: None,
            },
            PeripheralPin {
                pin: "PB2",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "INM1",
                af: None,
            },
            PeripheralPin {
                pin: "PE15",
                signal: "INP1",
                af: None,
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "WKUP",
            interrupt: "COMP8",
        }],
        afio: None,
    },
    Peripheral {
        name: "CORDIC",
        address: 0x48004400,
        registers: Some(PeripheralRegisters {
            kind: "cordic",
            version: "v1",
            block: "CORDIC",
            ir: &cordic::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "CORDICEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "CORDICRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "CORDICLPEN",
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
                signal: "RD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "WR",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "WR",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "CORDIC",
        }],
        afio: None,
    },
    Peripheral {
        name: "CRC",
        address: 0x58024c00,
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
        name: "CRS",
        address: 0x40008400,
        registers: Some(PeripheralRegisters {
            kind: "crs",
            version: "v1",
            block: "CRS",
            ir: &crs::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR2",
                field: "CRSEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR2",
                field: "CRSRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR2",
                field: "CRSLPEN",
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
                signal: "SYNC",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "SYNC",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "SYNC",
                af: Some(14),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "DAC1",
        address: 0x48027000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("DAC1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "DAC1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB3RSTR",
                field: "DAC1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "DAC1LPEN",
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
                signal: "OUT1",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "OUT2",
                af: None,
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[
            PeripheralTrigger {
                signal: "DAC_CHX_TRG1",
                source: "TIM1_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG2",
                source: "TIM2_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG3",
                source: "TIM4_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG4",
                source: "TIM5_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG5",
                source: "TIM6_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG6",
                source: "TIM7_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG7",
                source: "TIM8_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG8",
                source: "TIM15_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG9",
                source: "HRTIM_DAC_TRG1",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG10",
                source: "HRTIM_DAC_TRG2",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG11",
                source: "LPTIM1_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG12",
                source: "LPTIM2_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG13",
                source: "EXTI9_TRG",
            },
        ],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "DAC1",
        }],
        afio: None,
    },
    Peripheral {
        name: "DAC2",
        address: 0x48027400,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("DAC2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "DAC2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB3RSTR",
                field: "DAC2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "DAC2LPEN",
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
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[
            PeripheralTrigger {
                signal: "DAC_CHX_TRG1",
                source: "TIM1_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG2",
                source: "TIM2_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG3",
                source: "TIM4_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG4",
                source: "TIM5_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG5",
                source: "TIM6_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG6",
                source: "TIM7_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG7",
                source: "TIM8_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG8",
                source: "TIM15_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG9",
                source: "HRTIM_DAC_TRG1",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG10",
                source: "HRTIM_DAC_TRG2",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG11",
                source: "LPTIM1_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG12",
                source: "LPTIM2_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG13",
                source: "EXTI9_TRG",
            },
        ],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "DAC2",
        }],
        afio: None,
    },
    Peripheral {
        name: "DAC3",
        address: 0x48027800,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("DAC3SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "DAC3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB3RSTR",
                field: "DAC3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "DAC3LPEN",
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
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[
            PeripheralTrigger {
                signal: "DAC_CHX_TRG1",
                source: "TIM1_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG2",
                source: "TIM2_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG3",
                source: "TIM4_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG4",
                source: "TIM5_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG5",
                source: "TIM6_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG6",
                source: "TIM7_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG7",
                source: "TIM8_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG8",
                source: "TIM15_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG9",
                source: "HRTIM_DAC_TRG1",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG10",
                source: "HRTIM_DAC_TRG2",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG11",
                source: "LPTIM1_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG12",
                source: "LPTIM2_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG13",
                source: "EXTI9_TRG",
            },
        ],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "DAC3",
        }],
        afio: None,
    },
    Peripheral {
        name: "DAC4",
        address: 0x48027c00,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("DAC4SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB3ENR",
                field: "DAC4EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB3RSTR",
                field: "DAC4RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB3LPENR",
                field: "DAC4LPEN",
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
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[
            PeripheralTrigger {
                signal: "DAC_CHX_TRG1",
                source: "TIM1_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG2",
                source: "TIM2_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG3",
                source: "TIM4_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG4",
                source: "TIM5_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG5",
                source: "TIM6_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG6",
                source: "TIM7_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG7",
                source: "TIM8_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG8",
                source: "TIM15_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG9",
                source: "HRTIM_DAC_TRG1",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG10",
                source: "HRTIM_DAC_TRG2",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG11",
                source: "LPTIM1_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG12",
                source: "LPTIM2_TRGO",
            },
            PeripheralTrigger {
                signal: "DAC_CHX_TRG13",
                source: "EXTI9_TRG",
            },
        ],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "DAC4",
        }],
        afio: None,
    },
    Peripheral {
        name: "DBGMCU",
        address: 0x5c001000,
        registers: Some(PeripheralRegisters {
            kind: "dbgmcu",
            version: "h7rs",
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
        name: "DTS",
        address: 0x58006800,
        registers: Some(PeripheralRegisters {
            kind: "dts",
            version: "v1",
            block: "DTS",
            ir: &dts::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "DTSEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "DTSRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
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
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "DTS",
        }],
        afio: None,
    },
    Peripheral {
        name: "EXTI",
        address: 0x58000000,
        registers: Some(PeripheralRegisters {
            kind: "exti",
            version: "h7",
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
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("FDCANSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR2",
                field: "FDCANEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR2",
                field: "FDCANRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR2",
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
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "RX",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "TX",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "TX",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC13",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "TX",
                af: Some(9),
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
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("FDCANSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR2",
                field: "FDCANEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR2",
                field: "FDCANRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR2",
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
                pin: "PA10",
                signal: "TX",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "RX",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA13",
                signal: "RX",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA14",
                signal: "TX",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "RX",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "TX",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "RX",
                af: Some(13),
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
        address: 0x4000a800,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("FDCANSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR2",
                field: "FDCANEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR2",
                field: "FDCANRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR2",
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
                pin: "PA8",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "TX",
                af: Some(8),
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
        address: 0x4000ac00,
        registers: Some(PeripheralRegisters {
            kind: "fdcanram",
            version: "v1",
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
        name: "FDCANRAM1",
        address: 0x4000ac00,
        registers: Some(PeripheralRegisters {
            kind: "fdcanram",
            version: "v1",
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
        name: "FDCANRAM2",
        address: 0x4000af50,
        registers: Some(PeripheralRegisters {
            kind: "fdcanram",
            version: "v1",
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
        name: "FDCANRAM3",
        address: 0x4000b2a0,
        registers: Some(PeripheralRegisters {
            kind: "fdcanram",
            version: "v1",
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
        name: "FLASH",
        address: 0x52002000,
        registers: Some(PeripheralRegisters {
            kind: "flash",
            version: "v5_h7p",
            block: "FLASH",
            ir: &flash::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "FLASH",
        }],
        afio: None,
    },
    Peripheral {
        name: "FMAC1",
        address: 0x48004800,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "FMAC1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "FMAC1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "FMAC1LPEN",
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
                signal: "RD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "WR",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "WR",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "FMAC1",
        }],
        afio: None,
    },
    Peripheral {
        name: "FMC",
        address: 0x52004000,
        registers: Some(PeripheralRegisters {
            kind: "fmc",
            version: "v3x1",
            block: "FMC",
            ir: &fmc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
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
                signal: "AD15",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA0",
                signal: "D15",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "A5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "NBL0",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "NE3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "NL",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "NWE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "INT",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "CLK",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "NBL1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "AD3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "D3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "AD4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "D4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "NOE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "NWE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "A24",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "NCE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "NE1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "A18",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "NWAIT",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "AD13",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "D13",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "AD12",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "D12",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "NCE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "NE2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "NE4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "AD7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "D7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "A16",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "CLE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "A17",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "ALE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "SDCKE1",
                af: None,
            },
            PeripheralPin {
                pin: "PD15",
                signal: "SDNE1",
                af: None,
            },
            PeripheralPin {
                pin: "PD5",
                signal: "NWE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "AD5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "D5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "AD6",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "D6",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "AD8",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "D8",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "AD0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "D0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "AD1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "D1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "AD2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "D2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "A23",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "A19",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "A20",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "A21",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "A22",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "SDCKE0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "AD10",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "D10",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "A9",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "AD14",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "D14",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "AD11",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "D11",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "A10",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "AD9",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "D9",
                af: Some(12),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "FMC",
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
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "CH0",
                interrupt: "GPDMA1_CH0",
            },
            PeripheralInterrupt {
                signal: "CH1",
                interrupt: "GPDMA1_CH1",
            },
            PeripheralInterrupt {
                signal: "CH10",
                interrupt: "GPDMA1_CH10",
            },
            PeripheralInterrupt {
                signal: "CH11",
                interrupt: "GPDMA1_CH11",
            },
            PeripheralInterrupt {
                signal: "CH12",
                interrupt: "GPDMA1_CH12",
            },
            PeripheralInterrupt {
                signal: "CH13",
                interrupt: "GPDMA1_CH13",
            },
            PeripheralInterrupt {
                signal: "CH14",
                interrupt: "GPDMA1_CH14",
            },
            PeripheralInterrupt {
                signal: "CH15",
                interrupt: "GPDMA1_CH15",
            },
            PeripheralInterrupt {
                signal: "CH2",
                interrupt: "GPDMA1_CH2",
            },
            PeripheralInterrupt {
                signal: "CH3",
                interrupt: "GPDMA1_CH3",
            },
            PeripheralInterrupt {
                signal: "CH4",
                interrupt: "GPDMA1_CH4",
            },
            PeripheralInterrupt {
                signal: "CH5",
                interrupt: "GPDMA1_CH5",
            },
            PeripheralInterrupt {
                signal: "CH6",
                interrupt: "GPDMA1_CH6",
            },
            PeripheralInterrupt {
                signal: "CH7",
                interrupt: "GPDMA1_CH7",
            },
            PeripheralInterrupt {
                signal: "CH8",
                interrupt: "GPDMA1_CH8",
            },
            PeripheralInterrupt {
                signal: "CH9",
                interrupt: "GPDMA1_CH9",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "GPIOA",
        address: 0x58020000,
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
        address: 0x58020400,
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
        address: 0x58020800,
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
        address: 0x58020c00,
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
        address: 0x58021000,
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
        address: 0x58021400,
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
        address: 0x58021800,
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
        address: 0x58021c00,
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
        name: "GPIOI",
        address: 0x58022000,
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
                field: "GPIOIEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "GPIOIRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "GPIOILPEN",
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
        name: "HASH",
        address: 0x48020400,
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
                signal: "GLOBAL",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "GLOBAL",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        address: 0x52000000,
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
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "CH0",
                interrupt: "HPDMA1_CH0",
            },
            PeripheralInterrupt {
                signal: "CH1",
                interrupt: "HPDMA1_CH1",
            },
            PeripheralInterrupt {
                signal: "CH10",
                interrupt: "HPDMA1_CH10",
            },
            PeripheralInterrupt {
                signal: "CH11",
                interrupt: "HPDMA1_CH11",
            },
            PeripheralInterrupt {
                signal: "CH12",
                interrupt: "HPDMA1_CH12",
            },
            PeripheralInterrupt {
                signal: "CH13",
                interrupt: "HPDMA1_CH13",
            },
            PeripheralInterrupt {
                signal: "CH14",
                interrupt: "HPDMA1_CH14",
            },
            PeripheralInterrupt {
                signal: "CH15",
                interrupt: "HPDMA1_CH15",
            },
            PeripheralInterrupt {
                signal: "CH2",
                interrupt: "HPDMA1_CH2",
            },
            PeripheralInterrupt {
                signal: "CH3",
                interrupt: "HPDMA1_CH3",
            },
            PeripheralInterrupt {
                signal: "CH4",
                interrupt: "HPDMA1_CH4",
            },
            PeripheralInterrupt {
                signal: "CH5",
                interrupt: "HPDMA1_CH5",
            },
            PeripheralInterrupt {
                signal: "CH6",
                interrupt: "HPDMA1_CH6",
            },
            PeripheralInterrupt {
                signal: "CH7",
                interrupt: "HPDMA1_CH7",
            },
            PeripheralInterrupt {
                signal: "CH8",
                interrupt: "HPDMA1_CH8",
            },
            PeripheralInterrupt {
                signal: "CH9",
                interrupt: "HPDMA1_CH9",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "HRTIM1",
        address: 0x42006000,
        registers: Some(PeripheralRegisters {
            kind: "hrtim",
            version: "g5",
            block: "HRTIM",
            ir: &hrtim::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Clock("PCLK2_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "HRTIM1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "HRTIM1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "HRTIM1LPEN",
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
                signal: "CHB2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "FLT1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "EEV7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA13",
                signal: "FLT7",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "EEV6",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "SCIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "EEV3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "EEV10",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "EEV4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "EEV9",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "FLT3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "FLT5",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "EEV6",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "SCOUT",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "FLT3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "FLT4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "FLT2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "FLT6",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "EEV1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "EEV2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "FLT6",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "SCIN",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "FLT5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "EEV15",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "CHA1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CHA2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "CHB1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "CHD2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "EEV5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "EEV8",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "EEV5",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "EEV1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "CHC1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "CHC2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC13",
                signal: "EEV14",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC14",
                signal: "FLT7",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC15",
                signal: "FLT8",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "EEV9",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "FLT1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "EEV10",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "CHF1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "EEV10",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "CHF2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "FLT5",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "EEV15",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "EEV16",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "EEV9",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "SCOUT",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "CHE1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "CHE2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "FLT1",
                af: None,
            },
            PeripheralPin {
                pin: "PD14",
                signal: "EEV11",
                af: None,
            },
            PeripheralPin {
                pin: "PD15",
                signal: "FLT4",
                af: None,
            },
            PeripheralPin {
                pin: "PD2",
                signal: "EEV12",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "EEV3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "FLT3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "EEV10",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "FLT5",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "EEV4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "EEV6",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "FLT6",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "EEV3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "FLT2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "EEV8",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "EEV4",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "SCOUT",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "EEV16",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "EEV2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH0",
                signal: "EEV7",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH1",
                signal: "EEV11",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH1",
                signal: "FLT1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "CHD1",
                af: Some(12),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "MASTER",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMA",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMB",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIME",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMF",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "MASTER",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMA",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMB",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIME",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMF",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "FLT",
                interrupt: "HRTIM1_FLT",
            },
            PeripheralInterrupt {
                signal: "MASTER",
                interrupt: "HRTIM1_M",
            },
            PeripheralInterrupt {
                signal: "TIMA",
                interrupt: "HRTIM1_TIMA",
            },
            PeripheralInterrupt {
                signal: "TIMB",
                interrupt: "HRTIM1_TIMB",
            },
            PeripheralInterrupt {
                signal: "TIMC",
                interrupt: "HRTIM1_TIMC",
            },
            PeripheralInterrupt {
                signal: "TIMD",
                interrupt: "HRTIM1_TIMD",
            },
            PeripheralInterrupt {
                signal: "TIME",
                interrupt: "HRTIM1_TIME",
            },
            PeripheralInterrupt {
                signal: "TIMF",
                interrupt: "HRTIM1_TIMF",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "HRTIM2",
        address: 0x42007000,
        registers: Some(PeripheralRegisters {
            kind: "hrtim",
            version: "g5",
            block: "HRTIM",
            ir: &hrtim::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Clock("PCLK2_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "HRTIM2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "HRTIM2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "HRTIM2LPEN",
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
                signal: "EEV10",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "EEV11",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "EEV12",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "EEV7",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "EEV5",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "FLT3",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "EEV10",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "EEV11",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "EEV4",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "EEV9",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "EEV8",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "FLT7",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "EEV6",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "FLT4",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "FLT2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "FLT2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "FLT3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "FLT6",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "EEV8",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "EEV5",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "FLT8",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "EEV4",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "EEV15",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC13",
                signal: "EEV4",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC14",
                signal: "EEV2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC15",
                signal: "FLT8",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "FLT7",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "EEV9",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "EEV1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "FLT1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "EEV14",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "EEV13",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "CHA1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "CHA2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "EEV5",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "FLT1",
                af: None,
            },
            PeripheralPin {
                pin: "PD14",
                signal: "EEV6",
                af: None,
            },
            PeripheralPin {
                pin: "PD15",
                signal: "EEV7",
                af: None,
            },
            PeripheralPin {
                pin: "PD2",
                signal: "CHB1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "CHB2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "CHC1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "CHC2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "CHD1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "CHD2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "FLT1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "EEV1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "FLT5",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "FLT6",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "EEV3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "EEV2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "FLT5",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "EEV13",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "EEV14",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "EEV12",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "FLT7",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "EEV16",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "FLT7",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "EEV3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "EEV9",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "SCOUT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "FLT5",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "FLT4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "EEV8",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "EEV4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "SCIN",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "CHE1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH0",
                signal: "FLT1",
                af: Some(13),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "MASTER",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMA",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMB",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIME",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMF",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "MASTER",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMA",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMB",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIME",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TIMF",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "FLT",
                interrupt: "HRTIM2_FLT",
            },
            PeripheralInterrupt {
                signal: "MASTER",
                interrupt: "HRTIM2_M",
            },
            PeripheralInterrupt {
                signal: "TIMA",
                interrupt: "HRTIM2_TIMA",
            },
            PeripheralInterrupt {
                signal: "TIMB",
                interrupt: "HRTIM2_TIMB",
            },
            PeripheralInterrupt {
                signal: "TIMC",
                interrupt: "HRTIM2_TIMC",
            },
            PeripheralInterrupt {
                signal: "TIMD",
                interrupt: "HRTIM2_TIMD",
            },
            PeripheralInterrupt {
                signal: "TIME",
                interrupt: "HRTIM2_TIME",
            },
            PeripheralInterrupt {
                signal: "TIMF",
                interrupt: "HRTIM2_TIMF",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "HSP1",
        address: 0x40020c00,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "HSPEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "HSPRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "HSPLPEN",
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
                signal: "SNP2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "SNP3",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "SNP4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "SNP5",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "SNP0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "SNP1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "SNP0",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "SNP1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "SNP2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "SNP3",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "SNP4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "SNP5",
                af: Some(4),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ERR",
                interrupt: "HSP1_ERR",
            },
            PeripheralInterrupt {
                signal: "EVT",
                interrupt: "HSP1_EVT",
            },
            PeripheralInterrupt {
                signal: "FWEVT",
                interrupt: "HSP1_FWEVT",
            },
            PeripheralInterrupt {
                signal: "GLOBAL",
                interrupt: "HSP1",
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
                register: Some("CCIPR2"),
                field: Some("I2C123SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR1",
                field: "I2C1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "I2C1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA15",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "SMBA",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "SCL",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "SMBA",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "SCL",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "SDA",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "SDA",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "SMBA",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "SCL",
                af: Some(9),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "I2C1_ERR",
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
                register: Some("CCIPR2"),
                field: Some("I2C123SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR1",
                field: "I2C2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "I2C2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA8",
                signal: "SMBA",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "SMBA",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "SCL",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "SDA",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "SMBA",
                af: Some(11),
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
                pin: "PG10",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PI2",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "I2C2_ERR",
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
                register: Some("CCIPR2"),
                field: Some("I2C123SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR1",
                field: "I2C3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "I2C3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA13",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "SDA",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "SCL",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "SDA",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "SCL",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "SCL",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "SDA",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE4",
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
                signal: "SMBA",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "I2C3_ERR",
            },
            PeripheralInterrupt {
                signal: "EV",
                interrupt: "I2C3_EV",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "I3C1",
        address: 0x40006000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("I3C1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR1",
                field: "I3C1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "I3C1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA15",
                signal: "SCL",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "SDA",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "SCL",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "SDA",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "SDA",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "SCL",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "SDA",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "SCL",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "SDA",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "SCL",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "SDA",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "SCL",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RS",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RS",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "I3C1_ERR",
            },
            PeripheralInterrupt {
                signal: "EV",
                interrupt: "I3C1_EV",
            },
            PeripheralInterrupt {
                signal: "WKUP",
                interrupt: "I3C1_WKUP",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "IWDG",
        address: 0x58004800,
        registers: Some(PeripheralRegisters {
            kind: "iwdg",
            version: "v3",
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
                register: Some("CCIPR2"),
                field: Some("LPTIM1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR1",
                field: "LPTIM1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "LPTIM1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA1",
                signal: "IN1",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "IN2",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CH2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "ETR",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "CH2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "CH1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "CH1",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC14",
                signal: "IN1",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC15",
                signal: "IN2",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "CH1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "IN2",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "IN1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "CH1",
                af: None,
            },
            PeripheralPin {
                pin: "PE2",
                signal: "IN2",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        address: 0x58002400,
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
                register: Some("CCIPR4"),
                field: Some("LPTIM23SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "LPTIM2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "LPTIM2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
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
                pin: "PA4",
                signal: "CH1",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "IN2",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "IN2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "IN1",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "ETR",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "CH1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "ETR",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "IN2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "IN1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "CH1",
                af: None,
            },
            PeripheralPin {
                pin: "PF15",
                signal: "CH2",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        address: 0x58002800,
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
                register: Some("CCIPR4"),
                field: Some("LPTIM23SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "LPTIM3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "LPTIM3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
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
                pin: "PA0",
                signal: "IN1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "IN2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "ETR",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "CH1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "CH2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "ETR",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "IN2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "CH1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "CH2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "IN1",
                af: Some(11),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        address: 0x58002c00,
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
                register: Some("CCIPR4"),
                field: Some("LPTIM45SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "LPTIM4EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "LPTIM4RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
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
                pin: "PA11",
                signal: "OUT",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "ETR",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "IN1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "ETR",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "OUT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "IN1",
                af: Some(11),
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
        address: 0x58003000,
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
                register: Some("CCIPR4"),
                field: Some("LPTIM45SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "LPTIM5EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "LPTIM5RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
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
                pin: "PB5",
                signal: "ETR",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "OUT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "IN1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "OUT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "ETR",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "IN1",
                af: Some(13),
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
        address: 0x58000c00,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("LPUART1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "LPUART1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "LPUART1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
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
                signal: "TX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA14",
                signal: "CTS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "TX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "RX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "RX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "TX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "CTS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "RTS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC13",
                signal: "TX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC14",
                signal: "RX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC15",
                signal: "TX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PG10",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        name: "NPU",
        address: 0x520e0000,
        registers: None,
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
                signal: "IT0",
                interrupt: "NPU_IT0",
            },
            PeripheralInterrupt {
                signal: "IT1",
                interrupt: "NPU_IT1",
            },
            PeripheralInterrupt {
                signal: "IT2",
                interrupt: "NPU_IT2",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "PWR",
        address: 0x58024800,
        registers: Some(PeripheralRegisters {
            kind: "pwr",
            version: "h7p",
            block: "PWR",
            ir: &pwr::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "WKUP1",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "WKUP2",
                af: None,
            },
            PeripheralPin {
                pin: "PB2",
                signal: "PVD_IN",
                af: None,
            },
            PeripheralPin {
                pin: "PB9",
                signal: "WKUP5",
                af: None,
            },
            PeripheralPin {
                pin: "PC0",
                signal: "WKUP7",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "WKUP6",
                af: None,
            },
            PeripheralPin {
                pin: "PC13",
                signal: "WKUP4",
                af: None,
            },
            PeripheralPin {
                pin: "PC2",
                signal: "CSTOP",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "CSLEEP",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "WKUP8",
                af: None,
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "AVD",
                interrupt: "PWR_PVD_AVD",
            },
            PeripheralInterrupt {
                signal: "PVD",
                interrupt: "PWR_PVD_AVD",
            },
            PeripheralInterrupt {
                signal: "WKUP1_4",
                interrupt: "WKUP1_4",
            },
            PeripheralInterrupt {
                signal: "WKUP5_8",
                interrupt: "WKUP5_8",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "RAMECC1",
        address: 0x52009000,
        registers: None,
        rcc: None,
        power: None,
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "ECC",
            interrupt: "RAMECC",
        }],
        afio: None,
    },
    Peripheral {
        name: "RAMECC2",
        address: 0x58027000,
        registers: None,
        rcc: None,
        power: None,
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "ECC",
            interrupt: "RAMECC",
        }],
        afio: None,
    },
    Peripheral {
        name: "RCC",
        address: 0x58024400,
        registers: Some(PeripheralRegisters {
            kind: "rcc",
            version: "h7p",
            block: "RCC",
            ir: &rcc::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[
            PeripheralPin {
                pin: "PA12",
                signal: "MCO1",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "MCO2",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "MCO2",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "MCO1",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "AUDIOCLK",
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
                interrupt: "CRS",
            },
            PeripheralInterrupt {
                signal: "GLOBAL",
                interrupt: "RCC",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "RNG",
        address: 0x48020000,
        registers: Some(PeripheralRegisters {
            kind: "rng",
            version: "v4",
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
        address: 0x58004000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("BDCR"),
                field: Some("RTCSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "RTCAPBEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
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
                pin: "PA1",
                signal: "REFIN",
                af: Some(0),
            },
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
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ALARM",
                interrupt: "RTC",
            },
            PeripheralInterrupt {
                signal: "SSRU",
                interrupt: "RTC",
            },
            PeripheralInterrupt {
                signal: "STAMP",
                interrupt: "RTC",
            },
            PeripheralInterrupt {
                signal: "TAMP",
                interrupt: "RTC",
            },
            PeripheralInterrupt {
                signal: "TIMESTAMP",
                interrupt: "RTC",
            },
            PeripheralInterrupt {
                signal: "WKUP",
                interrupt: "RTC",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "SDMMC1",
        address: 0x52007000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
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
                pin: "PA4",
                signal: "CKIN",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CMD",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "D0",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "D1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "D2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "D3",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "CK",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "D4",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "CDIR",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "D5",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "D4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "D5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "D6",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "D7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "D0DIR",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "D6",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "CK",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "D0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "D1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "D2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "D3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "CMD",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "D123DIR",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "D7",
                af: Some(6),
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
                register: Some("CCIPR3"),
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
                pin: "PA13",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PA13",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA14",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PA14",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PA15",
                signal: "NSS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "RDY",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PB0",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PB2",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PB7",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PB8",
                signal: "SCK",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PC11",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "I2S_MCK",
                af: None,
            },
            PeripheralPin {
                pin: "PD2",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PD2",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PD6",
                signal: "MISO",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PD7",
                signal: "MOSI",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PE4",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PG10",
                signal: "NSS",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PI2",
                signal: "MOSI",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
                register: Some("CCIPR2"),
                field: Some("SPI23SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR1",
                field: "SPI2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "SPI2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PA11",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PA12",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PB12",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PB13",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PB14",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PB15",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "I2S_MCK",
                af: None,
            },
            PeripheralPin {
                pin: "PB9",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PB9",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "RDY",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC13",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PC13",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PC2",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PC3",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "I2S_MCK",
                af: None,
            },
            PeripheralPin {
                pin: "PD15",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PD15",
                signal: "NSS",
                af: None,
            },
            PeripheralPin {
                pin: "PD3",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PD3",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PF10",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PF4",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PF9",
                signal: "SCK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PH0",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PH0",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH1",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PH1",
                signal: "SCK",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
                register: Some("CCIPR2"),
                field: Some("SPI23SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR1",
                field: "SPI3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "SPI3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA0",
                signal: "RDY",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA13",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PA13",
                signal: "MOSI",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PB0",
                signal: "SCK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "MISO",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PB6",
                signal: "SCK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PB7",
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PC11",
                signal: "MISO",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PC12",
                signal: "MOSI",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PC3",
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PC5",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "I2S_MCK",
                af: None,
            },
            PeripheralPin {
                pin: "PD13",
                signal: "RDY",
                af: None,
            },
            PeripheralPin {
                pin: "PD6",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PD6",
                signal: "MISO",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PF2",
                signal: "MOSI",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PF7",
                signal: "SCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PG10",
                signal: "SCK",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
                register: Some("CCIPR3"),
                field: Some("SPI45SEL"),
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
                pin: "PB11",
                signal: "NSS",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "RDY",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "SCK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "MISO",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "RDY",
                af: None,
            },
            PeripheralPin {
                pin: "PD2",
                signal: "MOSI",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "NSS",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "MISO",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "MOSI",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "SCK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "SCK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "MISO",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "MOSI",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
                register: Some("CCIPR3"),
                field: Some("SPI45SEL"),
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
                pin: "PD10",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "NSS",
                af: None,
            },
            PeripheralPin {
                pin: "PD8",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF9",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        address: 0x58001400,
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
                register: Some("CCIPR4"),
                field: Some("SPI6SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "SPI6EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "SPI6RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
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
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA13",
                signal: "MOSI",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "MOSI",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "NSS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "SCK",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "MISO",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "SCK",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "MISO",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "MOSI",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "SCK",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        address: 0x58000400,
        registers: Some(PeripheralRegisters {
            kind: "syscfg",
            version: "h7p",
            block: "SYSCFG",
            ir: &syscfg::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "SYSCFGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "SYSCFGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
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
        address: 0x58004400,
        registers: None,
        rcc: None,
        power: None,
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "IN3",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "IN4",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "OUT3",
                af: None,
            },
            PeripheralPin {
                pin: "PB9",
                signal: "IN5",
                af: None,
            },
            PeripheralPin {
                pin: "PB9",
                signal: "OUT4",
                af: None,
            },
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
                pin: "PE3",
                signal: "OUT5",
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
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "CH3N",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "BKIN2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "CH1N",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "CH4N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "CH2N",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "BKIN",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "CH1N",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "CH3N",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "CH2N",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "CH3N",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "BKIN",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "CH3N",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "BKIN",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "CH3",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "BKIN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "BKIN",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "CH2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "CH1",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "CH2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "BKIN",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "ETR",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC13",
                signal: "BKIN",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC14",
                signal: "BKIN",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "CH3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "BKIN2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "CH4N",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "BKIN",
                af: None,
            },
            PeripheralPin {
                pin: "PD15",
                signal: "CH1",
                af: None,
            },
            PeripheralPin {
                pin: "PD3",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "BKIN",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "BKIN2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "CH3N",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "BKIN2",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "BKIN",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "CH4N",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "CH3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "CH1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PH0",
                signal: "CH3N",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PH1",
                signal: "ETR",
                af: Some(2),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
                signal: "DIR",
                interrupt: "TIM1_TRG_COM",
            },
            PeripheralInterrupt {
                signal: "IDX",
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
                register: "APB1ENR1",
                field: "TIM10EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "TIM10RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
                field: "TIM10LPEN",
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
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH1",
                signal: "CH1",
                af: Some(14),
            },
        ],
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
                register: "APB1ENR1",
                field: "TIM11EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "TIM11RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
                field: "TIM11LPEN",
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
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "CH1",
                af: Some(4),
            },
        ],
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
                register: "APB1ENR1",
                field: "TIM12EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "TIM12RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PB6",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "CH2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "CH2",
                af: Some(14),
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
                register: "APB1ENR1",
                field: "TIM13EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "TIM13RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA11",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH0",
                signal: "CH1",
                af: Some(14),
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
                register: "APB1ENR1",
                field: "TIM14EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "TIM14RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PB12",
                signal: "CH1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "CH1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "CH1",
                af: Some(4),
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
                pin: "PA1",
                signal: "CH1N",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA13",
                signal: "BKIN",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA14",
                signal: "CH1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "BKIN",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "CH1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "CH2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "BKIN",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "CH1N",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC15",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "BKIN",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "CH1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PI2",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
                pin: "PA12",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA14",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC14",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "BKIN",
                af: None,
            },
            PeripheralPin {
                pin: "PF2",
                signal: "CH1N",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
                pin: "PA10",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "CH1N",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "CH1N",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "BKIN",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC13",
                signal: "BKIN",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "CH1",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
                register: "APB1ENR1",
                field: "TIM2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "TIM2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA10",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "CH3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "CH4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "CH3",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "CH4",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "CH1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "ETR",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "CH4",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "CH1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "CH3",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "ETR",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "CH4",
                af: Some(10),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        name: "TIM20",
        address: 0x42000800,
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
                field: "TIM20EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "TIM20RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "TIM20LPEN",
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
                signal: "CH1N",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "CH1",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "BKIN",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "CH4N",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "CH3",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "CH4N",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "CH2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "CH2N",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "CH3",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "CH3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "ETR",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "ETR",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "CH3N",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "BKIN2",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "CH1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "CH2",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "CH1N",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "CH2N",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "CH3N",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "BKIN2",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "CH4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "CH3",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "CH1N",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "BKIN",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "BKIN",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "CH4",
                af: Some(9),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BRK",
                interrupt: "TIM20_BRK_TERR_IERR",
            },
            PeripheralInterrupt {
                signal: "CC",
                interrupt: "TIM20_CC",
            },
            PeripheralInterrupt {
                signal: "COM",
                interrupt: "TIM20_TRGI_COM_DIR_IDX",
            },
            PeripheralInterrupt {
                signal: "DIR",
                interrupt: "TIM20_TRGI_COM_DIR_IDX",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM20_BRK_TERR_IERR",
            },
            PeripheralInterrupt {
                signal: "IDX",
                interrupt: "TIM20_TRGI_COM_DIR_IDX",
            },
            PeripheralInterrupt {
                signal: "TRG",
                interrupt: "TIM20_TRGI_COM_DIR_IDX",
            },
            PeripheralInterrupt {
                signal: "UP",
                interrupt: "TIM20_UPD",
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
                register: "APB1ENR1",
                field: "TIM3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "TIM3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA13",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "CH3",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "ETR",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "CH4",
                af: Some(2),
            },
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
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "CH1",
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
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "CH4",
                af: Some(2),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
            block: "TIM_GP16",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR1",
                field: "TIM4EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "TIM4RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA14",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "ETR",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "CH2",
                af: None,
            },
            PeripheralPin {
                pin: "PD14",
                signal: "CH3",
                af: None,
            },
            PeripheralPin {
                pin: "PD15",
                signal: "CH4",
                af: None,
            },
            PeripheralPin {
                pin: "PD5",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "CH1",
                af: Some(2),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
                register: "APB1ENR1",
                field: "TIM5EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "TIM5RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA3",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "CH1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "CH2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "CH2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "CH4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH0",
                signal: "CH1",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
                register: "APB1ENR1",
                field: "TIM6EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "TIM6RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
                register: "APB1ENR1",
                field: "TIM7EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "TIM7RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
                pin: "PA0",
                signal: "BKIN",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "BKIN",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "CH1N",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA13",
                signal: "CH3N",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA14",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "BKIN",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CH4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "BKIN",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "CH2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "CH1N",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "ETR",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "CH2N",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "CH3N",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "BKIN2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "CH4",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "CH4N",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "CH1N",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "CH2N",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "CH1N",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "CH2N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CH2",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "CH1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "ETR",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "CH3",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "CH1N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "CH2N",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "CH3N",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC13",
                signal: "BKIN",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC15",
                signal: "BKIN",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "CH2",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "BKIN",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "CH1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "CH3",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "CH3",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "BKIN2",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "CH4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "ETR",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "BKIN",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "BKIN2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "ETR",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "CH4N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "CH2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PH0",
                signal: "CH3",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PH1",
                signal: "CH4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "BKIN2",
                af: Some(10),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
                signal: "DIR",
                interrupt: "TIM8_TRG_COM",
            },
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "TIM8_BRK",
            },
            PeripheralInterrupt {
                signal: "IDX",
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
                pin: "PA5",
                signal: "CH1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "CH1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "CH2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "CH1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "CH2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "CH2",
                af: Some(11),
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
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("USART234578SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR1",
                field: "UART4EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "UART4RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA10",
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
                pin: "PA2",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CTS",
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
                pin: "PC13",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC14",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC15",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF9",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("USART234578SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR1",
                field: "UART5EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "UART5RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA5",
                signal: "RX",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "TX",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "RX",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "TX",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "RTS",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "CTS",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC14",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC15",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "RTS",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "CTS",
                af: Some(9),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("USART234578SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR1",
                field: "UART7EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "UART7RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA12",
                signal: "TX",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "RX",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "TX",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "RX",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "TX",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "RX",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "TX",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "TX",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("USART234578SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR1",
                field: "UART8EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "UART8RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                pin: "PA14",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "CTS",
                af: None,
            },
            PeripheralPin {
                pin: "PD15",
                signal: "RTS",
                af: None,
            },
            PeripheralPin {
                pin: "PE2",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PI2",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("USART16910SEL"),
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
                pin: "PA8",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "CTS",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        address: 0x4000ec00,
        registers: Some(PeripheralRegisters {
            kind: "ucpd",
            version: "h5",
            block: "UCPD",
            ir: &ucpd::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR2",
                field: "UCPD1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR2",
                field: "UCPD1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR2",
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
                pin: "PA10",
                signal: "FRSTX2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "CC1",
                af: None,
            },
            PeripheralPin {
                pin: "PA9",
                signal: "CC2",
                af: None,
            },
            PeripheralPin {
                pin: "PB12",
                signal: "FRSTX1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "DBCC2",
                af: None,
            },
            PeripheralPin {
                pin: "PB6",
                signal: "DBCC1",
                af: None,
            },
            PeripheralPin {
                pin: "PC10",
                signal: "FRSTX1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "FRSTX2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "FRSTX2",
                af: Some(10),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        address: 0x8fff800,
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
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("USART16910SEL"),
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
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "CK",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "TX",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "RX",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "TX",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "RX",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "CTS",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "NSS",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH0",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PH1",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("USART16910SEL"),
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
                pin: "PA1",
                signal: "CK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "CTS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "NSS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "CTS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "NSS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "RTS",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "TX",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "RX",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "CK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "CTS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "RTS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "CK",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("USART234578SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR1",
                field: "USART2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "USART2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC14",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC15",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "TX",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("USART234578SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR1",
                field: "USART3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "USART3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "RX",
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
                pin: "PC7",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD12",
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
                pin: "PE15",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("USART16910SEL"),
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
                pin: "PA5",
                signal: "CTS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "NSS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "RTS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "TX",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "RX",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "CK",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "CK",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "CK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "RX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "TX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "CTS",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "NSS",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "RTS",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "RX",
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
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("HPDMA1"),
                request: None,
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
        name: "VREFBUF",
        address: 0x58003c00,
        registers: Some(PeripheralRegisters {
            kind: "vrefbuf",
            version: "v2a1",
            block: "VREFBUF",
            ir: &vrefbuf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK4",
            kernel_clock: Clock("PCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "APB4ENR",
                field: "VREFEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB4RSTR",
                field: "VREFRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB4LPENR",
                field: "VREFLPEN",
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
                register: "APB1ENR1",
                field: "WWDGEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LPENR1",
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
        address: 0x52005000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK5",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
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
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "CLK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "IO3",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "IO6",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "NCS1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "DQS0",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "NCS2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "NCS1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "CLK",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "NCLK",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "IO4",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "IO5",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "IO7",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "IO1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "IO2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "IO7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "IO6",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "IO0",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "IO5",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "IO4",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "IO6",
                af: None,
            },
            PeripheralPin {
                pin: "PD14",
                signal: "IO5",
                af: None,
            },
            PeripheralPin {
                pin: "PD15",
                signal: "IO4",
                af: None,
            },
            PeripheralPin {
                pin: "PD2",
                signal: "CLK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "NCLK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "IO3",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "IO2",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "IO1",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "IO0",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "NCLK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "NCS1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PH0",
                signal: "DQS0",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PH1",
                signal: "NCS2",
                af: Some(8),
            },
        ],
        dma_channels: &[PeripheralDmaChannel {
            signal: "GLOBAL",
            channel: None,
            dmamux: None,
            remap: &[],
            dma: Some("HPDMA1"),
            request: None,
        }],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "XSPI1",
        }],
        afio: None,
    },
];
pub(crate) static INTERRUPTS: &[Interrupt] = &[
    Interrupt {
        name: "PWR_PVD_AVD",
        number: 0,
    },
    Interrupt { name: "DTS", number: 2 },
    Interrupt {
        name: "IWDG",
        number: 3,
    },
    Interrupt {
        name: "WWDG",
        number: 4,
    },
    Interrupt { name: "RCC", number: 5 },
    Interrupt {
        name: "FLASH",
        number: 8,
    },
    Interrupt {
        name: "RAMECC",
        number: 9,
    },
    Interrupt {
        name: "FPU",
        number: 10,
    },
    Interrupt {
        name: "LSECSS",
        number: 12,
    },
    Interrupt {
        name: "TAMP",
        number: 13,
    },
    Interrupt {
        name: "CTI0",
        number: 14,
    },
    Interrupt {
        name: "CTI1",
        number: 15,
    },
    Interrupt {
        name: "EXTI0",
        number: 16,
    },
    Interrupt {
        name: "EXTI1",
        number: 17,
    },
    Interrupt {
        name: "EXTI2",
        number: 18,
    },
    Interrupt {
        name: "EXTI3",
        number: 19,
    },
    Interrupt {
        name: "EXTI4",
        number: 20,
    },
    Interrupt {
        name: "EXTI5",
        number: 21,
    },
    Interrupt {
        name: "EXTI6",
        number: 22,
    },
    Interrupt {
        name: "EXTI7",
        number: 23,
    },
    Interrupt {
        name: "EXTI8",
        number: 24,
    },
    Interrupt {
        name: "EXTI9",
        number: 25,
    },
    Interrupt {
        name: "EXTI10",
        number: 26,
    },
    Interrupt {
        name: "EXTI11",
        number: 27,
    },
    Interrupt {
        name: "EXTI12",
        number: 28,
    },
    Interrupt {
        name: "EXTI13",
        number: 29,
    },
    Interrupt {
        name: "EXTI14",
        number: 30,
    },
    Interrupt {
        name: "EXTI15",
        number: 31,
    },
    Interrupt {
        name: "RTC",
        number: 32,
    },
    Interrupt {
        name: "ADC2",
        number: 34,
    },
    Interrupt {
        name: "ADC4",
        number: 35,
    },
    Interrupt {
        name: "HASH",
        number: 36,
    },
    Interrupt {
        name: "RNG",
        number: 37,
    },
    Interrupt {
        name: "ADC1",
        number: 38,
    },
    Interrupt {
        name: "GPDMA1_CH0",
        number: 39,
    },
    Interrupt {
        name: "GPDMA1_CH1",
        number: 40,
    },
    Interrupt {
        name: "GPDMA1_CH2",
        number: 41,
    },
    Interrupt {
        name: "GPDMA1_CH3",
        number: 42,
    },
    Interrupt {
        name: "GPDMA1_CH4",
        number: 43,
    },
    Interrupt {
        name: "GPDMA1_CH5",
        number: 44,
    },
    Interrupt {
        name: "GPDMA1_CH6",
        number: 45,
    },
    Interrupt {
        name: "GPDMA1_CH7",
        number: 46,
    },
    Interrupt {
        name: "TIM1_BRK",
        number: 47,
    },
    Interrupt {
        name: "TIM1_UP",
        number: 48,
    },
    Interrupt {
        name: "TIM1_TRG_COM",
        number: 49,
    },
    Interrupt {
        name: "TIM1_CC",
        number: 50,
    },
    Interrupt {
        name: "TIM2",
        number: 51,
    },
    Interrupt {
        name: "TIM3",
        number: 52,
    },
    Interrupt {
        name: "TIM4",
        number: 53,
    },
    Interrupt {
        name: "TIM5",
        number: 54,
    },
    Interrupt {
        name: "TIM6",
        number: 55,
    },
    Interrupt {
        name: "TIM7",
        number: 56,
    },
    Interrupt {
        name: "TIM9",
        number: 57,
    },
    Interrupt {
        name: "SPI1",
        number: 58,
    },
    Interrupt {
        name: "SPI2",
        number: 59,
    },
    Interrupt {
        name: "SPI3",
        number: 60,
    },
    Interrupt {
        name: "SPI4",
        number: 61,
    },
    Interrupt {
        name: "SPI5",
        number: 62,
    },
    Interrupt {
        name: "SPI6",
        number: 63,
    },
    Interrupt {
        name: "HPDMA1_CH0",
        number: 64,
    },
    Interrupt {
        name: "HPDMA1_CH1",
        number: 65,
    },
    Interrupt {
        name: "HPDMA1_CH2",
        number: 66,
    },
    Interrupt {
        name: "HPDMA1_CH3",
        number: 67,
    },
    Interrupt {
        name: "HPDMA1_CH4",
        number: 68,
    },
    Interrupt {
        name: "HPDMA1_CH5",
        number: 69,
    },
    Interrupt {
        name: "HPDMA1_CH6",
        number: 70,
    },
    Interrupt {
        name: "HPDMA1_CH7",
        number: 71,
    },
    Interrupt {
        name: "TIM8_BRK",
        number: 72,
    },
    Interrupt {
        name: "TIM8_UP",
        number: 73,
    },
    Interrupt {
        name: "TIM8_TRG_COM",
        number: 74,
    },
    Interrupt {
        name: "TIM8_CC",
        number: 75,
    },
    Interrupt {
        name: "I2C1_EV",
        number: 76,
    },
    Interrupt {
        name: "I2C1_ERR",
        number: 77,
    },
    Interrupt {
        name: "I2C2_EV",
        number: 78,
    },
    Interrupt {
        name: "I2C2_ERR",
        number: 79,
    },
    Interrupt {
        name: "I2C3_EV",
        number: 80,
    },
    Interrupt {
        name: "I2C3_ERR",
        number: 81,
    },
    Interrupt {
        name: "USART1",
        number: 82,
    },
    Interrupt {
        name: "USART2",
        number: 83,
    },
    Interrupt {
        name: "USART3",
        number: 84,
    },
    Interrupt {
        name: "UART4",
        number: 85,
    },
    Interrupt {
        name: "UART5",
        number: 86,
    },
    Interrupt {
        name: "UART7",
        number: 87,
    },
    Interrupt {
        name: "UART8",
        number: 88,
    },
    Interrupt {
        name: "I3C1_EV",
        number: 89,
    },
    Interrupt {
        name: "I3C1_ERR",
        number: 90,
    },
    Interrupt {
        name: "FMAC1",
        number: 92,
    },
    Interrupt {
        name: "CORDIC",
        number: 93,
    },
    Interrupt {
        name: "ADC3",
        number: 94,
    },
    Interrupt {
        name: "TIM20_BRK_TERR_IERR",
        number: 95,
    },
    Interrupt {
        name: "TIM20_UPD",
        number: 96,
    },
    Interrupt {
        name: "TIM20_TRGI_COM_DIR_IDX",
        number: 97,
    },
    Interrupt {
        name: "TIM20_CC",
        number: 98,
    },
    Interrupt {
        name: "TIM10",
        number: 99,
    },
    Interrupt {
        name: "TIM11",
        number: 100,
    },
    Interrupt {
        name: "I3C1_WKUP",
        number: 101,
    },
    Interrupt {
        name: "NPU_IT0",
        number: 102,
    },
    Interrupt {
        name: "NPU_IT1",
        number: 103,
    },
    Interrupt {
        name: "NPU_IT2",
        number: 104,
    },
    Interrupt {
        name: "XSPI1",
        number: 105,
    },
    Interrupt {
        name: "HSP1",
        number: 106,
    },
    Interrupt {
        name: "FMC",
        number: 107,
    },
    Interrupt {
        name: "SDMMC1",
        number: 108,
    },
    Interrupt {
        name: "HSP1_ERR",
        number: 109,
    },
    Interrupt {
        name: "HSP1_EVT",
        number: 110,
    },
    Interrupt {
        name: "HSP1_FWEVT",
        number: 111,
    },
    Interrupt {
        name: "USB_OTG_FS",
        number: 112,
    },
    Interrupt {
        name: "TIM12",
        number: 113,
    },
    Interrupt {
        name: "TIM13",
        number: 114,
    },
    Interrupt {
        name: "TIM14",
        number: 115,
    },
    Interrupt {
        name: "TIM15",
        number: 116,
    },
    Interrupt {
        name: "TIM16",
        number: 117,
    },
    Interrupt {
        name: "TIM17",
        number: 118,
    },
    Interrupt {
        name: "LPTIM1",
        number: 119,
    },
    Interrupt {
        name: "LPTIM2",
        number: 120,
    },
    Interrupt {
        name: "LPTIM3",
        number: 121,
    },
    Interrupt {
        name: "LPTIM4",
        number: 122,
    },
    Interrupt {
        name: "LPTIM5",
        number: 123,
    },
    Interrupt {
        name: "UART9",
        number: 124,
    },
    Interrupt {
        name: "USART10",
        number: 125,
    },
    Interrupt {
        name: "ADF1_FLT0",
        number: 126,
    },
    Interrupt {
        name: "CRS",
        number: 127,
    },
    Interrupt {
        name: "UCPD1",
        number: 128,
    },
    Interrupt {
        name: "WKUP5_8",
        number: 129,
    },
    Interrupt {
        name: "USART6",
        number: 130,
    },
    Interrupt {
        name: "LPUART1",
        number: 131,
    },
    Interrupt {
        name: "WKUP1_4",
        number: 132,
    },
    Interrupt {
        name: "GPDMA1_CH8",
        number: 133,
    },
    Interrupt {
        name: "GPDMA1_CH9",
        number: 134,
    },
    Interrupt {
        name: "GPDMA1_CH10",
        number: 135,
    },
    Interrupt {
        name: "GPDMA1_CH11",
        number: 136,
    },
    Interrupt {
        name: "GPDMA1_CH12",
        number: 137,
    },
    Interrupt {
        name: "GPDMA1_CH13",
        number: 138,
    },
    Interrupt {
        name: "GPDMA1_CH14",
        number: 139,
    },
    Interrupt {
        name: "GPDMA1_CH15",
        number: 140,
    },
    Interrupt {
        name: "HPDMA1_CH8",
        number: 141,
    },
    Interrupt {
        name: "HPDMA1_CH9",
        number: 142,
    },
    Interrupt {
        name: "HPDMA1_CH10",
        number: 143,
    },
    Interrupt {
        name: "HPDMA1_CH11",
        number: 144,
    },
    Interrupt {
        name: "HPDMA1_CH12",
        number: 145,
    },
    Interrupt {
        name: "HPDMA1_CH13",
        number: 146,
    },
    Interrupt {
        name: "HPDMA1_CH14",
        number: 147,
    },
    Interrupt {
        name: "HPDMA1_CH15",
        number: 148,
    },
    Interrupt {
        name: "FDCAN3_IT0",
        number: 150,
    },
    Interrupt {
        name: "FDCAN3_IT1",
        number: 151,
    },
    Interrupt {
        name: "FDCAN1_IT0",
        number: 152,
    },
    Interrupt {
        name: "FDCAN1_IT1",
        number: 153,
    },
    Interrupt {
        name: "FDCAN2_IT0",
        number: 154,
    },
    Interrupt {
        name: "FDCAN2_IT1",
        number: 155,
    },
    Interrupt {
        name: "DAC1",
        number: 156,
    },
    Interrupt {
        name: "DAC2",
        number: 157,
    },
    Interrupt {
        name: "DAC3",
        number: 158,
    },
    Interrupt {
        name: "DAC4",
        number: 159,
    },
    Interrupt {
        name: "COMP1",
        number: 160,
    },
    Interrupt {
        name: "COMP2",
        number: 161,
    },
    Interrupt {
        name: "COMP3",
        number: 162,
    },
    Interrupt {
        name: "COMP4",
        number: 163,
    },
    Interrupt {
        name: "HRTIM1_M",
        number: 164,
    },
    Interrupt {
        name: "HRTIM1_TIMA",
        number: 165,
    },
    Interrupt {
        name: "HRTIM1_TIMB",
        number: 166,
    },
    Interrupt {
        name: "HRTIM1_TIMC",
        number: 167,
    },
    Interrupt {
        name: "HRTIM1_TIMD",
        number: 168,
    },
    Interrupt {
        name: "HRTIM1_TIME",
        number: 169,
    },
    Interrupt {
        name: "HRTIM1_TIMF",
        number: 170,
    },
    Interrupt {
        name: "HRTIM1_FLT",
        number: 171,
    },
    Interrupt {
        name: "HRTIM2_M",
        number: 172,
    },
    Interrupt {
        name: "HRTIM2_TIMA",
        number: 173,
    },
    Interrupt {
        name: "HRTIM2_TIMB",
        number: 174,
    },
    Interrupt {
        name: "HRTIM2_TIMC",
        number: 175,
    },
    Interrupt {
        name: "HRTIM2_TIMD",
        number: 176,
    },
    Interrupt {
        name: "HRTIM2_TIME",
        number: 177,
    },
    Interrupt {
        name: "HRTIM2_TIMF",
        number: 178,
    },
    Interrupt {
        name: "HRTIM2_FLT",
        number: 179,
    },
    Interrupt {
        name: "COMP5",
        number: 180,
    },
    Interrupt {
        name: "COMP6",
        number: 181,
    },
    Interrupt {
        name: "COMP7",
        number: 182,
    },
    Interrupt {
        name: "COMP8",
        number: 183,
    },
];
pub(crate) static DMA_CHANNELS: &[DmaChannel] = &[
    DmaChannel {
        name: "GPDMA1_CH0",
        dma: "GPDMA1",
        channel: 0,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH1",
        dma: "GPDMA1",
        channel: 1,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH2",
        dma: "GPDMA1",
        channel: 2,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH3",
        dma: "GPDMA1",
        channel: 3,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH4",
        dma: "GPDMA1",
        channel: 4,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH5",
        dma: "GPDMA1",
        channel: 5,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH6",
        dma: "GPDMA1",
        channel: 6,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH7",
        dma: "GPDMA1",
        channel: 7,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH8",
        dma: "GPDMA1",
        channel: 8,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH9",
        dma: "GPDMA1",
        channel: 9,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH10",
        dma: "GPDMA1",
        channel: 10,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH11",
        dma: "GPDMA1",
        channel: 11,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH12",
        dma: "GPDMA1",
        channel: 12,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH13",
        dma: "GPDMA1",
        channel: 13,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH14",
        dma: "GPDMA1",
        channel: 14,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "GPDMA1_CH15",
        dma: "GPDMA1",
        channel: 15,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH0",
        dma: "HPDMA1",
        channel: 0,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH1",
        dma: "HPDMA1",
        channel: 1,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH2",
        dma: "HPDMA1",
        channel: 2,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH3",
        dma: "HPDMA1",
        channel: 3,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH4",
        dma: "HPDMA1",
        channel: 4,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH5",
        dma: "HPDMA1",
        channel: 5,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH6",
        dma: "HPDMA1",
        channel: 6,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH7",
        dma: "HPDMA1",
        channel: 7,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH8",
        dma: "HPDMA1",
        channel: 8,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH9",
        dma: "HPDMA1",
        channel: 9,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH10",
        dma: "HPDMA1",
        channel: 10,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH11",
        dma: "HPDMA1",
        channel: 11,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH12",
        dma: "HPDMA1",
        channel: 12,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH13",
        dma: "HPDMA1",
        channel: 13,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH14",
        dma: "HPDMA1",
        channel: 14,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "HPDMA1_CH15",
        dma: "HPDMA1",
        channel: 15,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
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
    Pin { name: "PE2" },
    Pin { name: "PE3" },
    Pin { name: "PE4" },
    Pin { name: "PE5" },
    Pin { name: "PE6" },
    Pin { name: "PE7" },
    Pin { name: "PE12" },
    Pin { name: "PE13" },
    Pin { name: "PE14" },
    Pin { name: "PE15" },
    Pin { name: "PF2" },
    Pin { name: "PF4" },
    Pin { name: "PF7" },
    Pin { name: "PF9" },
    Pin { name: "PF10" },
    Pin { name: "PF15" },
    Pin { name: "PG10" },
    Pin { name: "PH0" },
    Pin { name: "PH1" },
    Pin { name: "PI2" },
];
#[path = "../registers/adccommon_v4.rs"]
pub mod adccommon;
#[path = "../registers/cordic_v1.rs"]
pub mod cordic;
#[path = "../registers/crc_v3_h5_ef.rs"]
pub mod crc;
#[path = "../registers/crs_v1.rs"]
pub mod crs;
#[path = "../registers/dbgmcu_h7rs.rs"]
pub mod dbgmcu;
#[path = "../registers/dts_v1.rs"]
pub mod dts;
#[path = "../registers/exti_h7.rs"]
pub mod exti;
#[path = "../registers/fdcanram_v1.rs"]
pub mod fdcanram;
#[path = "../registers/flash_v5_h7p.rs"]
pub mod flash;
#[path = "../registers/fmc_v3x1.rs"]
pub mod fmc;
#[path = "../registers/gpdma_v1.rs"]
pub mod gpdma;
#[path = "../registers/gpio_v2.rs"]
pub mod gpio;
#[path = "../registers/hash_v3.rs"]
pub mod hash;
#[path = "../registers/hrtim_g5.rs"]
pub mod hrtim;
#[path = "../registers/i2c_v3.rs"]
pub mod i2c;
#[path = "../registers/iwdg_v3.rs"]
pub mod iwdg;
#[path = "../registers/lptim_v2a.rs"]
pub mod lptim;
#[path = "../registers/pwr_h7p.rs"]
pub mod pwr;
#[path = "../registers/rcc_h7p.rs"]
pub mod rcc;
#[path = "../registers/rng_v4.rs"]
pub mod rng;
#[path = "../registers/spi_v5_i2s.rs"]
pub mod spi;
#[path = "../registers/syscfg_h7p.rs"]
pub mod syscfg;
#[path = "../registers/timer_v2.rs"]
pub mod timer;
#[path = "../registers/ucpd_h5.rs"]
pub mod ucpd;
#[path = "../registers/uid_v1.rs"]
pub mod uid;
#[path = "../registers/vrefbuf_v2a1.rs"]
pub mod vrefbuf;
#[path = "../registers/wwdg_v2.rs"]
pub mod wwdg;
