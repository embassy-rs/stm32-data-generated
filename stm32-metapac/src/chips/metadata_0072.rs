
pub(crate) static PERIPHERALS: &[Peripheral] = &[
    Peripheral {
        name: "ADC1",
        address: 0x42028000,
        registers: Some(PeripheralRegisters {
            kind: "adc",
            version: "v3_c5",
            block: "ADC",
            ir: &adc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("ADCDACSEL"),
                prescaler: Some(PeripheralRccRegister {
                    register: "CCIPR2",
                    field: "ADCDACPRE",
                }),
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "ADC12EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "ADC12RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "ADC12LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "IN0",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "IN1",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "IN2",
                af: None,
            },
            PeripheralPin {
                pin: "PA3",
                signal: "IN3",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "IN4",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "IN5",
                af: None,
            },
            PeripheralPin {
                pin: "PA6",
                signal: "IN6",
                af: None,
            },
            PeripheralPin {
                pin: "PA7",
                signal: "IN7",
                af: None,
            },
            PeripheralPin {
                pin: "PC0",
                signal: "IN8",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "IN9",
                af: None,
            },
            PeripheralPin {
                pin: "PC2",
                signal: "IN10",
                af: None,
            },
            PeripheralPin {
                pin: "PC3",
                signal: "IN11",
                af: None,
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "ADC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(0),
            },
            PeripheralDmaChannel {
                signal: "ADC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(0),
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
        address: 0x42028300,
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
        address: 0x42028100,
        registers: Some(PeripheralRegisters {
            kind: "adc",
            version: "v3_c5",
            block: "ADC",
            ir: &adc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("ADCDACSEL"),
                prescaler: Some(PeripheralRccRegister {
                    register: "CCIPR2",
                    field: "ADCDACPRE",
                }),
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "ADC12EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "ADC12RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "ADC12LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "IN0",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "IN1",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "IN2",
                af: None,
            },
            PeripheralPin {
                pin: "PA3",
                signal: "IN3",
                af: None,
            },
            PeripheralPin {
                pin: "PB0",
                signal: "IN6",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "IN7",
                af: None,
            },
            PeripheralPin {
                pin: "PB2",
                signal: "IN8",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "IN9",
                af: None,
            },
            PeripheralPin {
                pin: "PC2",
                signal: "IN10",
                af: None,
            },
            PeripheralPin {
                pin: "PC3",
                signal: "IN11",
                af: None,
            },
            PeripheralPin {
                pin: "PC4",
                signal: "IN4",
                af: None,
            },
            PeripheralPin {
                pin: "PC5",
                signal: "IN5",
                af: None,
            },
            PeripheralPin {
                pin: "PH4",
                signal: "IN12",
                af: None,
            },
            PeripheralPin {
                pin: "PH5",
                signal: "IN13",
                af: None,
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "ADC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(1),
            },
            PeripheralDmaChannel {
                signal: "ADC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(1),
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
        address: 0x4202d800,
        registers: Some(PeripheralRegisters {
            kind: "adc",
            version: "v3_c5",
            block: "ADC",
            ir: &adc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("ADCDACSEL"),
                prescaler: Some(PeripheralRccRegister {
                    register: "CCIPR2",
                    field: "ADCDACPRE",
                }),
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "ADC3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "ADC3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "ADC3LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB0",
                signal: "IN0",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "IN1",
                af: None,
            },
            PeripheralPin {
                pin: "PB2",
                signal: "IN2",
                af: None,
            },
            PeripheralPin {
                pin: "PE10",
                signal: "IN6",
                af: None,
            },
            PeripheralPin {
                pin: "PE11",
                signal: "IN7",
                af: None,
            },
            PeripheralPin {
                pin: "PE12",
                signal: "IN8",
                af: None,
            },
            PeripheralPin {
                pin: "PE13",
                signal: "IN9",
                af: None,
            },
            PeripheralPin {
                pin: "PE14",
                signal: "IN10",
                af: None,
            },
            PeripheralPin {
                pin: "PE15",
                signal: "IN11",
                af: None,
            },
            PeripheralPin {
                pin: "PE7",
                signal: "IN3",
                af: None,
            },
            PeripheralPin {
                pin: "PE8",
                signal: "IN4",
                af: None,
            },
            PeripheralPin {
                pin: "PE9",
                signal: "IN5",
                af: None,
            },
            PeripheralPin {
                pin: "PH4",
                signal: "IN12",
                af: None,
            },
            PeripheralPin {
                pin: "PH5",
                signal: "IN13",
                af: None,
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "ADC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(79),
            },
            PeripheralDmaChannel {
                signal: "ADC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(79),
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
        name: "ADC3_COMMON",
        address: 0x4202db00,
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
        name: "AES",
        address: 0x420c0000,
        registers: Some(PeripheralRegisters {
            kind: "aes",
            version: "v3b",
            block: "AES",
            ir: &aes::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "AESEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "AESRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "AESLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "OUT",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(61),
            },
            PeripheralDmaChannel {
                signal: "OUT",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(61),
            },
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(62),
            },
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(62),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "AES",
        }],
        afio: None,
    },
    Peripheral {
        name: "CCB",
        address: 0x420c7c00,
        registers: Some(PeripheralRegisters {
            kind: "ccb",
            version: "v1",
            block: "CCB",
            ir: &ccb::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "CCBEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "CCBRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "CCBLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "COMP1",
        address: 0x40004000,
        registers: Some(PeripheralRegisters {
            kind: "comp",
            version: "c5",
            block: "COMP",
            ir: &comp::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1HENR",
                field: "COMPEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1HRSTR",
                field: "COMPRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1HLPENR",
                field: "COMPLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop1,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PA13",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "INM3",
                af: None,
            },
            PeripheralPin {
                pin: "PB0",
                signal: "INP2",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "INM2",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "INP3",
                af: None,
            },
            PeripheralPin {
                pin: "PC4",
                signal: "INM1",
                af: None,
            },
            PeripheralPin {
                pin: "PC5",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "OUT",
                af: Some(14),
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
        name: "CORDIC",
        address: 0x40023800,
        registers: Some(PeripheralRegisters {
            kind: "cordic",
            version: "v1",
            block: "CORDIC",
            ir: &cordic::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "CORDICEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "CORDICRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "CORDICLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(55),
            },
            PeripheralDmaChannel {
                signal: "RD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(55),
            },
            PeripheralDmaChannel {
                signal: "WR",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(56),
            },
            PeripheralDmaChannel {
                signal: "WR",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(56),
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
        address: 0x40023000,
        registers: Some(PeripheralRegisters {
            kind: "crc",
            version: "v3_h5_ef",
            block: "CRC",
            ir: &crc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "CRCEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "CRCRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "CRCLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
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
        address: 0x40006000,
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
                register: "APB1LENR",
                field: "CRSEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "CRSRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "CRSLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[PeripheralPin {
            pin: "PB3",
            signal: "SYNC",
            af: Some(10),
        }],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "DAC1",
        address: 0x42028400,
        registers: Some(PeripheralRegisters {
            kind: "dac",
            version: "v8",
            block: "DAC",
            ir: &dac::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("ADCDACSEL"),
                prescaler: Some(PeripheralRccRegister {
                    register: "CCIPR2",
                    field: "ADCDACPRE",
                }),
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "DAC1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "DAC1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "DAC1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[PeripheralPin {
            pin: "PA4",
            signal: "OUT1",
            af: None,
        }],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(73),
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(73),
            },
        ],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "CHX_TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "SOFTWARE",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "TIM1_TRGO",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "TIM2_TRGO",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "TIM5_TRGO",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "TIM6_TRGO",
                },
                PeripheralTriggerSource {
                    value: 7,
                    source: "TIM7_TRGO",
                },
                PeripheralTriggerSource {
                    value: 8,
                    source: "TIM8_TRGO",
                },
                PeripheralTriggerSource {
                    value: 9,
                    source: "TIM12_TRGO",
                },
                PeripheralTriggerSource {
                    value: 10,
                    source: "TIM15_TRGO",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 12,
                    source: "EXTI9_TRG",
                },
            ],
        }],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "DAC1",
        }],
        afio: None,
    },
    Peripheral {
        name: "DBGMCU",
        address: 0x44024000,
        registers: Some(PeripheralRegisters {
            kind: "dbgmcu",
            version: "c5",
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
        name: "ETH1",
        address: 0x40028000,
        registers: Some(PeripheralRegisters {
            kind: "eth",
            version: "v2b",
            block: "ETH",
            ir: &eth::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("ETH1CLKSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "ETH1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "ETH1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "ETH1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "CRS",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "REF_CLK",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "RX_CLK",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "CLK",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "PHY_INTN",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "MDIO",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "COL",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "TX_EN",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "CRS_DV",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "RX_DV",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "TX_ER",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "RXD2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "RXD3",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "RX_ER",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "TXD0",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "TX_EN",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "TXD1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "RXD0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "MDC",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "MDIO",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "PPS_OUT",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "TX_ER",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "TXD3",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "MDC",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "TXD0",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "PPS_OUT",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "TXD2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "TX_CLK",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "RXD0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "RXD1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "CRS_DV",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "RX_DV",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "CRS",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "PTP_AUX_TS",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "CLK",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "CRS",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "RXD0",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "MDIO",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "TXD3",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "RXD0",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "RXD1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "CLK",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "TX_ER",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "MDC",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "TX_EN",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "TXD1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "TXD0",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "TXD1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "RX_ER",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "PPS_OUT",
                af: Some(10),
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
                interrupt: "ETH1_WKUP",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "EXTI",
        address: 0x44022000,
        registers: Some(PeripheralRegisters {
            kind: "exti",
            version: "h50",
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
        address: 0x4000a400,
        registers: Some(PeripheralRegisters {
            kind: "can",
            version: "fdcan_v1",
            block: "FDCAN",
            ir: &can::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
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
            idle_deepest_mode: PowerMode::Stop1,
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
                pin: "PB7",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC13",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC14",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "RX",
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
        address: 0x4000a800,
        registers: Some(PeripheralRegisters {
            kind: "can",
            version: "fdcan_v1",
            block: "FDCAN",
            ir: &can::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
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
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA10",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "RX",
                af: Some(9),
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
        name: "FLASH",
        address: 0x40022000,
        registers: Some(PeripheralRegisters {
            kind: "flash",
            version: "v5_c5",
            block: "FLASH",
            ir: &flash::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "FLASHEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "FLASHLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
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
        name: "GPIOA",
        address: 0x42020000,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "GPIOAEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "GPIOARST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "GPIOALPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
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
        address: 0x42020400,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "GPIOBEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "GPIOBRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "GPIOBLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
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
        address: 0x42020800,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "GPIOCEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "GPIOCRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "GPIOCLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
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
        address: 0x42020c00,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "GPIODEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "GPIODRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "GPIODLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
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
        address: 0x42021000,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "GPIOEEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "GPIOERST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "GPIOELPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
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
        address: 0x42021400,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "GPIOFEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "GPIOFRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "GPIOFLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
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
        address: 0x42021800,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "GPIOGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "GPIOGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "GPIOGLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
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
        address: 0x42021c00,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "GPIOHEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "GPIOHRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "GPIOHLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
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
        address: 0x420c0400,
        registers: Some(PeripheralRegisters {
            kind: "hash",
            version: "v3",
            block: "HASH",
            ir: &hash::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "HASHEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "HASHRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "HASHLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(63),
            },
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(63),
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
            active_deepest_mode: PowerMode::Stop0,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA8",
                signal: "SCL",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "SMBA",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "SDA",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH0",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH1",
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
                dma: Some("LPDMA1"),
                request: Some(10),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(10),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(11),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(11),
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
            active_deepest_mode: PowerMode::Stop0,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA11",
                signal: "SCL",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "SDA",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "SCL",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "SDA",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF2",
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
                dma: Some("LPDMA1"),
                request: Some(64),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(64),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(65),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(65),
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
        name: "I3C1",
        address: 0x40005c00,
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
                register: Some("CCIPR2"),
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
            active_deepest_mode: PowerMode::Stop0,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA8",
                signal: "SDA",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "SCL",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "SCL",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "SDA",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "SCL",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "SDA",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "SCL",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "SDA",
                af: Some(3),
            },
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
                pin: "PD12",
                signal: "SCL",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "SDA",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "SDA",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "SCL",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "SDA",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "SCL",
                af: Some(3),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(57),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(57),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(58),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(58),
            },
            PeripheralDmaChannel {
                signal: "TC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(59),
            },
            PeripheralDmaChannel {
                signal: "TC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(59),
            },
            PeripheralDmaChannel {
                signal: "RS",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(60),
            },
            PeripheralDmaChannel {
                signal: "RS",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(60),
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
        ],
        afio: None,
    },
    Peripheral {
        name: "ICACHE",
        address: 0x40030400,
        registers: Some(PeripheralRegisters {
            kind: "icache",
            version: "v1_4crr",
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
        address: 0x40003000,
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
        name: "LPDMA1",
        address: 0x40020000,
        registers: Some(PeripheralRegisters {
            kind: "lpdma",
            version: "v1",
            block: "LPDMA",
            ir: &lpdma::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "LPDMA1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "LPDMA1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "LPDMA1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "EXTI0_TRG",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "EXTI1_TRG",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "EXTI2_TRG",
                },
                PeripheralTriggerSource {
                    value: 3,
                    source: "EXTI3_TRG",
                },
                PeripheralTriggerSource {
                    value: 4,
                    source: "EXTI4_TRG",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "EXTI5_TRG",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "EXTI6_TRG",
                },
                PeripheralTriggerSource {
                    value: 7,
                    source: "EXTI7_TRG",
                },
                PeripheralTriggerSource {
                    value: 8,
                    source: "TAMP_TRG1",
                },
                PeripheralTriggerSource {
                    value: 9,
                    source: "TAMP_TRG2",
                },
                PeripheralTriggerSource {
                    value: 10,
                    source: "TAMP_TRG3",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 12,
                    source: "LPTIM1_CH2",
                },
                PeripheralTriggerSource {
                    value: 13,
                    source: "RTC_ALRA_TRG",
                },
                PeripheralTriggerSource {
                    value: 14,
                    source: "RTC_ALRB_TRG",
                },
                PeripheralTriggerSource {
                    value: 15,
                    source: "RTC_WUT_TRG",
                },
                PeripheralTriggerSource {
                    value: 16,
                    source: "TIM2_TRGO",
                },
                PeripheralTriggerSource {
                    value: 17,
                    source: "TIM15_TRGO",
                },
                PeripheralTriggerSource {
                    value: 18,
                    source: "COMP1_OUT",
                },
                PeripheralTriggerSource {
                    value: 19,
                    source: "EVENTOUT",
                },
                PeripheralTriggerSource {
                    value: 20,
                    source: "LPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 21,
                    source: "LPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 22,
                    source: "LPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 23,
                    source: "LPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 24,
                    source: "LPDMA1_CH4_TC",
                },
                PeripheralTriggerSource {
                    value: 25,
                    source: "LPDMA1_CH5_TC",
                },
                PeripheralTriggerSource {
                    value: 26,
                    source: "LPDMA1_CH6_TC",
                },
                PeripheralTriggerSource {
                    value: 27,
                    source: "LPDMA1_CH7_TC",
                },
                PeripheralTriggerSource {
                    value: 28,
                    source: "LPDMA2_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 29,
                    source: "LPDMA2_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 30,
                    source: "LPDMA2_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 31,
                    source: "LPDMA2_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 32,
                    source: "LPDMA2_CH4_TC",
                },
                PeripheralTriggerSource {
                    value: 33,
                    source: "LPDMA2_CH5_TC",
                },
                PeripheralTriggerSource {
                    value: 34,
                    source: "LPDMA2_CH6_TC",
                },
                PeripheralTriggerSource {
                    value: 35,
                    source: "LPDMA2_CH7_TC",
                },
            ],
        }],
        interrupts: &[
            PeripheralInterrupt {
                signal: "CH0",
                interrupt: "LPDMA1_CH0",
            },
            PeripheralInterrupt {
                signal: "CH1",
                interrupt: "LPDMA1_CH1",
            },
            PeripheralInterrupt {
                signal: "CH2",
                interrupt: "LPDMA1_CH2",
            },
            PeripheralInterrupt {
                signal: "CH3",
                interrupt: "LPDMA1_CH3",
            },
            PeripheralInterrupt {
                signal: "CH4",
                interrupt: "LPDMA1_CH4",
            },
            PeripheralInterrupt {
                signal: "CH5",
                interrupt: "LPDMA1_CH5",
            },
            PeripheralInterrupt {
                signal: "CH6",
                interrupt: "LPDMA1_CH6",
            },
            PeripheralInterrupt {
                signal: "CH7",
                interrupt: "LPDMA1_CH7",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "LPDMA2",
        address: 0x40021000,
        registers: Some(PeripheralRegisters {
            kind: "lpdma",
            version: "v1",
            block: "LPDMA",
            ir: &lpdma::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "LPDMA2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "LPDMA2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "LPDMA2LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "EXTI0_TRG",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "EXTI1_TRG",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "EXTI2_TRG",
                },
                PeripheralTriggerSource {
                    value: 3,
                    source: "EXTI3_TRG",
                },
                PeripheralTriggerSource {
                    value: 4,
                    source: "EXTI4_TRG",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "EXTI5_TRG",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "EXTI6_TRG",
                },
                PeripheralTriggerSource {
                    value: 7,
                    source: "EXTI7_TRG",
                },
                PeripheralTriggerSource {
                    value: 8,
                    source: "TAMP_TRG1",
                },
                PeripheralTriggerSource {
                    value: 9,
                    source: "TAMP_TRG2",
                },
                PeripheralTriggerSource {
                    value: 10,
                    source: "TAMP_TRG3",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 12,
                    source: "LPTIM1_CH2",
                },
                PeripheralTriggerSource {
                    value: 13,
                    source: "RTC_ALRA_TRG",
                },
                PeripheralTriggerSource {
                    value: 14,
                    source: "RTC_ALRB_TRG",
                },
                PeripheralTriggerSource {
                    value: 15,
                    source: "RTC_WUT_TRG",
                },
                PeripheralTriggerSource {
                    value: 16,
                    source: "TIM2_TRGO",
                },
                PeripheralTriggerSource {
                    value: 17,
                    source: "TIM15_TRGO",
                },
                PeripheralTriggerSource {
                    value: 18,
                    source: "COMP1_OUT",
                },
                PeripheralTriggerSource {
                    value: 19,
                    source: "EVENTOUT",
                },
                PeripheralTriggerSource {
                    value: 20,
                    source: "LPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 21,
                    source: "LPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 22,
                    source: "LPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 23,
                    source: "LPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 24,
                    source: "LPDMA1_CH4_TC",
                },
                PeripheralTriggerSource {
                    value: 25,
                    source: "LPDMA1_CH5_TC",
                },
                PeripheralTriggerSource {
                    value: 26,
                    source: "LPDMA1_CH6_TC",
                },
                PeripheralTriggerSource {
                    value: 27,
                    source: "LPDMA1_CH7_TC",
                },
                PeripheralTriggerSource {
                    value: 28,
                    source: "LPDMA2_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 29,
                    source: "LPDMA2_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 30,
                    source: "LPDMA2_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 31,
                    source: "LPDMA2_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 32,
                    source: "LPDMA2_CH4_TC",
                },
                PeripheralTriggerSource {
                    value: 33,
                    source: "LPDMA2_CH5_TC",
                },
                PeripheralTriggerSource {
                    value: 34,
                    source: "LPDMA2_CH6_TC",
                },
                PeripheralTriggerSource {
                    value: 35,
                    source: "LPDMA2_CH7_TC",
                },
            ],
        }],
        interrupts: &[
            PeripheralInterrupt {
                signal: "CH0",
                interrupt: "LPDMA2_CH0",
            },
            PeripheralInterrupt {
                signal: "CH1",
                interrupt: "LPDMA2_CH1",
            },
            PeripheralInterrupt {
                signal: "CH2",
                interrupt: "LPDMA2_CH2",
            },
            PeripheralInterrupt {
                signal: "CH3",
                interrupt: "LPDMA2_CH3",
            },
            PeripheralInterrupt {
                signal: "CH4",
                interrupt: "LPDMA2_CH4",
            },
            PeripheralInterrupt {
                signal: "CH5",
                interrupt: "LPDMA2_CH5",
            },
            PeripheralInterrupt {
                signal: "CH6",
                interrupt: "LPDMA2_CH6",
            },
            PeripheralInterrupt {
                signal: "CH7",
                interrupt: "LPDMA2_CH7",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "LPTIM1",
        address: 0x44004400,
        registers: Some(PeripheralRegisters {
            kind: "lptim",
            version: "v2a",
            block: "LPTIM",
            ir: &lptim::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("LPTIM1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB3ENR",
                field: "LPTIM1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB3RSTR",
                field: "LPTIM1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
                field: "LPTIM1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop1,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA1",
                signal: "IN1",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "ETR",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "IN2",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "IN1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "CH1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "CH1",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "CH2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "IN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "IN1",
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
                pin: "PE2",
                signal: "IN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "IN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "IN1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "CH2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "IN2",
                af: Some(3),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(52),
            },
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(52),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(53),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(53),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(54),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(54),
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
        name: "LPUART1",
        address: 0x44002400,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "LPUART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR1"),
                field: Some("LPUART1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB3ENR",
                field: "LPUART1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB3RSTR",
                field: "LPUART1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
                field: "LPUART1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop1,
            idle_deepest_mode: PowerMode::Stop1,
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
                signal: "RTS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "RX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "TX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "TX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "TX",
                af: Some(3),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(22),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(22),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(23),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(23),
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
        name: "PKA",
        address: 0x420c2000,
        registers: Some(PeripheralRegisters {
            kind: "pka",
            version: "c5",
            block: "PKA",
            ir: &pka::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "PKAEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "PKARST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "PKALPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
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
        name: "PWR",
        address: 0x44020800,
        registers: Some(PeripheralRegisters {
            kind: "pwr",
            version: "c5",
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
                pin: "PB7",
                signal: "WKUP5",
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
                signal: "CSLEEP",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "CSTOP",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "WKUP7",
                af: None,
            },
            PeripheralPin {
                pin: "PE6",
                signal: "WKUP3",
                af: None,
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "PVD",
            interrupt: "PWR_PVD",
        }],
        afio: None,
    },
    Peripheral {
        name: "RAMCFG",
        address: 0x40026000,
        registers: Some(PeripheralRegisters {
            kind: "ramcfg",
            version: "c5",
            block: "RAMCFG",
            ir: &ramcfg::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "RAMCFGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "RAMCFGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "RAMCFGLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "BKP",
                interrupt: "RAMCFG",
            },
            PeripheralInterrupt {
                signal: "ECC",
                interrupt: "RAMCFG",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "RAMCFG_SRAM1",
        address: 0x40026000,
        registers: None,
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
        name: "RAMCFG_SRAM2",
        address: 0x40026040,
        registers: None,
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
        name: "RCC",
        address: 0x44020c00,
        registers: Some(PeripheralRegisters {
            kind: "rcc",
            version: "c5",
            block: "RCC",
            ir: &rcc::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[
            PeripheralPin {
                pin: "PA8",
                signal: "MCO1",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "MCO2",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "LSCO",
                af: None,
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
                signal: "AUDIOCLK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "MCO2",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "MCO2",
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
            PeripheralPin {
                pin: "PH2",
                signal: "MCO1",
                af: Some(0),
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
        address: 0x420c0800,
        registers: Some(PeripheralRegisters {
            kind: "rng",
            version: "v4",
            block: "RNG",
            ir: &rng::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("CLK48SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "RNGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "RNGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "RNGLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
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
        address: 0x44007800,
        registers: Some(PeripheralRegisters {
            kind: "rtc",
            version: "v3_c5",
            block: "RTC",
            ir: &rtc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("RTCCR"),
                field: Some("RTCSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB3ENR",
                field: "RTCAPBEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
                field: "RTCAPBLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB15",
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
        name: "SAES",
        address: 0x420c0c00,
        registers: Some(PeripheralRegisters {
            kind: "saes",
            version: "v1a",
            block: "SAES",
            ir: &saes::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "SAESEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "SAESRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "SAESLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "OUT",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(92),
            },
            PeripheralDmaChannel {
                signal: "OUT",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(92),
            },
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(93),
            },
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(93),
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
        name: "SPI1",
        address: 0x40013000,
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
                register: Some("CCIPR1"),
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
            active_deepest_mode: PowerMode::Stop0,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA15",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PA15",
                signal: "NSS",
                af: Some(5),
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
                pin: "PA5",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PA6",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PA7",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "RDY",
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
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "RDY",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PB3",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PB4",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PB5",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "I2S_MCK",
                af: None,
            },
            PeripheralPin {
                pin: "PD7",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PD7",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "RDY",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PG10",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PG11",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PG9",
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
                dma: Some("LPDMA1"),
                request: Some(4),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(4),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(5),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(5),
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
                register: Some("CCIPR1"),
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
            active_deepest_mode: PowerMode::Stop0,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PA0",
                signal: "NSS",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA0",
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PA11",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PA12",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PA3",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "SCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PA7",
                signal: "MISO",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PA8",
                signal: "MOSI",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PA9",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PB10",
                signal: "SCK",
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
                pin: "PB2",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PB2",
                signal: "SCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PB4",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PB9",
                signal: "NSS",
                af: Some(5),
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
                pin: "PC2",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PC2",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PC3",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "I2S_MCK",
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
                pin: "PG1",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PG1",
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
                dma: Some("LPDMA1"),
                request: Some(6),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(6),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(7),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(7),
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
                register: Some("CCIPR1"),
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
            active_deepest_mode: PowerMode::Stop0,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "RDY",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PA15",
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PA3",
                signal: "MOSI",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "MOSI",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PB0",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "SCK",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PB15",
                signal: "MOSI",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PB2",
                signal: "MOSI",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PB3",
                signal: "SCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PB4",
                signal: "MISO",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PB5",
                signal: "MOSI",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PB6",
                signal: "MISO",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PB7",
                signal: "SCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "I2S_WS",
                af: None,
            },
            PeripheralPin {
                pin: "PB8",
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PB9",
                signal: "SCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PC10",
                signal: "SCK",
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
                pin: "PC7",
                signal: "I2S_MCK",
                af: None,
            },
            PeripheralPin {
                pin: "PD6",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PD6",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PD7",
                signal: "MISO",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "RDY",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "I2S_CK",
                af: None,
            },
            PeripheralPin {
                pin: "PE2",
                signal: "SCK",
                af: Some(5),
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
                pin: "PE5",
                signal: "I2S_SDI",
                af: None,
            },
            PeripheralPin {
                pin: "PE5",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PE6",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "I2S_SDO",
                af: None,
            },
            PeripheralPin {
                pin: "PG8",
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
                dma: Some("LPDMA1"),
                request: Some(8),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(8),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(9),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(9),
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
        name: "SYSCFG",
        address: 0x44000400,
        registers: Some(PeripheralRegisters {
            kind: "syscfg",
            version: "c5",
            block: "SYSCFG",
            ir: &syscfg::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK3",
            kernel_clock: Clock("PCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "APB3ENR",
                field: "SYSCFGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB3RSTR",
                field: "SYSCFGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
                field: "SYSCFGLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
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
        address: 0x44007c00,
        registers: Some(PeripheralRegisters {
            kind: "tamp",
            version: "c5",
            block: "TAMP",
            ir: &tamp::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "IN2",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "IN3",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "IN3",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "IN2",
                af: None,
            },
            PeripheralPin {
                pin: "PC13",
                signal: "IN1",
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
        address: 0x40012c00,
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
            idle_deepest_mode: PowerMode::Stop1,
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
                pin: "PA15",
                signal: "CH2N",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CH3",
                af: Some(2),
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
                signal: "CH2N",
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
                pin: "PB13",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "CH2N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "CH3N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "CH4N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "CH4N",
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
                pin: "PE15",
                signal: "CH4N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "BKIN2",
                af: Some(1),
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
                pin: "PG4",
                signal: "BKIN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "ETR",
                af: Some(1),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(24),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(24),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(25),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(25),
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(26),
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(26),
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(27),
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(27),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(28),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(28),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(30),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(30),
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
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB14",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC14",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC15",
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
        name: "TIM15",
        address: 0x40014000,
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
            idle_deepest_mode: PowerMode::Stop1,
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
                pin: "PA3",
                signal: "CH2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "CH1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "CH2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "CH1N",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "BKIN",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "BKIN",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "CH1N",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "CH1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "CH2",
                af: Some(4),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(43),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(43),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(44),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(44),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(45),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(45),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(47),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(47),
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
        address: 0x40014400,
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
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB4",
                signal: "BKIN",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CH1N",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "CH1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "BKIN",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "CH1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "CH1N",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "BKIN",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "CH1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "CH1N",
                af: Some(10),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(48),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(48),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(49),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(49),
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
        address: 0x40014800,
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
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB5",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH2",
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
                dma: Some("LPDMA1"),
                request: Some(50),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(50),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(51),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(51),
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
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA0",
                signal: "ETR",
                af: Some(14),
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
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "ETR",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "CH4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "CH3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "CH4",
                af: Some(1),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(31),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(31),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(32),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(32),
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(33),
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(33),
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(34),
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(34),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(35),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(35),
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
            block: "TIM_GP32",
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
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA3",
                signal: "CH3",
                af: Some(2),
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
                pin: "PB0",
                signal: "CH3",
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
                pin: "PD2",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF14",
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
                dma: Some("LPDMA1"),
                request: Some(80),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(80),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(81),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(81),
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(82),
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(82),
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(83),
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(83),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(84),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(84),
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(85),
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(85),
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
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB6",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG0",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG3",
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
                dma: Some("LPDMA1"),
                request: Some(86),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(86),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(87),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(87),
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(88),
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(88),
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(89),
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(89),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(90),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(90),
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(91),
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(91),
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
            idle_deepest_mode: PowerMode::Stop1,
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
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "ETR",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "CH4",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "ETR",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "CH3",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PG4",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "ETR",
                af: Some(2),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(37),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(37),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(38),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(38),
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(39),
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(39),
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(40),
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(40),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(41),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(41),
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
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(2),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(2),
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
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(3),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(3),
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
        address: 0x40013400,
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
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "ETR",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "BKIN",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "CH4N",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CH1N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "BKIN",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "CH1N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "BKIN2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "CH2N",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "CH2N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "CH3N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "CH2N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "CH3N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "CH4N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "CH1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "CH2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "CH3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CH4",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "CH1N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "CH2N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "CH3N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "BKIN",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "BKIN2",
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
                pin: "PC8",
                signal: "CH3",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "CH4",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "CH4N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "CH1N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "CH2N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "CH3N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "CH4N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "BKIN",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "BKIN2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "ETR",
                af: Some(3),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "TRGI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: None,
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(66),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(66),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(67),
            },
            PeripheralDmaChannel {
                signal: "CC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(67),
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(68),
            },
            PeripheralDmaChannel {
                signal: "CC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(68),
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(69),
            },
            PeripheralDmaChannel {
                signal: "CC4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(69),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(70),
            },
            PeripheralDmaChannel {
                signal: "UPD",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(70),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(72),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(72),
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
        name: "TS_CAL1",
        address: 0x8fff814,
        registers: Some(PeripheralRegisters {
            kind: "tscal",
            version: "v1",
            block: "TSCAL",
            ir: &tscal::REGISTERS,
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
        name: "TS_CAL2",
        address: 0x8fff818,
        registers: Some(PeripheralRegisters {
            kind: "tscal",
            version: "v1",
            block: "TSCAL",
            ir: &tscal::REGISTERS,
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
                register: Some("CCIPR1"),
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
            active_deepest_mode: PowerMode::Stop0,
            idle_deepest_mode: PowerMode::Stop1,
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
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "CTS",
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
                pin: "PB8",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB9",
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
                pin: "PD11",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD12",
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
                dma: Some("LPDMA1"),
                request: Some(18),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(18),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(19),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(19),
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
                register: Some("CCIPR1"),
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
            active_deepest_mode: PowerMode::Stop0,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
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
                af: Some(14),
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
                pin: "PB5",
                signal: "RX",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "TX",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD2",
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
                dma: Some("LPDMA1"),
                request: Some(20),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(20),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(21),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(21),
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
                register: Some("CCIPR1"),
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
            active_deepest_mode: PowerMode::Stop0,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA10",
                signal: "TX",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "RX",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE9",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "RX",
                af: Some(10),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(77),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(77),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(78),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(78),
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
        address: 0x40013800,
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
                register: Some("CCIPR1"),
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
            active_deepest_mode: PowerMode::Stop0,
            idle_deepest_mode: PowerMode::Stop1,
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
                pin: "PA15",
                signal: "TX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "TX",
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
                pin: "PB6",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PH15",
                signal: "RTS",
                af: Some(7),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(12),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(12),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(13),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(13),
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
                register: Some("CCIPR1"),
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
            active_deepest_mode: PowerMode::Stop0,
            idle_deepest_mode: PowerMode::Stop1,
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
                pin: "PA11",
                signal: "TX",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "RX",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "CK",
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
                pin: "PB0",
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
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(14),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(14),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(15),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(15),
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
                register: Some("CCIPR1"),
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
            active_deepest_mode: PowerMode::Stop0,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB1",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "TX",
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
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "RX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "CK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CTS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "NSS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "RTS",
                af: Some(11),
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
                signal: "RX",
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
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(16),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(16),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(17),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(17),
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
        address: 0x40006400,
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
                register: Some("CCIPR1"),
                field: Some("USART6SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "USART6EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "USART6RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "USART6LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop0,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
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
                pin: "PG10",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG9",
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
                dma: Some("LPDMA1"),
                request: Some(75),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(75),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(76),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(76),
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
        name: "USB",
        address: 0x40016000,
        registers: Some(PeripheralRegisters {
            kind: "usb",
            version: "v4",
            block: "USB",
            ir: &usb::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("CLK48SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "USBEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "USBRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "USBLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA11",
                signal: "DM",
                af: None,
            },
            PeripheralPin {
                pin: "PA12",
                signal: "DP",
                af: None,
            },
            PeripheralPin {
                pin: "PA8",
                signal: "SOF",
                af: Some(13),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "EHCI",
                interrupt: "USB_DRD_FS",
            },
            PeripheralInterrupt {
                signal: "HP",
                interrupt: "USB_DRD_FS",
            },
            PeripheralInterrupt {
                signal: "LP",
                interrupt: "USB_DRD_FS",
            },
            PeripheralInterrupt {
                signal: "OHCI",
                interrupt: "USB_DRD_FS",
            },
            PeripheralInterrupt {
                signal: "USBH",
                interrupt: "USB_DRD_FS",
            },
            PeripheralInterrupt {
                signal: "WKUP",
                interrupt: "USB_DRD_FS",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "USBRAM",
        address: 0x40016400,
        registers: Some(PeripheralRegisters {
            kind: "usbram",
            version: "32_2048",
            block: "USBRAM",
            ir: &usbram::REGISTERS,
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
        name: "VREFINTCAL",
        address: 0x8fff810,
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
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "WWDGLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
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
        address: 0x47001400,
        registers: Some(PeripheralRegisters {
            kind: "octospi",
            version: "v2",
            block: "OCTOSPI",
            ir: &octospi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("XSPI1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "XSPI1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "XSPI1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "XSPI1LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "IO3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "DQS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "NCS2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "NCLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "NCS1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "IO2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "IO6",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "IO7",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "IO1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "IO0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "NCS1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "NCLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "DQS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "IO0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "CLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "DQS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "NCS1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "IO7",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "IO6",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "NCS1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "IO5",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "IO0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "IO4",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "IO6",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "DQS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "IO3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "IO5",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "IO4",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "IO6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "IO0",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "IO5",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "NCS2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "IO0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "IO2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "NCS2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "IO4",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "IO5",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "IO6",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "IO7",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "NCS2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "IO7",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "NCS1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "IO4",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "IO5",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE9",
                signal: "IO6",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "CLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "NCLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "IO3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "IO2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "IO1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "IO0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "IO7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "NCS1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "IO6",
                af: Some(9),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "GLOBAL",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA1"),
                request: Some(94),
            },
            PeripheralDmaChannel {
                signal: "GLOBAL",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("LPDMA2"),
                request: Some(94),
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
];
pub(crate) static INTERRUPTS: &[Interrupt] = &[
    Interrupt {
        name: "WWDG",
        number: 0,
    },
    Interrupt {
        name: "PWR_PVD",
        number: 1,
    },
    Interrupt { name: "RTC", number: 2 },
    Interrupt {
        name: "TAMP",
        number: 3,
    },
    Interrupt {
        name: "RAMCFG",
        number: 4,
    },
    Interrupt {
        name: "FLASH",
        number: 5,
    },
    Interrupt { name: "RCC", number: 6 },
    Interrupt {
        name: "EXTI0",
        number: 7,
    },
    Interrupt {
        name: "EXTI1",
        number: 8,
    },
    Interrupt {
        name: "EXTI2",
        number: 9,
    },
    Interrupt {
        name: "EXTI3",
        number: 10,
    },
    Interrupt {
        name: "EXTI4",
        number: 11,
    },
    Interrupt {
        name: "EXTI5",
        number: 12,
    },
    Interrupt {
        name: "EXTI6",
        number: 13,
    },
    Interrupt {
        name: "EXTI7",
        number: 14,
    },
    Interrupt {
        name: "EXTI8",
        number: 15,
    },
    Interrupt {
        name: "EXTI9",
        number: 16,
    },
    Interrupt {
        name: "EXTI10",
        number: 17,
    },
    Interrupt {
        name: "EXTI11",
        number: 18,
    },
    Interrupt {
        name: "EXTI12",
        number: 19,
    },
    Interrupt {
        name: "EXTI13",
        number: 20,
    },
    Interrupt {
        name: "EXTI14",
        number: 21,
    },
    Interrupt {
        name: "EXTI15",
        number: 22,
    },
    Interrupt {
        name: "LPDMA1_CH0",
        number: 23,
    },
    Interrupt {
        name: "LPDMA1_CH1",
        number: 24,
    },
    Interrupt {
        name: "LPDMA1_CH2",
        number: 25,
    },
    Interrupt {
        name: "LPDMA1_CH3",
        number: 26,
    },
    Interrupt {
        name: "LPDMA1_CH4",
        number: 27,
    },
    Interrupt {
        name: "LPDMA1_CH5",
        number: 28,
    },
    Interrupt {
        name: "LPDMA1_CH6",
        number: 29,
    },
    Interrupt {
        name: "LPDMA1_CH7",
        number: 30,
    },
    Interrupt {
        name: "IWDG",
        number: 31,
    },
    Interrupt {
        name: "ADC1",
        number: 32,
    },
    Interrupt {
        name: "ADC2",
        number: 33,
    },
    Interrupt {
        name: "FDCAN1_IT0",
        number: 34,
    },
    Interrupt {
        name: "FDCAN1_IT1",
        number: 35,
    },
    Interrupt {
        name: "TIM1_BRK",
        number: 36,
    },
    Interrupt {
        name: "TIM1_UP",
        number: 37,
    },
    Interrupt {
        name: "TIM1_TRG_COM",
        number: 38,
    },
    Interrupt {
        name: "TIM1_CC",
        number: 39,
    },
    Interrupt {
        name: "TIM2",
        number: 40,
    },
    Interrupt {
        name: "TIM5",
        number: 41,
    },
    Interrupt {
        name: "TIM6",
        number: 42,
    },
    Interrupt {
        name: "TIM7",
        number: 43,
    },
    Interrupt {
        name: "I2C1_EV",
        number: 44,
    },
    Interrupt {
        name: "I2C1_ERR",
        number: 45,
    },
    Interrupt {
        name: "I3C1_EV",
        number: 46,
    },
    Interrupt {
        name: "I3C1_ERR",
        number: 47,
    },
    Interrupt {
        name: "SPI1",
        number: 48,
    },
    Interrupt {
        name: "SPI2",
        number: 49,
    },
    Interrupt {
        name: "SPI3",
        number: 50,
    },
    Interrupt {
        name: "USART1",
        number: 51,
    },
    Interrupt {
        name: "USART2",
        number: 52,
    },
    Interrupt {
        name: "USART3",
        number: 53,
    },
    Interrupt {
        name: "UART4",
        number: 54,
    },
    Interrupt {
        name: "UART5",
        number: 55,
    },
    Interrupt {
        name: "LPUART1",
        number: 56,
    },
    Interrupt {
        name: "LPTIM1",
        number: 57,
    },
    Interrupt {
        name: "TIM12",
        number: 58,
    },
    Interrupt {
        name: "TIM15",
        number: 59,
    },
    Interrupt {
        name: "TIM16",
        number: 60,
    },
    Interrupt {
        name: "TIM17",
        number: 61,
    },
    Interrupt {
        name: "USB_DRD_FS",
        number: 62,
    },
    Interrupt {
        name: "CRS",
        number: 63,
    },
    Interrupt {
        name: "RNG",
        number: 64,
    },
    Interrupt {
        name: "FPU",
        number: 65,
    },
    Interrupt {
        name: "ICACHE",
        number: 66,
    },
    Interrupt {
        name: "CORDIC",
        number: 67,
    },
    Interrupt {
        name: "AES",
        number: 68,
    },
    Interrupt {
        name: "HASH",
        number: 69,
    },
    Interrupt {
        name: "I2C2_EV",
        number: 70,
    },
    Interrupt {
        name: "I2C2_ERR",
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
        name: "COMP1",
        number: 76,
    },
    Interrupt {
        name: "DAC1",
        number: 77,
    },
    Interrupt {
        name: "LPDMA2_CH0",
        number: 78,
    },
    Interrupt {
        name: "LPDMA2_CH1",
        number: 79,
    },
    Interrupt {
        name: "LPDMA2_CH2",
        number: 80,
    },
    Interrupt {
        name: "LPDMA2_CH3",
        number: 81,
    },
    Interrupt {
        name: "LPDMA2_CH4",
        number: 82,
    },
    Interrupt {
        name: "LPDMA2_CH5",
        number: 83,
    },
    Interrupt {
        name: "LPDMA2_CH6",
        number: 84,
    },
    Interrupt {
        name: "LPDMA2_CH7",
        number: 85,
    },
    Interrupt {
        name: "FDCAN2_IT0",
        number: 86,
    },
    Interrupt {
        name: "FDCAN2_IT1",
        number: 87,
    },
    Interrupt {
        name: "TIM3",
        number: 89,
    },
    Interrupt {
        name: "TIM4",
        number: 90,
    },
    Interrupt {
        name: "XSPI1",
        number: 91,
    },
    Interrupt {
        name: "SAES",
        number: 92,
    },
    Interrupt {
        name: "PKA",
        number: 93,
    },
    Interrupt {
        name: "ETH1",
        number: 94,
    },
    Interrupt {
        name: "ETH1_WKUP",
        number: 95,
    },
    Interrupt {
        name: "USART6",
        number: 96,
    },
    Interrupt {
        name: "UART7",
        number: 97,
    },
    Interrupt {
        name: "ADC3",
        number: 98,
    },
];
pub(crate) static DMA_CHANNELS: &[DmaChannel] = &[
    DmaChannel {
        name: "LPDMA1_CH0",
        dma: "LPDMA1",
        channel: 0,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA1_CH1",
        dma: "LPDMA1",
        channel: 1,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA1_CH2",
        dma: "LPDMA1",
        channel: 2,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA1_CH3",
        dma: "LPDMA1",
        channel: 3,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA1_CH4",
        dma: "LPDMA1",
        channel: 4,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA1_CH5",
        dma: "LPDMA1",
        channel: 5,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA1_CH6",
        dma: "LPDMA1",
        channel: 6,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA1_CH7",
        dma: "LPDMA1",
        channel: 7,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA2_CH0",
        dma: "LPDMA2",
        channel: 0,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA2_CH1",
        dma: "LPDMA2",
        channel: 1,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA2_CH2",
        dma: "LPDMA2",
        channel: 2,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA2_CH3",
        dma: "LPDMA2",
        channel: 3,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA2_CH4",
        dma: "LPDMA2",
        channel: 4,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA2_CH5",
        dma: "LPDMA2",
        channel: 5,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA2_CH6",
        dma: "LPDMA2",
        channel: 6,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: None,
    },
    DmaChannel {
        name: "LPDMA2_CH7",
        dma: "LPDMA2",
        channel: 7,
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
    Pin { name: "PH15" },
];
#[path = "../registers/adc_v3_c5.rs"]
pub mod adc;
#[path = "../registers/adccommon_v4.rs"]
pub mod adccommon;
#[path = "../registers/aes_v3b.rs"]
pub mod aes;
#[path = "../registers/can_fdcan_v1.rs"]
pub mod can;
#[path = "../registers/ccb_v1.rs"]
pub mod ccb;
#[path = "../registers/comp_c5.rs"]
pub mod comp;
#[path = "../registers/cordic_v1.rs"]
pub mod cordic;
#[path = "../registers/crc_v3_h5_ef.rs"]
pub mod crc;
#[path = "../registers/crs_v1.rs"]
pub mod crs;
#[path = "../registers/dac_v8.rs"]
pub mod dac;
#[path = "../registers/dbgmcu_c5.rs"]
pub mod dbgmcu;
#[path = "../registers/eth_v2b.rs"]
pub mod eth;
#[path = "../registers/exti_h50.rs"]
pub mod exti;
#[path = "../registers/fdcanram_v1.rs"]
pub mod fdcanram;
#[path = "../registers/flash_v5_c5.rs"]
pub mod flash;
#[path = "../registers/gpio_v2.rs"]
pub mod gpio;
#[path = "../registers/hash_v3.rs"]
pub mod hash;
#[path = "../registers/i2c_v3.rs"]
pub mod i2c;
#[path = "../registers/i3c_v1.rs"]
pub mod i3c;
#[path = "../registers/icache_v1_4crr.rs"]
pub mod icache;
#[path = "../registers/iwdg_c5.rs"]
pub mod iwdg;
#[path = "../registers/lpdma_v1.rs"]
pub mod lpdma;
#[path = "../registers/lptim_v2a.rs"]
pub mod lptim;
#[path = "../registers/octospi_v2.rs"]
pub mod octospi;
#[path = "../registers/pka_c5.rs"]
pub mod pka;
#[path = "../registers/pwr_c5.rs"]
pub mod pwr;
#[path = "../registers/ramcfg_c5.rs"]
pub mod ramcfg;
#[path = "../registers/rcc_c5.rs"]
pub mod rcc;
#[path = "../registers/rng_v4.rs"]
pub mod rng;
#[path = "../registers/rtc_v3_c5.rs"]
pub mod rtc;
#[path = "../registers/saes_v1a.rs"]
pub mod saes;
#[path = "../registers/spi_v5_i2s.rs"]
pub mod spi;
#[path = "../registers/syscfg_c5.rs"]
pub mod syscfg;
#[path = "../registers/tamp_c5.rs"]
pub mod tamp;
#[path = "../registers/timer_v2.rs"]
pub mod timer;
#[path = "../registers/tscal_v1.rs"]
pub mod tscal;
#[path = "../registers/uid_v1.rs"]
pub mod uid;
#[path = "../registers/usart_v4.rs"]
pub mod usart;
#[path = "../registers/usb_v4.rs"]
pub mod usb;
#[path = "../registers/usbram_32_2048.rs"]
pub mod usbram;
#[path = "../registers/vrefintcal_v1.rs"]
pub mod vrefintcal;
#[path = "../registers/wwdg_v2.rs"]
pub mod wwdg;
