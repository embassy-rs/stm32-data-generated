
pub(crate) static PERIPHERALS: &[Peripheral] = &[
    Peripheral {
        name: "ADC1",
        address: 0x42028000,
        registers: Some(PeripheralRegisters {
            kind: "adc",
            version: "v3_g4",
            block: "ADC",
            ir: &adc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR5"),
                field: Some("ADCDACSEL"),
                prescaler: None,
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
                pin: "PA2",
                signal: "INP14",
                af: None,
            },
            PeripheralPin {
                pin: "PA3",
                signal: "INP15",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "INP18",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "INN18",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "INP19",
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
                signal: "INP7",
                af: None,
            },
            PeripheralPin {
                pin: "PB0",
                signal: "INN5",
                af: None,
            },
            PeripheralPin {
                pin: "PB0",
                signal: "INP9",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "INP5",
                af: None,
            },
            PeripheralPin {
                pin: "PC0",
                signal: "INP10",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "INN10",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "INP11",
                af: None,
            },
            PeripheralPin {
                pin: "PC2",
                signal: "INN11",
                af: None,
            },
            PeripheralPin {
                pin: "PC2",
                signal: "INP12",
                af: None,
            },
            PeripheralPin {
                pin: "PC3",
                signal: "INN12",
                af: None,
            },
            PeripheralPin {
                pin: "PC3",
                signal: "INP13",
                af: None,
            },
            PeripheralPin {
                pin: "PC4",
                signal: "INP4",
                af: None,
            },
            PeripheralPin {
                pin: "PC5",
                signal: "INN4",
                af: None,
            },
            PeripheralPin {
                pin: "PC5",
                signal: "INP8",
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
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "ADC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(0),
            },
            PeripheralDmaChannel {
                signal: "ADC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(0),
            },
        ],
        dma_memory_regions: None,
        triggers: &[
            PeripheralTrigger {
                input: "EXT_TRG",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "TIM1_CC1",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "TIM1_CC2",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "TIM1_CC3",
                    },
                    PeripheralTriggerSource {
                        value: 3,
                        source: "TIM2_CC2",
                    },
                    PeripheralTriggerSource {
                        value: 4,
                        source: "TIM3_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 5,
                        source: "TIM4_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 6,
                        source: "EXTI11_TRG",
                    },
                    PeripheralTriggerSource {
                        value: 7,
                        source: "TIM8_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 8,
                        source: "TIM8_TRGO2",
                    },
                    PeripheralTriggerSource {
                        value: 9,
                        source: "TIM1_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 10,
                        source: "TIM1_TRGO2",
                    },
                    PeripheralTriggerSource {
                        value: 11,
                        source: "TIM2_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 12,
                        source: "TIM4_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 13,
                        source: "TIM6_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 14,
                        source: "TIM15_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 15,
                        source: "TIM3_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 16,
                        source: "EXTI15_TRG",
                    },
                    PeripheralTriggerSource {
                        value: 18,
                        source: "LPTIM1_CH1",
                    },
                    PeripheralTriggerSource {
                        value: 19,
                        source: "LPTIM2_CH1",
                    },
                ],
            },
            PeripheralTrigger {
                input: "JEXT_TRG",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "TIM1_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "TIM1_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "TIM2_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 3,
                        source: "TIM2_CC1",
                    },
                    PeripheralTriggerSource {
                        value: 4,
                        source: "TIM3_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 5,
                        source: "TIM4_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 6,
                        source: "EXTI15_TRG",
                    },
                    PeripheralTriggerSource {
                        value: 7,
                        source: "TIM8_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 8,
                        source: "TIM1_TRGO2",
                    },
                    PeripheralTriggerSource {
                        value: 9,
                        source: "TIM8_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 10,
                        source: "TIM8_TRGO2",
                    },
                    PeripheralTriggerSource {
                        value: 11,
                        source: "TIM3_CC3",
                    },
                    PeripheralTriggerSource {
                        value: 12,
                        source: "TIM3_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 13,
                        source: "TIM3_CC1",
                    },
                    PeripheralTriggerSource {
                        value: 14,
                        source: "TIM6_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 15,
                        source: "TIM15_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 18,
                        source: "LPTIM1_CH1",
                    },
                    PeripheralTriggerSource {
                        value: 19,
                        source: "LPTIM2_CH1",
                    },
                ],
            },
        ],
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
            version: "v3",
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
            version: "v3_g4",
            block: "ADC",
            ir: &adc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR5"),
                field: Some("ADCDACSEL"),
                prescaler: None,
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
                pin: "PA2",
                signal: "INP14",
                af: None,
            },
            PeripheralPin {
                pin: "PA3",
                signal: "INP15",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "INP18",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "INN18",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "INP19",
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
                signal: "INP7",
                af: None,
            },
            PeripheralPin {
                pin: "PB0",
                signal: "INN5",
                af: None,
            },
            PeripheralPin {
                pin: "PB0",
                signal: "INP9",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "INP5",
                af: None,
            },
            PeripheralPin {
                pin: "PC0",
                signal: "INP10",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "INN10",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "INP11",
                af: None,
            },
            PeripheralPin {
                pin: "PC2",
                signal: "INN11",
                af: None,
            },
            PeripheralPin {
                pin: "PC2",
                signal: "INP12",
                af: None,
            },
            PeripheralPin {
                pin: "PC3",
                signal: "INN12",
                af: None,
            },
            PeripheralPin {
                pin: "PC3",
                signal: "INP13",
                af: None,
            },
            PeripheralPin {
                pin: "PC4",
                signal: "INP4",
                af: None,
            },
            PeripheralPin {
                pin: "PC5",
                signal: "INN4",
                af: None,
            },
            PeripheralPin {
                pin: "PC5",
                signal: "INP8",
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
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "ADC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(1),
            },
            PeripheralDmaChannel {
                signal: "ADC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(1),
            },
        ],
        dma_memory_regions: None,
        triggers: &[
            PeripheralTrigger {
                input: "EXT_TRG",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "TIM1_CC1",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "TIM1_CC2",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "TIM1_CC3",
                    },
                    PeripheralTriggerSource {
                        value: 3,
                        source: "TIM2_CC2",
                    },
                    PeripheralTriggerSource {
                        value: 4,
                        source: "TIM3_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 5,
                        source: "TIM4_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 6,
                        source: "EXTI11_TRG",
                    },
                    PeripheralTriggerSource {
                        value: 7,
                        source: "TIM8_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 8,
                        source: "TIM8_TRGO2",
                    },
                    PeripheralTriggerSource {
                        value: 9,
                        source: "TIM1_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 10,
                        source: "TIM1_TRGO2",
                    },
                    PeripheralTriggerSource {
                        value: 11,
                        source: "TIM2_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 12,
                        source: "TIM4_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 13,
                        source: "TIM6_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 14,
                        source: "TIM15_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 15,
                        source: "TIM3_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 16,
                        source: "EXTI15_TRG",
                    },
                    PeripheralTriggerSource {
                        value: 18,
                        source: "LPTIM1_CH1",
                    },
                    PeripheralTriggerSource {
                        value: 19,
                        source: "LPTIM2_CH1",
                    },
                ],
            },
            PeripheralTrigger {
                input: "JEXT_TRG",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "TIM1_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "TIM1_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "TIM2_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 3,
                        source: "TIM2_CC1",
                    },
                    PeripheralTriggerSource {
                        value: 4,
                        source: "TIM3_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 5,
                        source: "TIM4_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 6,
                        source: "EXTI15_TRG",
                    },
                    PeripheralTriggerSource {
                        value: 7,
                        source: "TIM8_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 8,
                        source: "TIM1_TRGO2",
                    },
                    PeripheralTriggerSource {
                        value: 9,
                        source: "TIM8_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 10,
                        source: "TIM8_TRGO2",
                    },
                    PeripheralTriggerSource {
                        value: 11,
                        source: "TIM3_CC3",
                    },
                    PeripheralTriggerSource {
                        value: 12,
                        source: "TIM3_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 13,
                        source: "TIM3_CC1",
                    },
                    PeripheralTriggerSource {
                        value: 14,
                        source: "TIM6_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 15,
                        source: "TIM15_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 18,
                        source: "LPTIM1_CH1",
                    },
                    PeripheralTriggerSource {
                        value: 19,
                        source: "LPTIM2_CH1",
                    },
                ],
            },
        ],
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
            version: "v3_g4",
            block: "ADC",
            ir: &adc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR5"),
                field: Some("ADCDACSEL"),
                prescaler: None,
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
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB2",
                signal: "INP0",
                af: None,
            },
            PeripheralPin {
                pin: "PE10",
                signal: "INP4",
                af: None,
            },
            PeripheralPin {
                pin: "PE11",
                signal: "INP5",
                af: None,
            },
            PeripheralPin {
                pin: "PE12",
                signal: "INP6",
                af: None,
            },
            PeripheralPin {
                pin: "PE13",
                signal: "INP7",
                af: None,
            },
            PeripheralPin {
                pin: "PE14",
                signal: "INP8",
                af: None,
            },
            PeripheralPin {
                pin: "PE15",
                signal: "INP9",
                af: None,
            },
            PeripheralPin {
                pin: "PE7",
                signal: "INP1",
                af: None,
            },
            PeripheralPin {
                pin: "PE8",
                signal: "INP2",
                af: None,
            },
            PeripheralPin {
                pin: "PE9",
                signal: "INP3",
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
                request: Some(142),
            },
            PeripheralDmaChannel {
                signal: "ADC3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(142),
            },
        ],
        dma_memory_regions: None,
        triggers: &[
            PeripheralTrigger {
                input: "EXT_TRG",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "TIM1_CC1",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "TIM1_CC2",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "TIM1_CC3",
                    },
                    PeripheralTriggerSource {
                        value: 3,
                        source: "TIM2_CC2",
                    },
                    PeripheralTriggerSource {
                        value: 4,
                        source: "TIM3_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 5,
                        source: "TIM4_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 6,
                        source: "EXTI11_TRG",
                    },
                    PeripheralTriggerSource {
                        value: 7,
                        source: "TIM8_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 8,
                        source: "TIM8_TRGO2",
                    },
                    PeripheralTriggerSource {
                        value: 9,
                        source: "TIM1_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 10,
                        source: "TIM1_TRGO2",
                    },
                    PeripheralTriggerSource {
                        value: 11,
                        source: "TIM2_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 12,
                        source: "TIM4_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 13,
                        source: "TIM6_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 14,
                        source: "TIM15_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 15,
                        source: "TIM3_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 16,
                        source: "EXTI15_TRG",
                    },
                    PeripheralTriggerSource {
                        value: 18,
                        source: "LPTIM1_CH1",
                    },
                    PeripheralTriggerSource {
                        value: 19,
                        source: "LPTIM2_CH1",
                    },
                ],
            },
            PeripheralTrigger {
                input: "JEXT_TRG",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "TIM1_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "TIM1_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "TIM2_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 3,
                        source: "TIM2_CC1",
                    },
                    PeripheralTriggerSource {
                        value: 4,
                        source: "TIM3_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 5,
                        source: "TIM4_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 6,
                        source: "EXTI15_TRG",
                    },
                    PeripheralTriggerSource {
                        value: 7,
                        source: "TIM8_CC4",
                    },
                    PeripheralTriggerSource {
                        value: 8,
                        source: "TIM1_TRGO2",
                    },
                    PeripheralTriggerSource {
                        value: 9,
                        source: "TIM8_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 10,
                        source: "TIM8_TRGO2",
                    },
                    PeripheralTriggerSource {
                        value: 11,
                        source: "TIM3_CC3",
                    },
                    PeripheralTriggerSource {
                        value: 12,
                        source: "TIM3_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 13,
                        source: "TIM3_CC1",
                    },
                    PeripheralTriggerSource {
                        value: 14,
                        source: "TIM6_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 15,
                        source: "TIM15_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 18,
                        source: "LPTIM1_CH1",
                    },
                    PeripheralTriggerSource {
                        value: 19,
                        source: "LPTIM2_CH1",
                    },
                ],
            },
        ],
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
            version: "v3",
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
        name: "ADF1",
        address: 0x4202c800,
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
                register: Some("CCIPR5"),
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
                pin: "PB2",
                signal: "SDI0",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "SDI0",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "CCK0",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "CCK0",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "SDI0",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "CCK0",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "SDI0",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "CCK1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "SDI0",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "CCK0",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "CCK1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "SDI0",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "CCK1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PJ5",
                signal: "CCK0",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PJ6",
                signal: "CCK1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PJ7",
                signal: "SDI0",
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
                request: Some(150),
            },
            PeripheralDmaChannel {
                signal: "FLT0",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(150),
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
                request: Some(109),
            },
            PeripheralDmaChannel {
                signal: "OUT",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(109),
            },
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(110),
            },
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(110),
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
        name: "CEC",
        address: 0x40007000,
        registers: Some(PeripheralRegisters {
            kind: "cec",
            version: "v2",
            block: "CEC",
            ir: &cec::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR5"),
                field: Some("CECSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "CECEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "CECRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "CECLPEN",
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
                signal: "CEC",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CEC",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "CEC",
                af: Some(5),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "CEC",
        }],
        afio: None,
    },
    Peripheral {
        name: "COMP1",
        address: 0x4000400c,
        registers: Some(PeripheralRegisters {
            kind: "comp",
            version: "c5",
            block: "COMP_CHANNEL",
            ir: &comp::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "COMPEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "COMPRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "COMPLPEN",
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
                signal: "INM",
                af: None,
            },
            PeripheralPin {
                pin: "PA7",
                signal: "INP",
                af: None,
            },
            PeripheralPin {
                pin: "PB2",
                signal: "INP",
                af: None,
            },
            PeripheralPin {
                pin: "PC11",
                signal: "OUT",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "OUT",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "INM",
                af: None,
            },
            PeripheralPin {
                pin: "PF0",
                signal: "OUT",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PJ8",
                signal: "OUT",
                af: Some(3),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "WKUP",
            interrupt: "COMP",
        }],
        afio: None,
    },
    Peripheral {
        name: "COMP12",
        address: 0x40004000,
        registers: Some(PeripheralRegisters {
            kind: "comp",
            version: "c5",
            block: "COMP_COMMON",
            ir: &comp::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "COMPEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "COMPRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "COMPLPEN",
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
        name: "COMP2",
        address: 0x40004010,
        registers: Some(PeripheralRegisters {
            kind: "comp",
            version: "c5",
            block: "COMP_CHANNEL",
            ir: &comp::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "COMPEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "COMPRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "COMPLPEN",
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
                signal: "INP",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "INM",
                af: None,
            },
            PeripheralPin {
                pin: "PC12",
                signal: "OUT",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "OUT",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "INM",
                af: None,
            },
            PeripheralPin {
                pin: "PE7",
                signal: "INP",
                af: None,
            },
            PeripheralPin {
                pin: "PE9",
                signal: "INM",
                af: None,
            },
            PeripheralPin {
                pin: "PF1",
                signal: "OUT",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PJ9",
                signal: "OUT",
                af: Some(3),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "WKUP",
            interrupt: "COMP",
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
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "READ",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(114),
            },
            PeripheralDmaChannel {
                signal: "READ",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(114),
            },
            PeripheralDmaChannel {
                signal: "WRITE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(115),
            },
            PeripheralDmaChannel {
                signal: "WRITE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(115),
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
            idle_deepest_mode: PowerMode::Stop,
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
            version: "v6",
            block: "DAC",
            ir: &dac::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR5"),
                field: Some("ADCDACSEL"),
                prescaler: None,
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
                request: Some(2),
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(2),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(3),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(3),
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
                    source: "TIM6_TRGO",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "TIM7_TRGO",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "LPTIM1_TRGO",
                },
                PeripheralTriggerSource {
                    value: 12,
                    source: "LPTIM2_TRGO",
                },
                PeripheralTriggerSource {
                    value: 13,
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
            version: "h5",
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
        name: "DCACHE1",
        address: 0x40031400,
        registers: Some(PeripheralRegisters {
            kind: "dcache",
            version: "v1",
            block: "DCACHE",
            ir: &dcache::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "DCACHEEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "DCACHELPEN",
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
            interrupt: "DCACHE1",
        }],
        afio: None,
    },
    Peripheral {
        name: "DCMI",
        address: 0x4202c000,
        registers: Some(PeripheralRegisters {
            kind: "dcmi",
            version: "v2",
            block: "DCMI",
            ir: &dcmi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "DCMI_PSSIEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "DCMI_PSSIRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "DCMI_PSSILPEN",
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
                signal: "D1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "D11",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "HSYNC",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "PIXCLK",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "D3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "D0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "D2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "D7",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "D10",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "D5",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "VSYNC",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "D6",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "D7",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "D8",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "D4",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "D9",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "D0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "D1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "D2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "D3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "D12",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "D13",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "D11",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "D5",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "D10",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "D2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "D3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "D0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "HSYNC",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "VSYNC",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "PIXCLK",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "D3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "D4",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "D6",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "D7",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "D8",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "D11",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "D12",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "D6",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "D2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "D3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "D11",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "D13",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "D12",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "D13",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "VSYNC",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH10",
                signal: "D1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH11",
                signal: "D2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH12",
                signal: "D3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH13",
                signal: "D3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH14",
                signal: "D4",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH15",
                signal: "D11",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH6",
                signal: "D8",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH7",
                signal: "D9",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH8",
                signal: "HSYNC",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "D0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI0",
                signal: "D13",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI1",
                signal: "D8",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "D9",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI3",
                signal: "D10",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI4",
                signal: "D5",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI5",
                signal: "VSYNC",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI6",
                signal: "D6",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI7",
                signal: "D7",
                af: Some(13),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "DCMI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(108),
            },
            PeripheralDmaChannel {
                signal: "DCMI",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(108),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "DCMI_PSSI",
        }],
        afio: None,
    },
    Peripheral {
        name: "DLYB_OCTOSPI1",
        address: 0x4600f000,
        registers: Some(PeripheralRegisters {
            kind: "dlyb",
            version: "v1",
            block: "DLYB",
            ir: &dlyb::REGISTERS,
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
        name: "DLYB_OCTOSPI2",
        address: 0x4600f400,
        registers: Some(PeripheralRegisters {
            kind: "dlyb",
            version: "v1",
            block: "DLYB",
            ir: &dlyb::REGISTERS,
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
        name: "DLYB_SDMMC1",
        address: 0x46008400,
        registers: Some(PeripheralRegisters {
            kind: "dlyb",
            version: "v1",
            block: "DLYB",
            ir: &dlyb::REGISTERS,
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
        address: 0x46008800,
        registers: Some(PeripheralRegisters {
            kind: "dlyb",
            version: "v1",
            block: "DLYB",
            ir: &dlyb::REGISTERS,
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
        address: 0x4002a000,
        registers: Some(PeripheralRegisters {
            kind: "dma2d",
            version: "v3",
            block: "DMA2D",
            ir: &dma2d::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "DMA2DEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "DMA2DRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "DMA2DLPEN",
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
                signal: "GPFLAG1",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "GPFLAG2",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "GPFLAG3",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "GPFLAG0",
                af: Some(0),
            },
        ],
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
        address: 0x40008c00,
        registers: Some(PeripheralRegisters {
            kind: "dts",
            version: "v1",
            block: "DTS",
            ir: &dts::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1HENR",
                field: "DTSEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1HRSTR",
                field: "DTSRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1HLPENR",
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
        name: "ETH",
        address: 0x40028000,
        registers: Some(PeripheralRegisters {
            kind: "eth",
            version: "v2b",
            block: "ETH",
            ir: &eth::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "ETHEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "ETHRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "ETHLPEN",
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
                signal: "CRS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "REF_CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "RX_CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "PHY_INTN",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "MDIO",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "COL",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "TX_EN",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "CRS_DV",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "RX_DV",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "TX_ER",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "RXD2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "RXD3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "RX_ER",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "TX_EN",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "TXD0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "TXD1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "RXD0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "MDC",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "MDIO",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "PPS_OUT",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "TX_ER",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "TXD3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "MDC",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "TXD0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "PPS_OUT",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "TXD2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "TX_CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "RXD0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "RXD1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "CRS_DV",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "RX_DV",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "CRS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "PTP_AUX_TS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "CRS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "RXD0",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "MDIO",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "TXD3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "RXD0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "RXD1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "CLK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "TX_ER",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "MDC",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "TX_EN",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "TXD1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "TXD0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "TXD1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "RX_ER",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "PPS_OUT",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "CRS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PH3",
                signal: "COL",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PH6",
                signal: "RXD2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PH7",
                signal: "RXD3",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PI10",
                signal: "RX_ER",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PJ1",
                signal: "PTP_AUX_TS",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PJ14",
                signal: "TXD0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PJ15",
                signal: "TXD1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PJ2",
                signal: "PHY_INTN",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PJ5",
                signal: "PPS_OUT",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PJ6",
                signal: "MDIO",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PJ7",
                signal: "MDC",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PK15",
                signal: "CRS_DV",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PK15",
                signal: "RX_DV",
                af: Some(12),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "GLOBAL",
                interrupt: "ETH",
            },
            PeripheralInterrupt {
                signal: "LPI",
                interrupt: "ETH",
            },
            PeripheralInterrupt {
                signal: "WKUP",
                interrupt: "ETH_WKUP",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "EXTI",
        address: 0x44022000,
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
                register: Some("CCIPR5"),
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
                pin: "PH13",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH14",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PI10",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PI9",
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
                register: Some("CCIPR5"),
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
            PeripheralPin {
                pin: "PK3",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PK4",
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
        name: "FDCAN3",
        address: 0x4000a000,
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
                register: Some("CCIPR5"),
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
                pin: "PD10",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "RX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PJ12",
                signal: "TX",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PJ13",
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
        address: 0x40022000,
        registers: Some(PeripheralRegisters {
            kind: "flash",
            version: "v5_h5_ef",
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
            idle_deepest_mode: PowerMode::Stop,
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
        name: "FMAC",
        address: 0x40023c00,
        registers: Some(PeripheralRegisters {
            kind: "fmac",
            version: "v1",
            block: "FMAC",
            ir: &fmac::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "FMACEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "FMACRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "FMACLPEN",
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
                signal: "READ",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(116),
            },
            PeripheralDmaChannel {
                signal: "READ",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(116),
            },
            PeripheralDmaChannel {
                signal: "WRITE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(117),
            },
            PeripheralDmaChannel {
                signal: "WRITE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(117),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "FMAC",
        }],
        afio: None,
    },
    Peripheral {
        name: "FMC",
        address: 0x47000400,
        registers: Some(PeripheralRegisters {
            kind: "fmc",
            version: "v4",
            block: "FMC",
            ir: &fmc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "FMCEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "FMCRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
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
                pin: "PA11",
                signal: "A17",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "ALE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "NBL1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "NBL2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "D31",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "NWE",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "SDNWE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "NOE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "NWE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "NWAIT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "SDNRAS",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "NBL1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "NBL3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "SDCKE1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "SDNE1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "NL",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "A25",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "INT",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "SDNWE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "NCE",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "NE2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "NCE",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "NE1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "SDNE0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "SDCKE0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "SDNE0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "SDCKE0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "NWAIT",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "NE1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "A17",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "ALE",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "INT",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "NCE",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "NE2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "A16",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "CLE",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "SDNCAS",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "D2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "DA2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "D3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "DA3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "D15",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "DA15",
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
                pin: "PD13",
                signal: "A18",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "D0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "DA0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "D1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "DA1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "CLK",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "NOE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "NWE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "NWAIT",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "NCE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "NE1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "D13",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "DA13",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "D14",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "DA14",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "NBL0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "NBL1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "NWAIT",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "D7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "DA7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "D8",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "DA8",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "D9",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "DA9",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "D10",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "DA10",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "D11",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "DA11",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "D12",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "DA12",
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
                signal: "D4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "DA4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "D5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "DA5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE9",
                signal: "D6",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PE9",
                signal: "DA6",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "A0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "A1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "SDNRAS",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF12",
                signal: "A6",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "A7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "A8",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "A9",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "A2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "A3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "A4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "A5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "D16",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "D17",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "D18",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "D19",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG0",
                signal: "A10",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "A11",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "NE3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "NE4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "SDCLK",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "A24",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "A25",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "SDNCAS",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "A12",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "A13",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG4",
                signal: "A14",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG4",
                signal: "BA0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "A15",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "BA1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "NE3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "INT",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "SDCLK",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "NCE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "NE2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH10",
                signal: "D20",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH11",
                signal: "D21",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH12",
                signal: "D3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH12",
                signal: "DA3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH13",
                signal: "D22",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH14",
                signal: "D23",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH15",
                signal: "D24",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "NBL0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "SDCKE0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH3",
                signal: "NBL2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH3",
                signal: "SDNE0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH5",
                signal: "SDNWE",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH6",
                signal: "SDNE1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PH7",
                signal: "SDCKE1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PI1",
                signal: "A24",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PI1",
                signal: "D25",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "D26",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PI3",
                signal: "D27",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PI4",
                signal: "D28",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PI6",
                signal: "D29",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PI7",
                signal: "D30",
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
        name: "GFXTIM",
        address: 0x40017400,
        registers: Some(PeripheralRegisters {
            kind: "gfxtim",
            version: "v1",
            block: "GFXTIM",
            ir: &gfxtim::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Clock("PCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "GFXTIMEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "GFXTIMRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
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
                pin: "PB5",
                signal: "LCKCAL",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "FCKCAL",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "LCKCAL",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "FCKCAL",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "TE",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "LCKCAL",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "FCKCAL",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "TE",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "TE",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PI15",
                signal: "TE",
                af: Some(5),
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
        address: 0x40020000,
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
                    source: "LPTIM2_CH1",
                },
                PeripheralTriggerSource {
                    value: 14,
                    source: "LPTIM2_CH2",
                },
                PeripheralTriggerSource {
                    value: 15,
                    source: "RTC_ALRA_TRG",
                },
                PeripheralTriggerSource {
                    value: 16,
                    source: "RTC_ALRB_TRG",
                },
                PeripheralTriggerSource {
                    value: 17,
                    source: "RTC_WUT_TRG",
                },
                PeripheralTriggerSource {
                    value: 18,
                    source: "GPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 19,
                    source: "GPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 20,
                    source: "GPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 21,
                    source: "GPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 22,
                    source: "GPDMA1_CH4_TC",
                },
                PeripheralTriggerSource {
                    value: 23,
                    source: "GPDMA1_CH5_TC",
                },
                PeripheralTriggerSource {
                    value: 24,
                    source: "GPDMA1_CH6_TC",
                },
                PeripheralTriggerSource {
                    value: 25,
                    source: "GPDMA1_CH7_TC",
                },
                PeripheralTriggerSource {
                    value: 26,
                    source: "GPDMA2_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 27,
                    source: "GPDMA2_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 28,
                    source: "GPDMA2_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 29,
                    source: "GPDMA2_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 30,
                    source: "GPDMA2_CH4_TC",
                },
                PeripheralTriggerSource {
                    value: 31,
                    source: "GPDMA2_CH5_TC",
                },
                PeripheralTriggerSource {
                    value: 32,
                    source: "GPDMA2_CH6_TC",
                },
                PeripheralTriggerSource {
                    value: 33,
                    source: "GPDMA2_CH7_TC",
                },
                PeripheralTriggerSource {
                    value: 34,
                    source: "TIM2_TRGO",
                },
                PeripheralTriggerSource {
                    value: 35,
                    source: "TIM15_TRGO",
                },
                PeripheralTriggerSource {
                    value: 36,
                    source: "TIM12_TRGO",
                },
                PeripheralTriggerSource {
                    value: 37,
                    source: "LPTIM3_CH1",
                },
                PeripheralTriggerSource {
                    value: 38,
                    source: "LPTIM3_CH2",
                },
                PeripheralTriggerSource {
                    value: 39,
                    source: "LPTIM4_AIT",
                },
                PeripheralTriggerSource {
                    value: 40,
                    source: "LPTIM5_CH1",
                },
                PeripheralTriggerSource {
                    value: 41,
                    source: "LPTIM5_CH2",
                },
                PeripheralTriggerSource {
                    value: 42,
                    source: "LPTIM6_CH1",
                },
                PeripheralTriggerSource {
                    value: 43,
                    source: "LPTIM6_CH2",
                },
                PeripheralTriggerSource {
                    value: 44,
                    source: "COMP1_OUT",
                },
                PeripheralTriggerSource {
                    value: 45,
                    source: "EVENTOUT",
                },
                PeripheralTriggerSource {
                    value: 46,
                    source: "COMP2_OUT",
                },
                PeripheralTriggerSource {
                    value: 47,
                    source: "DMA2D_TC",
                },
                PeripheralTriggerSource {
                    value: 48,
                    source: "DMA2D_CTC",
                },
                PeripheralTriggerSource {
                    value: 49,
                    source: "DMA2D_TW",
                },
                PeripheralTriggerSource {
                    value: 50,
                    source: "DMA2D_GPFLAG0",
                },
                PeripheralTriggerSource {
                    value: 51,
                    source: "DMA2D_GPFLAG1",
                },
                PeripheralTriggerSource {
                    value: 52,
                    source: "DMA2D_GPFLAG2",
                },
                PeripheralTriggerSource {
                    value: 53,
                    source: "DMA2D_GPFLAG3",
                },
                PeripheralTriggerSource {
                    value: 54,
                    source: "JPEG_IFT_TRG",
                },
                PeripheralTriggerSource {
                    value: 55,
                    source: "JPEG_IFNF_TRG",
                },
                PeripheralTriggerSource {
                    value: 56,
                    source: "JPEG_OFT_TRG",
                },
                PeripheralTriggerSource {
                    value: 57,
                    source: "JPEG_OFNE_TRG",
                },
                PeripheralTriggerSource {
                    value: 58,
                    source: "JPEG_EOC_TRG",
                },
                PeripheralTriggerSource {
                    value: 59,
                    source: "GFXTIM_EV1",
                },
                PeripheralTriggerSource {
                    value: 60,
                    source: "GFXTIM_EV2",
                },
                PeripheralTriggerSource {
                    value: 61,
                    source: "GFXTIM_EV3",
                },
                PeripheralTriggerSource {
                    value: 62,
                    source: "GFXTIM_EV4",
                },
                PeripheralTriggerSource {
                    value: 63,
                    source: "LTDC_LI",
                },
                PeripheralTriggerSource {
                    value: 64,
                    source: "GPDMA1_CH8_TC",
                },
                PeripheralTriggerSource {
                    value: 65,
                    source: "GPDMA1_CH9_TC",
                },
                PeripheralTriggerSource {
                    value: 66,
                    source: "GPDMA1_CH10_TC",
                },
                PeripheralTriggerSource {
                    value: 67,
                    source: "GPDMA1_CH11_TC",
                },
                PeripheralTriggerSource {
                    value: 68,
                    source: "GPDMA2_CH8_TC",
                },
                PeripheralTriggerSource {
                    value: 69,
                    source: "GPDMA2_CH9_TC",
                },
                PeripheralTriggerSource {
                    value: 70,
                    source: "GPDMA2_CH10_TC",
                },
                PeripheralTriggerSource {
                    value: 71,
                    source: "GPDMA2_CH11_TC",
                },
                PeripheralTriggerSource {
                    value: 72,
                    source: "PLAY1_OUT15",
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
        name: "GPDMA2",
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
                field: "GPDMA2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "GPDMA2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "GPDMA2LPEN",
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
                    source: "LPTIM2_CH1",
                },
                PeripheralTriggerSource {
                    value: 14,
                    source: "LPTIM2_CH2",
                },
                PeripheralTriggerSource {
                    value: 15,
                    source: "RTC_ALRA_TRG",
                },
                PeripheralTriggerSource {
                    value: 16,
                    source: "RTC_ALRB_TRG",
                },
                PeripheralTriggerSource {
                    value: 17,
                    source: "RTC_WUT_TRG",
                },
                PeripheralTriggerSource {
                    value: 18,
                    source: "GPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 19,
                    source: "GPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 20,
                    source: "GPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 21,
                    source: "GPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 22,
                    source: "GPDMA1_CH4_TC",
                },
                PeripheralTriggerSource {
                    value: 23,
                    source: "GPDMA1_CH5_TC",
                },
                PeripheralTriggerSource {
                    value: 24,
                    source: "GPDMA1_CH6_TC",
                },
                PeripheralTriggerSource {
                    value: 25,
                    source: "GPDMA1_CH7_TC",
                },
                PeripheralTriggerSource {
                    value: 26,
                    source: "GPDMA2_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 27,
                    source: "GPDMA2_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 28,
                    source: "GPDMA2_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 29,
                    source: "GPDMA2_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 30,
                    source: "GPDMA2_CH4_TC",
                },
                PeripheralTriggerSource {
                    value: 31,
                    source: "GPDMA2_CH5_TC",
                },
                PeripheralTriggerSource {
                    value: 32,
                    source: "GPDMA2_CH6_TC",
                },
                PeripheralTriggerSource {
                    value: 33,
                    source: "GPDMA2_CH7_TC",
                },
                PeripheralTriggerSource {
                    value: 34,
                    source: "TIM2_TRGO",
                },
                PeripheralTriggerSource {
                    value: 35,
                    source: "TIM15_TRGO",
                },
                PeripheralTriggerSource {
                    value: 36,
                    source: "TIM12_TRGO",
                },
                PeripheralTriggerSource {
                    value: 37,
                    source: "LPTIM3_CH1",
                },
                PeripheralTriggerSource {
                    value: 38,
                    source: "LPTIM3_CH2",
                },
                PeripheralTriggerSource {
                    value: 39,
                    source: "LPTIM4_AIT",
                },
                PeripheralTriggerSource {
                    value: 40,
                    source: "LPTIM5_CH1",
                },
                PeripheralTriggerSource {
                    value: 41,
                    source: "LPTIM5_CH2",
                },
                PeripheralTriggerSource {
                    value: 42,
                    source: "LPTIM6_CH1",
                },
                PeripheralTriggerSource {
                    value: 43,
                    source: "LPTIM6_CH2",
                },
                PeripheralTriggerSource {
                    value: 44,
                    source: "COMP1_OUT",
                },
                PeripheralTriggerSource {
                    value: 45,
                    source: "EVENTOUT",
                },
                PeripheralTriggerSource {
                    value: 46,
                    source: "COMP2_OUT",
                },
                PeripheralTriggerSource {
                    value: 47,
                    source: "DMA2D_TC",
                },
                PeripheralTriggerSource {
                    value: 48,
                    source: "DMA2D_CTC",
                },
                PeripheralTriggerSource {
                    value: 49,
                    source: "DMA2D_TW",
                },
                PeripheralTriggerSource {
                    value: 50,
                    source: "DMA2D_GPFLAG0",
                },
                PeripheralTriggerSource {
                    value: 51,
                    source: "DMA2D_GPFLAG1",
                },
                PeripheralTriggerSource {
                    value: 52,
                    source: "DMA2D_GPFLAG2",
                },
                PeripheralTriggerSource {
                    value: 53,
                    source: "DMA2D_GPFLAG3",
                },
                PeripheralTriggerSource {
                    value: 54,
                    source: "JPEG_IFT_TRG",
                },
                PeripheralTriggerSource {
                    value: 55,
                    source: "JPEG_IFNF_TRG",
                },
                PeripheralTriggerSource {
                    value: 56,
                    source: "JPEG_OFT_TRG",
                },
                PeripheralTriggerSource {
                    value: 57,
                    source: "JPEG_OFNE_TRG",
                },
                PeripheralTriggerSource {
                    value: 58,
                    source: "JPEG_EOC_TRG",
                },
                PeripheralTriggerSource {
                    value: 59,
                    source: "GFXTIM_EV1",
                },
                PeripheralTriggerSource {
                    value: 60,
                    source: "GFXTIM_EV2",
                },
                PeripheralTriggerSource {
                    value: 61,
                    source: "GFXTIM_EV3",
                },
                PeripheralTriggerSource {
                    value: 62,
                    source: "GFXTIM_EV4",
                },
                PeripheralTriggerSource {
                    value: 63,
                    source: "LTDC_LI",
                },
                PeripheralTriggerSource {
                    value: 64,
                    source: "GPDMA1_CH8_TC",
                },
                PeripheralTriggerSource {
                    value: 65,
                    source: "GPDMA1_CH9_TC",
                },
                PeripheralTriggerSource {
                    value: 66,
                    source: "GPDMA1_CH10_TC",
                },
                PeripheralTriggerSource {
                    value: 67,
                    source: "GPDMA1_CH11_TC",
                },
                PeripheralTriggerSource {
                    value: 68,
                    source: "GPDMA2_CH8_TC",
                },
                PeripheralTriggerSource {
                    value: 69,
                    source: "GPDMA2_CH9_TC",
                },
                PeripheralTriggerSource {
                    value: 70,
                    source: "GPDMA2_CH10_TC",
                },
                PeripheralTriggerSource {
                    value: 71,
                    source: "GPDMA2_CH11_TC",
                },
                PeripheralTriggerSource {
                    value: 72,
                    source: "PLAY1_OUT15",
                },
            ],
        }],
        interrupts: &[
            PeripheralInterrupt {
                signal: "CH0",
                interrupt: "GPDMA2_CHANNEL0",
            },
            PeripheralInterrupt {
                signal: "CH1",
                interrupt: "GPDMA2_CHANNEL1",
            },
            PeripheralInterrupt {
                signal: "CH10",
                interrupt: "GPDMA2_CHANNEL10",
            },
            PeripheralInterrupt {
                signal: "CH11",
                interrupt: "GPDMA2_CHANNEL11",
            },
            PeripheralInterrupt {
                signal: "CH2",
                interrupt: "GPDMA2_CHANNEL2",
            },
            PeripheralInterrupt {
                signal: "CH3",
                interrupt: "GPDMA2_CHANNEL3",
            },
            PeripheralInterrupt {
                signal: "CH4",
                interrupt: "GPDMA2_CHANNEL4",
            },
            PeripheralInterrupt {
                signal: "CH5",
                interrupt: "GPDMA2_CHANNEL5",
            },
            PeripheralInterrupt {
                signal: "CH6",
                interrupt: "GPDMA2_CHANNEL6",
            },
            PeripheralInterrupt {
                signal: "CH7",
                interrupt: "GPDMA2_CHANNEL7",
            },
            PeripheralInterrupt {
                signal: "CH8",
                interrupt: "GPDMA2_CHANNEL8",
            },
            PeripheralInterrupt {
                signal: "CH9",
                interrupt: "GPDMA2_CHANNEL9",
            },
        ],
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
        address: 0x42022000,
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
                field: "GPIOIEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "GPIOIRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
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
        name: "GPIOJ",
        address: 0x42022400,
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
                field: "GPIOJEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "GPIOJRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "GPIOJLPEN",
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
        name: "GPIOK",
        address: 0x42022800,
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
                field: "GPIOKEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "GPIOKRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "GPIOKLPEN",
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
        name: "GTZC",
        address: 0x40032400,
        registers: Some(PeripheralRegisters {
            kind: "gtzc",
            version: "v1",
            block: "TZSC",
            ir: &gtzc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "TZSC1EN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
                field: "TZSC1LPEN",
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
        name: "GTZC_MPCBB1",
        address: 0x40032c00,
        registers: Some(PeripheralRegisters {
            kind: "gtzc",
            version: "v1",
            block: "MPCBB",
            ir: &gtzc::REGISTERS,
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
        name: "GTZC_MPCBB2",
        address: 0x40033000,
        registers: Some(PeripheralRegisters {
            kind: "gtzc",
            version: "v1",
            block: "MPCBB",
            ir: &gtzc::REGISTERS,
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
        name: "GTZC_MPCBB3",
        address: 0x40033400,
        registers: Some(PeripheralRegisters {
            kind: "gtzc",
            version: "v1",
            block: "MPCBB",
            ir: &gtzc::REGISTERS,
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
        name: "GTZC_MPCBB4",
        address: 0x40033800,
        registers: Some(PeripheralRegisters {
            kind: "gtzc",
            version: "v1",
            block: "MPCBB",
            ir: &gtzc::REGISTERS,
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
        name: "GTZC_MPCBB5",
        address: 0x40033c00,
        registers: Some(PeripheralRegisters {
            kind: "gtzc",
            version: "v1",
            block: "MPCBB",
            ir: &gtzc::REGISTERS,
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
        name: "GTZC_TZIC",
        address: 0x40032800,
        registers: Some(PeripheralRegisters {
            kind: "gtzc",
            version: "v1",
            block: "TZIC",
            ir: &gtzc::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "GLOBAL",
                interrupt: "GTZC",
            },
            PeripheralInterrupt {
                signal: "GTZC",
                interrupt: "GTZC",
            },
            PeripheralInterrupt {
                signal: "ILA",
                interrupt: "GTZC",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "GTZC_TZSC",
        address: 0x40032400,
        registers: Some(PeripheralRegisters {
            kind: "gtzc",
            version: "v1",
            block: "TZSC",
            ir: &gtzc::REGISTERS,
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
                request: Some(111),
            },
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(111),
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
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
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
                pin: "PD13",
                signal: "SDA",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PK10",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PK9",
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
                request: Some(12),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(12),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(13),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(13),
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
            active_deepest_mode: PowerMode::Stop,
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
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "SCL",
                af: Some(6),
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
            PeripheralPin {
                pin: "PH4",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH5",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH6",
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
                request: Some(15),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(15),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(16),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(16),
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
        address: 0x44002800,
        registers: Some(PeripheralRegisters {
            kind: "i2c",
            version: "v3",
            block: "I2C",
            ir: &i2c::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("I2C3SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB3ENR",
                field: "I2C3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB3RSTR",
                field: "I2C3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
                field: "I2C3LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop,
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
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "SMBA",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PH7",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH8",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PJ13",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PJ14",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PJ15",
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
                request: Some(18),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(18),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(19),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(19),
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
        address: 0x44002c00,
        registers: Some(PeripheralRegisters {
            kind: "i2c",
            version: "v3",
            block: "I2C",
            ir: &i2c::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("I2C4SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB3ENR",
                field: "I2C4EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB3RSTR",
                field: "I2C4RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
                field: "I2C4LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB5",
                signal: "SMBA",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "SCL",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "SDA",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "SCL",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "SDA",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH10",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH11",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH12",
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
                request: Some(124),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(124),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(125),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(125),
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
            PeripheralPin {
                pin: "PH11",
                signal: "SCL",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH12",
                signal: "SDA",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PK10",
                signal: "SDA",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PK9",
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
                dma: Some("GPDMA1"),
                request: Some(120),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(120),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(121),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(121),
            },
            PeripheralDmaChannel {
                signal: "TC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(122),
            },
            PeripheralDmaChannel {
                signal: "TC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(122),
            },
            PeripheralDmaChannel {
                signal: "RS",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(123),
            },
            PeripheralDmaChannel {
                signal: "RS",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(123),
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
        address: 0x44003000,
        registers: Some(PeripheralRegisters {
            kind: "i3c",
            version: "v1",
            block: "I3C",
            ir: &i3c::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("I3C2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB3ENR",
                field: "I3C2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB3RSTR",
                field: "I3C2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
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
                pin: "PB10",
                signal: "SCL",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "SDA",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "SDA",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "SDA",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "SCL",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "SDA",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "SCL",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH4",
                signal: "SCL",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PH5",
                signal: "SDA",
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
                request: Some(136),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(136),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(137),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(137),
            },
            PeripheralDmaChannel {
                signal: "TC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(138),
            },
            PeripheralDmaChannel {
                signal: "TC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(138),
            },
            PeripheralDmaChannel {
                signal: "RS",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(139),
            },
            PeripheralDmaChannel {
                signal: "RS",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(139),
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
        name: "JPEG",
        address: 0x4002b000,
        registers: Some(PeripheralRegisters {
            kind: "jpeg",
            version: "v1",
            block: "JPEG",
            ir: &jpeg::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "JPEGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "JPEGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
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
                request: Some(140),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(140),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(141),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(141),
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
            active_deepest_mode: PowerMode::Stop,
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
                pin: "PH13",
                signal: "IN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "IN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PI11",
                signal: "CH2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PJ11",
                signal: "ETR",
                af: Some(4),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(102),
            },
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(102),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(103),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(103),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(104),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(104),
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
        address: 0x40009400,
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
                field: Some("LPTIM2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1HENR",
                field: "LPTIM2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1HRSTR",
                field: "LPTIM2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1HLPENR",
                field: "LPTIM2LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA10",
                signal: "IN2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "CH1",
                af: Some(3),
            },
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
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "ETR",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "IN1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "CH1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PJ4",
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
                dma: Some("GPDMA1"),
                request: Some(105),
            },
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(105),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(106),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(106),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(107),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(107),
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
        address: 0x44004800,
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
                field: Some("LPTIM3SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB3ENR",
                field: "LPTIM3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB3RSTR",
                field: "LPTIM3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
                field: "LPTIM3LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA15",
                signal: "IN2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "CH2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "IN1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "ETR",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "IN1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "CH1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "IN2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "IN1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "IN1",
                af: Some(14),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(127),
            },
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(127),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(128),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(128),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(129),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(129),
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
        address: 0x44004c00,
        registers: Some(PeripheralRegisters {
            kind: "lptim",
            version: "v2a",
            block: "LPTIM_BASIC",
            ir: &lptim::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
                field: Some("LPTIM4SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB3ENR",
                field: "LPTIM4EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB3RSTR",
                field: "LPTIM4RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
                field: "LPTIM4LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PD13",
                signal: "IN1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "ETR",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "OUT",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG0",
                signal: "IN1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG4",
                signal: "ETR",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "OUT",
                af: Some(14),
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
        address: 0x44005000,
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
                field: Some("LPTIM5SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB3ENR",
                field: "LPTIM5EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB3RSTR",
                field: "LPTIM5RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
                field: "LPTIM5LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB2",
                signal: "ETR",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "CH1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "CH2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "IN1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "IN2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "CH1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "CH2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "IN1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "IN2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "CH2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "IN1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "ETR",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PJ8",
                signal: "ETR",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PJ9",
                signal: "IN1",
                af: Some(13),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(130),
            },
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(130),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(131),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(131),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(132),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(132),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "LPTIM5",
        }],
        afio: None,
    },
    Peripheral {
        name: "LPTIM6",
        address: 0x44005400,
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
                field: Some("LPTIM6SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB3ENR",
                field: "LPTIM6EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB3RSTR",
                field: "LPTIM6RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
                field: "LPTIM6LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB3",
                signal: "ETR",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF12",
                signal: "CH2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "IN1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "IN2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "ETR",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK0",
                signal: "IN1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PK1",
                signal: "IN2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PK2",
                signal: "CH1",
                af: Some(13),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(133),
            },
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(133),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(134),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(134),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(135),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(135),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "LPTIM6",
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
                register: Some("CCIPR3"),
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
            active_deepest_mode: PowerMode::Stop,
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
                pin: "PI12",
                signal: "TX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PI13",
                signal: "RX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PI14",
                signal: "CTS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PI15",
                signal: "DE",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PI15",
                signal: "RTS",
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
                request: Some(45),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(45),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(46),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(46),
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
        address: 0x40016c00,
        registers: Some(PeripheralRegisters {
            kind: "ltdc",
            version: "v1",
            block: "LTDC",
            ir: &ltdc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR5"),
                field: Some("LTDCSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "LTDCEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "LTDCRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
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
                signal: "G6",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "B7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "R6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "R5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "R4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "B6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "R0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "B5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "B4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "G5",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "B3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "B2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "CLK",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "R7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "R4",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "B3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "G4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "G7",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "R1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "G0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "R3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "HSYNC",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "R2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "G7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "G6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "G5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "G3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "G2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "B0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "VSYNC",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "G4",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "HSYNC",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "VSYNC",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "DE",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "G1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "G0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "R1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "R0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "B1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "R2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "DE",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "R7",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "R6",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "G2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "B1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "CLK",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "G7",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "B4",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "B7",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "B2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "R3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "R5",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "R4",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "B5",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "R1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "B0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "R0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "G1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "G3",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "B6",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "R2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "G6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF12",
                signal: "CLK",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "B6",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "G5",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "B7",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "DE",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "G3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "R7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "B1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "B6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "B4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "G4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "B0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "G2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "R2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "G0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG4",
                signal: "VSYNC",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "HSYNC",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "R5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "B2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "B5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH13",
                signal: "R3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH14",
                signal: "R6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH15",
                signal: "G1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH4",
                signal: "R7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "R7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PI0",
                signal: "B1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PI11",
                signal: "B1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PI12",
                signal: "R5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PI13",
                signal: "G5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PI14",
                signal: "B7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PI15",
                signal: "R4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PI3",
                signal: "DE",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PI5",
                signal: "R0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PJ10",
                signal: "HSYNC",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PJ11",
                signal: "VSYNC",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PJ12",
                signal: "G7",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PJ13",
                signal: "B5",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PJ14",
                signal: "R6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PJ15",
                signal: "G6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PJ3",
                signal: "G1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PJ4",
                signal: "G2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PJ8",
                signal: "R1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PJ9",
                signal: "CLK",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK11",
                signal: "B0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK12",
                signal: "B3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK13",
                signal: "B2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK14",
                signal: "R3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK15",
                signal: "G0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK5",
                signal: "G3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PK6",
                signal: "G4",
                af: Some(13),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "LCD_GBL_ERROR",
            },
            PeripheralInterrupt {
                signal: "LO",
                interrupt: "LCD",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "MDF1",
        address: 0x40025000,
        registers: Some(PeripheralRegisters {
            kind: "mdf",
            version: "u5",
            block: "MDF",
            ir: &mdf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR5"),
                field: Some("MDF1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "MDF1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "MDF1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1LPENR",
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
                pin: "PC0",
                signal: "CKI1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "SDI1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "SDI3",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "CCK0",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "SDI3",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "CKI3",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "SDI1",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "SDI4",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "CKI5",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "SDI5",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "CCK0",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "CKI2",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "SDI2",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "CCK1",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "SDI1",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "CKI0",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "SDI0",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE9",
                signal: "CKI4",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "SDI3",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "CKI1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "CCK0",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG4",
                signal: "CKI0",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "SDI0",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "CCK1",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PH14",
                signal: "CKI3",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH15",
                signal: "SDI3",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "CKI2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PH3",
                signal: "SDI2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PI1",
                signal: "CKI4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PI12",
                signal: "CKI5",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PI13",
                signal: "SDI5",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "SDI4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PI6",
                signal: "CKI5",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PI7",
                signal: "SDI5",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PJ0",
                signal: "CKI1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PJ1",
                signal: "SDI1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PJ12",
                signal: "CKI0",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PJ13",
                signal: "SDI0",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PJ2",
                signal: "CCK0",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PJ3",
                signal: "SDI4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PJ4",
                signal: "CCK1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PJ8",
                signal: "CKI4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PK0",
                signal: "SDI2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PK1",
                signal: "CKI2",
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
                request: Some(144),
            },
            PeripheralDmaChannel {
                signal: "FLT0",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(144),
            },
            PeripheralDmaChannel {
                signal: "FLT1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(145),
            },
            PeripheralDmaChannel {
                signal: "FLT1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(145),
            },
            PeripheralDmaChannel {
                signal: "FLT2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(146),
            },
            PeripheralDmaChannel {
                signal: "FLT2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(146),
            },
            PeripheralDmaChannel {
                signal: "FLT3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(147),
            },
            PeripheralDmaChannel {
                signal: "FLT3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(147),
            },
            PeripheralDmaChannel {
                signal: "FLT4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(148),
            },
            PeripheralDmaChannel {
                signal: "FLT4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(148),
            },
            PeripheralDmaChannel {
                signal: "FLT5",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(149),
            },
            PeripheralDmaChannel {
                signal: "FLT5",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(149),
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
        name: "OCTOSPI1",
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
                register: Some("CCIPR4"),
                field: Some("OCTOSPI1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "OCTOSPI1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "OCTOSPI1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "OCTOSPI1LPEN",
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
                signal: "OCTOSPI1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(57),
            },
            PeripheralDmaChannel {
                signal: "OCTOSPI1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(57),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "OCTOSPI1",
        }],
        afio: None,
    },
    Peripheral {
        name: "OCTOSPI2",
        address: 0x47002400,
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
                register: Some("CCIPR5"),
                field: Some("OCTOSPI2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "OCTOSPI2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "OCTOSPI2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "OCTOSPI2LPEN",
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
                signal: "OCTOSPI2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(143),
            },
            PeripheralDmaChannel {
                signal: "OCTOSPI2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(143),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "OCTOSPI2",
        }],
        afio: None,
    },
    Peripheral {
        name: "OCTOSPIM",
        address: 0x47003400,
        registers: Some(PeripheralRegisters {
            kind: "octospim",
            version: "v2",
            block: "OCTOSPIM",
            ir: &octospim::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "OCTOSPIMEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "OCTOSPIMRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "OCTOSPIMLPEN",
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
                signal: "P1_DQS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "P1_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "P2_IO6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "P2_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "P1_CLK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "P2_IO5",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "P1_IO3",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "P1_IO2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "P2_DQS",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "P2_IO3",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "P1_IO1",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "P2_NCS1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "P1_IO0",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "P1_NCLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "P1_NCS1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "P1_NCLK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "P1_CLK",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "P1_CLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "P1_DQS",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "P1_CLK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "P1_NCLK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "P2_CLK",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "P1_NCS1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "P1_IO7",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "P1_IO4",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "P1_IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "P1_NCS1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "P2_IO7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "P1_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "P1_IO5",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "P1_IO0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "P1_IO6",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "P1_DQS",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "P1_IO5",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "P1_IO6",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "P1_IO0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "P1_NCS2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "P2_DQS",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "P1_IO0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "P1_IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "P1_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "P2_CLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "P2_NCLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "P1_NCS2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "P2_IO1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "P2_IO0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "P1_IO4",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "P1_IO5",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "P1_IO6",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "P2_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "P1_IO7",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "P1_NCS2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "P1_IO7",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "P1_NCS1",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "P2_NCS2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "P2_CLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "P2_NCS1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "P1_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "P2_IO0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "P2_IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "P2_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "P2_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "P1_IO4",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "P1_IO5",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PE9",
                signal: "P1_IO6",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "P1_CLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "P1_NCLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "P2_NCS2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "P2_NCS2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "P2_DQS",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "P1_IO3",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "P1_IO2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "P1_IO0",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "P1_IO1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG0",
                signal: "P2_IO0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "P2_IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "P1_IO5",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "P2_IO6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "P2_CLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "P2_NCS1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "P1_IO7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "P2_IO7",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "P2_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "P2_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG4",
                signal: "P2_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "P2_IO5",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "P1_NCS1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "P2_NCS1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "P2_CLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "P2_NCLK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "P1_IO4",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "P1_IO6",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH10",
                signal: "P2_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH11",
                signal: "P2_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH12",
                signal: "P2_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH13",
                signal: "P2_IO5",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PH14",
                signal: "P2_IO6",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PH15",
                signal: "P2_IO7",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "P1_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "P2_CLK",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PH3",
                signal: "P1_IO5",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH3",
                signal: "P2_NCLK",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PH6",
                signal: "P2_IO0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PH7",
                signal: "P2_IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PJ0",
                signal: "P1_NCS2",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PJ1",
                signal: "P1_DQS",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PJ2",
                signal: "P2_NCS2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PJ3",
                signal: "P2_DQS",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PJ5",
                signal: "P2_NCS1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PJ6",
                signal: "P2_IO0",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PJ7",
                signal: "P2_IO1",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PK0",
                signal: "P2_IO2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PK1",
                signal: "P2_IO3",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PK13",
                signal: "P2_IO5",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PK14",
                signal: "P2_IO6",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PK15",
                signal: "P2_IO7",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PK2",
                signal: "P2_IO4",
                af: Some(10),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "OPAMP1",
        address: 0x40003400,
        registers: Some(PeripheralRegisters {
            kind: "opamp",
            version: "v4",
            block: "OPAMP",
            ir: &opamp::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "OPAMPEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "OPAMPRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "OPAMPLPEN",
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
                signal: "VINM",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "VINM1",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "VINP",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "VINP2",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "VOUT",
                af: None,
            },
            PeripheralPin {
                pin: "PE11",
                signal: "VINP",
                af: None,
            },
            PeripheralPin {
                pin: "PE11",
                signal: "VINP0",
                af: None,
            },
            PeripheralPin {
                pin: "PE12",
                signal: "VINP",
                af: None,
            },
            PeripheralPin {
                pin: "PE13",
                signal: "VINM",
                af: None,
            },
            PeripheralPin {
                pin: "PE13",
                signal: "VINM0",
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
        name: "OTFDEC1",
        address: 0x46005000,
        registers: Some(PeripheralRegisters {
            kind: "otfdec",
            version: "v1",
            block: "OTFDEC",
            ir: &otfdec::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "OTFDEC1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "OTFDEC1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "OTFDEC1LPEN",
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
            interrupt: "OTFDEC1",
        }],
        afio: None,
    },
    Peripheral {
        name: "OTFDEC2",
        address: 0x46005400,
        registers: Some(PeripheralRegisters {
            kind: "otfdec",
            version: "v1",
            block: "OTFDEC",
            ir: &otfdec::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Clock("HCLK4"),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "OTFDEC2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "OTFDEC2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
                field: "OTFDEC2LPEN",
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
            interrupt: "OTFDEC2",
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
        name: "PLAY1",
        address: 0x44008000,
        registers: Some(PeripheralRegisters {
            kind: "play",
            version: "v1",
            block: "PLAY",
            ir: &play::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("PLAY1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB3ENR",
                field: "PLAY1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB3RSTR",
                field: "PLAY1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
                field: "PLAY1LPEN",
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
                signal: "IN15",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "IN0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "OUT0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "IN1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "OUT1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "IN5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "OUT5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "IN6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "OUT6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "IN7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "IN2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "OUT2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "IN3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "OUT3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "IN4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "OUT4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "OUT7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "IN8",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "OUT12",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE11",
                signal: "IN13",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "OUT13",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "IN14",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "OUT14",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "OUT15",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "OUT8",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "IN9",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "OUT9",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "IN10",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "OUT10",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "IN11",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "OUT11",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE9",
                signal: "IN12",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "IN0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "IN1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "IN2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "OUT0",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "OUT1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "IN3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "OUT9",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "OUT10",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH10",
                signal: "OUT13",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH11",
                signal: "OUT14",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH12",
                signal: "OUT15",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "OUT2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH3",
                signal: "OUT3",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH6",
                signal: "OUT11",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PH7",
                signal: "OUT12",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PJ0",
                signal: "IN4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PJ1",
                signal: "OUT4",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PJ2",
                signal: "IN5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PJ5",
                signal: "IN6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PJ6",
                signal: "OUT5",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PJ7",
                signal: "IN7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK0",
                signal: "IN8",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK1",
                signal: "OUT6",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK10",
                signal: "IN15",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK2",
                signal: "IN9",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK3",
                signal: "IN10",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK4",
                signal: "OUT7",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK5",
                signal: "IN11",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK6",
                signal: "IN12",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK7",
                signal: "OUT8",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK8",
                signal: "IN13",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PK9",
                signal: "IN14",
                af: Some(14),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "PLAY1",
        }],
        afio: None,
    },
    Peripheral {
        name: "PSSI",
        address: 0x4202c400,
        registers: Some(PeripheralRegisters {
            kind: "pssi",
            version: "v1",
            block: "PSSI",
            ir: &pssi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "DCMI_PSSIEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "DCMI_PSSIRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "DCMI_PSSILPEN",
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
                signal: "D1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "D11",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "DE",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "D14",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "PDCK",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "D3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "D0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "D2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "D7",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "D10",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "D5",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "RDY",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "D6",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "D7",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "D8",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "D4",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "D9",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "D15",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "D0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "D1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "D2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "D3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "D12",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "D13",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "D15",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "D11",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "D5",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "D10",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "D2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "D3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "D0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "DE",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE14",
                signal: "RDY",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE15",
                signal: "PDCK",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "D3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "D4",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "D6",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "D7",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "D8",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "D11",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "D15",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "D12",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "D6",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "D2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "D3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "D11",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "D15",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "D13",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "D12",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "D13",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "RDY",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH10",
                signal: "D1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH11",
                signal: "D2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH12",
                signal: "D3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH13",
                signal: "D3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH14",
                signal: "D4",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH15",
                signal: "D11",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH4",
                signal: "D14",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH6",
                signal: "D8",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH7",
                signal: "D9",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH8",
                signal: "DE",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "D0",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI0",
                signal: "D13",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI1",
                signal: "D8",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI10",
                signal: "D14",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI11",
                signal: "D15",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "D9",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI3",
                signal: "D10",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI4",
                signal: "D5",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI5",
                signal: "RDY",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI6",
                signal: "D6",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PI7",
                signal: "D7",
                af: Some(13),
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
        address: 0x44020800,
        registers: Some(PeripheralRegisters {
            kind: "pwr",
            version: "h5_ef",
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
                pin: "PB15",
                signal: "PVD_IN",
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
                pin: "PD3",
                signal: "WKUP8",
                af: None,
            },
            PeripheralPin {
                pin: "PI8",
                signal: "WKUP3",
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
        address: 0x40026000,
        registers: Some(PeripheralRegisters {
            kind: "ramcfg",
            version: "h5_ef",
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
            idle_deepest_mode: PowerMode::Stop,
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
        name: "RCC",
        address: 0x44020c00,
        registers: Some(PeripheralRegisters {
            kind: "rcc",
            version: "h5_ef",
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
                interrupt: "CRS",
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
                register: Some("CCIPR5"),
                field: Some("RNGSEL"),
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
        address: 0x44007800,
        registers: Some(PeripheralRegisters {
            kind: "rtc",
            version: "v3_h5",
            block: "RTC",
            ir: &rtc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("BDCR"),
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
            idle_deepest_mode: PowerMode::Stop,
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
            PeripheralPin {
                pin: "PI8",
                signal: "OUT2",
                af: None,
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
                request: Some(118),
            },
            PeripheralDmaChannel {
                signal: "OUT",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(118),
            },
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(119),
            },
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(119),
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
        address: 0x40015400,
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
                register: Some("CCIPR5"),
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
                pin: "PC0",
                signal: "MCLK_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "D1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "SD_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "SCK_B",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "D3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "CK1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "D3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "FS_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "SCK_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "MCLK_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "CK1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "D1",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "FS_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "FS_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "D1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD6",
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
                pin: "PE4",
                signal: "D2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "FS_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "CK2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "SCK_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "D1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "SD_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "D3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "SD_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "MCLK_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "SCK_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "FS_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "CK2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "MCLK_A",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PI10",
                signal: "SCK_A",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PI11",
                signal: "MCLK_A",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PI12",
                signal: "SD_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PI13",
                signal: "MCLK_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PI14",
                signal: "SCK_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PI15",
                signal: "FS_B",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PI9",
                signal: "FS_A",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PJ12",
                signal: "SD_A",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PJ14",
                signal: "SD_A",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PJ2",
                signal: "FS_A",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PK0",
                signal: "D2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PK1",
                signal: "CK2",
                af: Some(2),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "A",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(53),
            },
            PeripheralDmaChannel {
                signal: "A",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(53),
            },
            PeripheralDmaChannel {
                signal: "B",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(54),
            },
            PeripheralDmaChannel {
                signal: "B",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(54),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "A",
                interrupt: "SAI1",
            },
            PeripheralInterrupt {
                signal: "B",
                interrupt: "SAI1",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "SAI2",
        address: 0x40015800,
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
                register: Some("CCIPR5"),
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
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "SCK_B",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "FS_B",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "SD_A",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "SD_A",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "FS_A",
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
                pin: "PE6",
                signal: "MCLK_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "SD_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "SD_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "FS_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PH2",
                signal: "SCK_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PH3",
                signal: "MCLK_B",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PI4",
                signal: "MCLK_A",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PI5",
                signal: "SCK_A",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PI6",
                signal: "SD_A",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PI7",
                signal: "FS_A",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PJ10",
                signal: "FS_A",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PJ11",
                signal: "SCK_A",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PJ9",
                signal: "MCLK_A",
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
                request: Some(55),
            },
            PeripheralDmaChannel {
                signal: "A",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(55),
            },
            PeripheralDmaChannel {
                signal: "B",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(56),
            },
            PeripheralDmaChannel {
                signal: "B",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(56),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "A",
                interrupt: "SAI2",
            },
            PeripheralInterrupt {
                signal: "B",
                interrupt: "SAI2",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "SDMMC1",
        address: 0x46008000,
        registers: Some(PeripheralRegisters {
            kind: "sdmmc",
            version: "v3_u5",
            block: "SDMMC",
            ir: &sdmmc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("SDMMC1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "SDMMC1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "SDMMC1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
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
                pin: "PA10",
                signal: "D0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "CMD",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "CKIN",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "D4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "CDIR",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "D5",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "D2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "D3",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "CK",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "D0DIR",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "D6",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "D123DIR",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "D7",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "D0",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "D1",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "D0DIR",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "D123DIR",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "CMD",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "D4",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF12",
                signal: "CKIN",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF12",
                signal: "D5",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "CDIR",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF13",
                signal: "D6",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "D123DIR",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "D7",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF15",
                signal: "CMD",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "D0",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "D1",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "D2",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "D3",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG0",
                signal: "CK",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PK10",
                signal: "CDIR",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PK10",
                signal: "D5",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PK11",
                signal: "D0DIR",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PK11",
                signal: "D6",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PK12",
                signal: "D123DIR",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PK12",
                signal: "D7",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PK3",
                signal: "D0",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PK4",
                signal: "D1",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PK5",
                signal: "D2",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PK6",
                signal: "D3",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PK7",
                signal: "CMD",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PK8",
                signal: "CK",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PK9",
                signal: "CKIN",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PK9",
                signal: "D4",
                af: Some(8),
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
        address: 0x46008c00,
        registers: Some(PeripheralRegisters {
            kind: "sdmmc",
            version: "v3_u5",
            block: "SDMMC",
            ir: &sdmmc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("SDMMC2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "SDMMC2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "SDMMC2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4LPENR",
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
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "D4",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "D1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "D3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "CKIN",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "D5",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "D4",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "CKIN",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "D5",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "CK",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "D6",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "D7",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC6",
                signal: "D6",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "D7",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "CK",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD7",
                signal: "CMD",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "D0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "D2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "D3",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "D4",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "D5",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "D6",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "CKIN",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "D7",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "D1",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "D2",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "D3",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "D6",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "D7",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "D0",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PH15",
                signal: "CKIN",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PI1",
                signal: "D0",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "D1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PI3",
                signal: "D2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PI4",
                signal: "D3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PI6",
                signal: "CMD",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PI7",
                signal: "CK",
                af: Some(9),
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
            active_deepest_mode: PowerMode::Stop,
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
                pin: "PA4",
                signal: "I2S_WS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA4",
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
                pin: "PA8",
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "RDY",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "I2S_CK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "SCK",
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
                pin: "PC4",
                signal: "I2S_MCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "I2S_MCK",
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
                pin: "PE11",
                signal: "RDY",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "I2S_WS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "I2S_CK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "I2S_MCK",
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
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PI5",
                signal: "I2S_MCK",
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
                request: Some(6),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(6),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(7),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(7),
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
                register: Some("CCIPR3"),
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
            active_deepest_mode: PowerMode::Stop,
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
                pin: "PA3",
                signal: "I2S_WS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "NSS",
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
                pin: "PB11",
                signal: "RDY",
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
                pin: "PB14",
                signal: "I2S_SDI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "I2S_SDO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "MOSI",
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
                pin: "PB9",
                signal: "I2S_WS",
                af: Some(5),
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
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "I2S_SDI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "MISO",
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
                pin: "PC6",
                signal: "I2S_MCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "I2S_MCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "I2S_CK",
                af: Some(5),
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
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "MOSI",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PI0",
                signal: "I2S_WS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PI0",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PI1",
                signal: "I2S_CK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PI1",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "I2S_SDI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PI3",
                signal: "I2S_SDO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PI3",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PI4",
                signal: "RDY",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PJ12",
                signal: "I2S_MCK",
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
                request: Some(8),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(8),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(9),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(9),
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
                register: Some("CCIPR3"),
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
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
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
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "I2S_WS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA4",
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
                pin: "PB3",
                signal: "I2S_CK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "SCK",
                af: Some(6),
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
                pin: "PC7",
                signal: "I2S_MCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "I2S_SDO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "I2S_MCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "RDY",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "I2S_SDI",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF14",
                signal: "MISO",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PK11",
                signal: "I2S_MCK",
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
                request: Some(10),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(10),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(11),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(11),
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
        address: 0x40014c00,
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
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB11",
                signal: "RDY",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "RDY",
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
                pin: "PE4",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PK4",
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PK5",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PK6",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PK7",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PK8",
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
                request: Some(47),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(47),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(48),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(48),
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
        address: 0x44002000,
        registers: Some(PeripheralRegisters {
            kind: "spi",
            version: "v5_i2s",
            block: "SPI",
            ir: &spi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK3",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("SPI5SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB3ENR",
                field: "SPI5EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB3RSTR",
                field: "SPI5RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
                field: "SPI5LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PF11",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF7",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH10",
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH4",
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH5",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH6",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH7",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH8",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "NSS",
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
                request: Some(49),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(49),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(50),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(50),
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
        address: 0x40015000,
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
                field: Some("SPI6SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "SPI6EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "SPI6RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB2LPENR",
                field: "SPI6LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "NSS",
                af: Some(7),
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
                pin: "PA7",
                signal: "MOSI",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "SCK",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "MISO",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "MOSI",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "RDY",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PH4",
                signal: "RDY",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PH5",
                signal: "RDY",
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
                request: Some(51),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(51),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(52),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(52),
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
        address: 0x44000400,
        registers: Some(PeripheralRegisters {
            kind: "syscfg",
            version: "h5_ef",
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
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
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
        address: 0x44007c00,
        registers: Some(PeripheralRegisters {
            kind: "tamp",
            version: "h5",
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
                pin: "PA0",
                signal: "OUT1",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "IN5",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "OUT4",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "IN4",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "OUT3",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "IN3",
                af: None,
            },
            PeripheralPin {
                pin: "PC1",
                signal: "OUT5",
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
                pin: "PC13",
                signal: "OUT3",
                af: None,
            },
            PeripheralPin {
                pin: "PE3",
                signal: "IN6",
                af: None,
            },
            PeripheralPin {
                pin: "PE3",
                signal: "OUT3",
                af: None,
            },
            PeripheralPin {
                pin: "PE4",
                signal: "IN7",
                af: None,
            },
            PeripheralPin {
                pin: "PE4",
                signal: "OUT8",
                af: None,
            },
            PeripheralPin {
                pin: "PE5",
                signal: "IN8",
                af: None,
            },
            PeripheralPin {
                pin: "PE5",
                signal: "OUT7",
                af: None,
            },
            PeripheralPin {
                pin: "PE6",
                signal: "IN3",
                af: None,
            },
            PeripheralPin {
                pin: "PE6",
                signal: "OUT6",
                af: None,
            },
            PeripheralPin {
                pin: "PI11",
                signal: "IN4",
                af: None,
            },
            PeripheralPin {
                pin: "PI11",
                signal: "OUT5",
                af: None,
            },
            PeripheralPin {
                pin: "PI8",
                signal: "IN2",
                af: None,
            },
            PeripheralPin {
                pin: "PI8",
                signal: "OUT3",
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
            PeripheralPin {
                pin: "PH10",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH11",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH12",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH6",
                signal: "CH3N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH7",
                signal: "CH3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH8",
                signal: "CH2N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PI1",
                signal: "BKIN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PI10",
                signal: "CH4N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PI11",
                signal: "CH4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PI12",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PI3",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PI4",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PI5",
                signal: "CH2N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PI6",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PI7",
                signal: "CH3N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PI9",
                signal: "CH3",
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
                request: Some(58),
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(58),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(59),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(59),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(60),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(60),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(61),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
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
                dma: Some("GPDMA2"),
                request: Some(62),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(63),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(63),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(64),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(64),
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
                pin: "PD7",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PH6",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PK10",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PK9",
                signal: "CH1",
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
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "CH1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PI14",
                signal: "CH1",
                af: Some(9),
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
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF9",
                signal: "CH1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PI15",
                signal: "CH1",
                af: Some(9),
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
                pin: "PA3",
                signal: "CH2",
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
            PeripheralPin {
                pin: "PI12",
                signal: "BKIN",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PI13",
                signal: "CH1N",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PI14",
                signal: "CH1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PI15",
                signal: "CH2",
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
                request: Some(94),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(94),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(95),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(95),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(96),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(96),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(97),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(97),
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
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB4",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF10",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF6",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF8",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG8",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PJ14",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PJ15",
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
                request: Some(98),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(98),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(99),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(99),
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
            idle_deepest_mode: PowerMode::Stop,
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
                pin: "PB9",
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
                pin: "PJ0",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PJ1",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PJ13",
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
                request: Some(100),
            },
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(100),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(101),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(101),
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
            idle_deepest_mode: PowerMode::Stop,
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
                pin: "PB3",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "CH4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF11",
                signal: "CH3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF12",
                signal: "CH4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "CH3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PF4",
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
                request: Some(72),
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(72),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(73),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(73),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(74),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(74),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(75),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(75),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(76),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(76),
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
            PeripheralPin {
                pin: "PK11",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PK12",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PK13",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PK14",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PK15",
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
                request: Some(77),
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(77),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(78),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(78),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(79),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(79),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(80),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(80),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(81),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(81),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(82),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(82),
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
            PeripheralPin {
                pin: "PJ0",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PJ3",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PJ4",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PJ5",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PJ6",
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
                request: Some(83),
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(83),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(84),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(84),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(85),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(85),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(86),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(86),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(87),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(87),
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
                pin: "PA3",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PH10",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PH11",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PH12",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PH8",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PI0",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PJ10",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PJ11",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PJ7",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PJ8",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PJ9",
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
                request: Some(88),
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(88),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(89),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(89),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(90),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(90),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(91),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(91),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(92),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(92),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(93),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(93),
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
                request: Some(4),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(4),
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
                request: Some(5),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(5),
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
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "ETR",
                af: Some(3),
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
                pin: "PC0",
                signal: "CH1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "CH3",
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
                pin: "PD3",
                signal: "CH4",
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
            PeripheralPin {
                pin: "PH10",
                signal: "CH3",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PH11",
                signal: "CH3N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PH12",
                signal: "BKIN",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PH12",
                signal: "CH4N",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PH13",
                signal: "CH1N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PH14",
                signal: "CH2N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PH15",
                signal: "CH3N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PH6",
                signal: "CH1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PH7",
                signal: "CH1N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PH8",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PH9",
                signal: "CH2N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PI1",
                signal: "BKIN2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PI2",
                signal: "CH4",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PI3",
                signal: "ETR",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PI4",
                signal: "BKIN",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PI5",
                signal: "CH1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PI6",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PI7",
                signal: "CH3",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PK0",
                signal: "CH1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PK1",
                signal: "CH1N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PK2",
                signal: "CH2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PK3",
                signal: "CH2N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PK4",
                signal: "CH3",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PK5",
                signal: "CH3N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PK6",
                signal: "CH4",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PK7",
                signal: "CH4N",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PK8",
                signal: "ETR",
                af: Some(3),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(65),
            },
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(65),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(66),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(66),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(67),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(67),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(68),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(68),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(69),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(69),
            },
            PeripheralDmaChannel {
                signal: "TIG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(70),
            },
            PeripheralDmaChannel {
                signal: "TIG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(70),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(71),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(71),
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
        name: "UART12",
        address: 0x40008400,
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
                register: Some("CCIPR2"),
                field: Some("UART12SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1HENR",
                field: "UART12EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1HRSTR",
                field: "UART12RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1HLPENR",
                field: "UART12LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB3",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE10",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "DE",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE7",
                signal: "RTS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "CTS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PE9",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PF5",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG3",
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
                request: Some(43),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(43),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(44),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(44),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "UART12",
        }],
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
            active_deepest_mode: PowerMode::Stop,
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
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "TX",
                af: Some(6),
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
                pin: "PB0",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "DE",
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
            PeripheralPin {
                pin: "PH13",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PH14",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PI9",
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
                request: Some(27),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(27),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(28),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(28),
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
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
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
                signal: "DE",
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
            PeripheralPin {
                pin: "PE13",
                signal: "DE",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PE13",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PJ10",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PJ11",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PJ8",
                signal: "DE",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PJ8",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PJ9",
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
                request: Some(29),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(29),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(30),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(30),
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
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA15",
                signal: "TX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "RX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "RX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "TX",
                af: Some(11),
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
                signal: "DE",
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
                signal: "DE",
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
                request: Some(33),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(33),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(34),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(34),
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
                register: Some("CCIPR1"),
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
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PD14",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "DE",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "RX",
                af: Some(8),
            },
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
                pin: "PE2",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PH13",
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
                request: Some(35),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(35),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(36),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(36),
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
        address: 0x40008000,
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
                field: Some("UART9SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1HENR",
                field: "UART9EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1HRSTR",
                field: "UART9RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1HLPENR",
                field: "UART9LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PD0",
                signal: "CTS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "DE",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "RTS",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "RX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "TX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF0",
                signal: "RX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PF1",
                signal: "TX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG0",
                signal: "RX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG1",
                signal: "TX",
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
                request: Some(37),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(37),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(38),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(38),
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
        address: 0x4000dc00,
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
                pin: "PA10",
                signal: "FRSTX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "DB1",
                af: None,
            },
            PeripheralPin {
                pin: "PB12",
                signal: "FRSTX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "CC1",
                af: None,
            },
            PeripheralPin {
                pin: "PB14",
                signal: "CC2",
                af: None,
            },
            PeripheralPin {
                pin: "PC9",
                signal: "DB2",
                af: None,
            },
            PeripheralPin {
                pin: "PG6",
                signal: "FRSTX",
                af: Some(11),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "FRSTX",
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
                request: Some(112),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(112),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(113),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(113),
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
            active_deepest_mode: PowerMode::Stop,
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
                pin: "PK0",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PK1",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PK2",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PK3",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PK3",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PK4",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PK4",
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
                dma: Some("GPDMA1"),
                request: Some(21),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(21),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(22),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(22),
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
        address: 0x40006800,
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
                field: Some("USART10SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "USART10EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "USART10RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "USART10LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
            PeripheralPin {
                pin: "PE15",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "CK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "CTS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "DE",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "RTS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "CK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PJ14",
                signal: "CTS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PJ14",
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PJ15",
                signal: "DE",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PJ15",
                signal: "RTS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PJ5",
                signal: "RX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PJ6",
                signal: "TX",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PJ7",
                signal: "CK",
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
                request: Some(39),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(39),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(40),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(40),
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
        name: "USART11",
        address: 0x40006c00,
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
                register: Some("CCIPR2"),
                field: Some("USART11SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1LENR",
                field: "USART11EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1LRSTR",
                field: "USART11RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1LLPENR",
                field: "USART11LPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[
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
                pin: "PB0",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF2",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF3",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PF4",
                signal: "RX",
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
                pin: "PG11",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PI0",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PI10",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PI11",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PJ12",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PJ12",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PJ13",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PJ13",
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
                dma: Some("GPDMA1"),
                request: Some(41),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(41),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(42),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(42),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "USART11",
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
            active_deepest_mode: PowerMode::Stop,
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
                signal: "DE",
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
                pin: "PE7",
                signal: "RX",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PE8",
                signal: "TX",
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
                request: Some(23),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(23),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(24),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(24),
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
            active_deepest_mode: PowerMode::Stop,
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
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "RTS",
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
                signal: "DE",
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
                pin: "PJ0",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PJ1",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PJ2",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PJ3",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PJ3",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PJ4",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PJ4",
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
                request: Some(25),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(25),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(26),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(26),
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
            active_deepest_mode: PowerMode::Stop,
            idle_deepest_mode: PowerMode::Stop,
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
                pin: "PE11",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE12",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PE13",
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
                signal: "DE",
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
                signal: "DE",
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
            PeripheralPin {
                pin: "PK11",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PK11",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PK12",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PK12",
                signal: "NSS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PK13",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PK14",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PK15",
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
                request: Some(31),
            },
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(31),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(32),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA2"),
                request: Some(32),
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
        name: "USB_OTG_FS",
        address: 0x42080000,
        registers: Some(PeripheralRegisters {
            kind: "otg",
            version: "v1",
            block: "OTG",
            ir: &otg::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("OTGFSSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "USB_OTG_FSEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "USB_OTG_FSRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "USB_OTG_FSLPEN",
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
                af: None,
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "EP1_IN",
                interrupt: "OTG_FS",
            },
            PeripheralInterrupt {
                signal: "EP1_OUT",
                interrupt: "OTG_FS",
            },
            PeripheralInterrupt {
                signal: "GLOBAL",
                interrupt: "OTG_FS",
            },
            PeripheralInterrupt {
                signal: "WKUP",
                interrupt: "OTG_FS",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "USB_OTG_HS",
        address: 0x42040000,
        registers: Some(PeripheralRegisters {
            kind: "otg",
            version: "v1",
            block: "OTG",
            ir: &otg::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR4"),
                field: Some("OTGHSSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "USB_OTG_HSEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "USB_OTG_HSRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB2LPENR",
                field: "USB_OTG_HSLPEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop,
        }),
        pins: &[PeripheralPin {
            pin: "PA4",
            signal: "SOF",
            af: None,
        }],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "EP1_IN",
                interrupt: "OTG_HS",
            },
            PeripheralInterrupt {
                signal: "EP1_OUT",
                interrupt: "OTG_HS",
            },
            PeripheralInterrupt {
                signal: "GLOBAL",
                interrupt: "OTG_HS",
            },
            PeripheralInterrupt {
                signal: "OTG",
                interrupt: "OTG_HS",
            },
            PeripheralInterrupt {
                signal: "WKUP",
                interrupt: "OTG_HS",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "VREFBUF",
        address: 0x44007400,
        registers: Some(PeripheralRegisters {
            kind: "vrefbuf",
            version: "v2a2",
            block: "VREFBUF",
            ir: &vrefbuf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK3",
            kernel_clock: Clock("PCLK3"),
            enable: Some(PeripheralRccRegister {
                register: "APB3ENR",
                field: "VREFEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB3RSTR",
                field: "VREFRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB3LPENR",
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
];
pub(crate) static INTERRUPTS: &[Interrupt] = &[
    Interrupt {
        name: "WWDG",
        number: 0,
    },
    Interrupt {
        name: "PVD_AVD",
        number: 1,
    },
    Interrupt { name: "RTC", number: 2 },
    Interrupt {
        name: "RTC_S",
        number: 3,
    },
    Interrupt {
        name: "TAMP",
        number: 4,
    },
    Interrupt {
        name: "RAMCFG",
        number: 5,
    },
    Interrupt {
        name: "FLASH",
        number: 6,
    },
    Interrupt {
        name: "FLASH_S",
        number: 7,
    },
    Interrupt {
        name: "GTZC",
        number: 8,
    },
    Interrupt { name: "RCC", number: 9 },
    Interrupt {
        name: "RCC_S",
        number: 10,
    },
    Interrupt {
        name: "EXTI0",
        number: 11,
    },
    Interrupt {
        name: "EXTI1",
        number: 12,
    },
    Interrupt {
        name: "EXTI2",
        number: 13,
    },
    Interrupt {
        name: "EXTI3",
        number: 14,
    },
    Interrupt {
        name: "EXTI4",
        number: 15,
    },
    Interrupt {
        name: "EXTI5",
        number: 16,
    },
    Interrupt {
        name: "EXTI6",
        number: 17,
    },
    Interrupt {
        name: "EXTI7",
        number: 18,
    },
    Interrupt {
        name: "EXTI8",
        number: 19,
    },
    Interrupt {
        name: "EXTI9",
        number: 20,
    },
    Interrupt {
        name: "EXTI10",
        number: 21,
    },
    Interrupt {
        name: "EXTI11",
        number: 22,
    },
    Interrupt {
        name: "EXTI12",
        number: 23,
    },
    Interrupt {
        name: "EXTI13",
        number: 24,
    },
    Interrupt {
        name: "EXTI14",
        number: 25,
    },
    Interrupt {
        name: "EXTI15",
        number: 26,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL0",
        number: 27,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL1",
        number: 28,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL2",
        number: 29,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL3",
        number: 30,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL4",
        number: 31,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL5",
        number: 32,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL6",
        number: 33,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL7",
        number: 34,
    },
    Interrupt {
        name: "IWDG",
        number: 35,
    },
    Interrupt {
        name: "SAES",
        number: 36,
    },
    Interrupt {
        name: "ADC1",
        number: 37,
    },
    Interrupt {
        name: "DAC1",
        number: 38,
    },
    Interrupt {
        name: "FDCAN1_IT0",
        number: 39,
    },
    Interrupt {
        name: "FDCAN1_IT1",
        number: 40,
    },
    Interrupt {
        name: "TIM1_BRK",
        number: 41,
    },
    Interrupt {
        name: "TIM1_UP",
        number: 42,
    },
    Interrupt {
        name: "TIM1_TRG_COM",
        number: 43,
    },
    Interrupt {
        name: "TIM1_CC",
        number: 44,
    },
    Interrupt {
        name: "TIM2",
        number: 45,
    },
    Interrupt {
        name: "TIM3",
        number: 46,
    },
    Interrupt {
        name: "TIM4",
        number: 47,
    },
    Interrupt {
        name: "TIM5",
        number: 48,
    },
    Interrupt {
        name: "TIM6",
        number: 49,
    },
    Interrupt {
        name: "TIM7",
        number: 50,
    },
    Interrupt {
        name: "I2C1_EV",
        number: 51,
    },
    Interrupt {
        name: "I2C1_ER",
        number: 52,
    },
    Interrupt {
        name: "I2C2_EV",
        number: 53,
    },
    Interrupt {
        name: "I2C2_ER",
        number: 54,
    },
    Interrupt {
        name: "SPI1",
        number: 55,
    },
    Interrupt {
        name: "SPI2",
        number: 56,
    },
    Interrupt {
        name: "SPI3",
        number: 57,
    },
    Interrupt {
        name: "USART1",
        number: 58,
    },
    Interrupt {
        name: "USART2",
        number: 59,
    },
    Interrupt {
        name: "USART3",
        number: 60,
    },
    Interrupt {
        name: "UART4",
        number: 61,
    },
    Interrupt {
        name: "UART5",
        number: 62,
    },
    Interrupt {
        name: "LPUART1",
        number: 63,
    },
    Interrupt {
        name: "LPTIM1",
        number: 64,
    },
    Interrupt {
        name: "TIM8_BRK",
        number: 65,
    },
    Interrupt {
        name: "TIM8_UP",
        number: 66,
    },
    Interrupt {
        name: "TIM8_TRG_COM",
        number: 67,
    },
    Interrupt {
        name: "TIM8_CC",
        number: 68,
    },
    Interrupt {
        name: "ADC2",
        number: 69,
    },
    Interrupt {
        name: "LPTIM2",
        number: 70,
    },
    Interrupt {
        name: "TIM15",
        number: 71,
    },
    Interrupt {
        name: "TIM16",
        number: 72,
    },
    Interrupt {
        name: "TIM17",
        number: 73,
    },
    Interrupt {
        name: "OTG_FS",
        number: 74,
    },
    Interrupt {
        name: "CRS",
        number: 75,
    },
    Interrupt {
        name: "UCPD1",
        number: 76,
    },
    Interrupt {
        name: "FMC",
        number: 77,
    },
    Interrupt {
        name: "OCTOSPI1",
        number: 78,
    },
    Interrupt {
        name: "SDMMC1",
        number: 79,
    },
    Interrupt {
        name: "I2C3_EV",
        number: 80,
    },
    Interrupt {
        name: "I2C3_ER",
        number: 81,
    },
    Interrupt {
        name: "SPI4",
        number: 82,
    },
    Interrupt {
        name: "SPI5",
        number: 83,
    },
    Interrupt {
        name: "SPI6",
        number: 84,
    },
    Interrupt {
        name: "USART6",
        number: 85,
    },
    Interrupt {
        name: "USART10",
        number: 86,
    },
    Interrupt {
        name: "USART11",
        number: 87,
    },
    Interrupt {
        name: "SAI1",
        number: 88,
    },
    Interrupt {
        name: "SAI2",
        number: 89,
    },
    Interrupt {
        name: "GPDMA2_CHANNEL0",
        number: 90,
    },
    Interrupt {
        name: "GPDMA2_CHANNEL1",
        number: 91,
    },
    Interrupt {
        name: "GPDMA2_CHANNEL2",
        number: 92,
    },
    Interrupt {
        name: "GPDMA2_CHANNEL3",
        number: 93,
    },
    Interrupt {
        name: "GPDMA2_CHANNEL4",
        number: 94,
    },
    Interrupt {
        name: "GPDMA2_CHANNEL5",
        number: 95,
    },
    Interrupt {
        name: "GPDMA2_CHANNEL6",
        number: 96,
    },
    Interrupt {
        name: "GPDMA2_CHANNEL7",
        number: 97,
    },
    Interrupt {
        name: "UART7",
        number: 98,
    },
    Interrupt {
        name: "UART8",
        number: 99,
    },
    Interrupt {
        name: "UART9",
        number: 100,
    },
    Interrupt {
        name: "UART12",
        number: 101,
    },
    Interrupt {
        name: "SDMMC2",
        number: 102,
    },
    Interrupt {
        name: "FPU",
        number: 103,
    },
    Interrupt {
        name: "ICACHE",
        number: 104,
    },
    Interrupt {
        name: "DCACHE1",
        number: 105,
    },
    Interrupt {
        name: "ETH",
        number: 106,
    },
    Interrupt {
        name: "ETH_WKUP",
        number: 107,
    },
    Interrupt {
        name: "DCMI_PSSI",
        number: 108,
    },
    Interrupt {
        name: "FDCAN2_IT0",
        number: 109,
    },
    Interrupt {
        name: "FDCAN2_IT1",
        number: 110,
    },
    Interrupt {
        name: "CORDIC",
        number: 111,
    },
    Interrupt {
        name: "FMAC",
        number: 112,
    },
    Interrupt {
        name: "DTS",
        number: 113,
    },
    Interrupt {
        name: "RNG",
        number: 114,
    },
    Interrupt {
        name: "OTFDEC1",
        number: 115,
    },
    Interrupt {
        name: "AES",
        number: 116,
    },
    Interrupt {
        name: "HASH",
        number: 117,
    },
    Interrupt {
        name: "PKA",
        number: 118,
    },
    Interrupt {
        name: "CEC",
        number: 119,
    },
    Interrupt {
        name: "TIM12",
        number: 120,
    },
    Interrupt {
        name: "TIM13",
        number: 121,
    },
    Interrupt {
        name: "TIM14",
        number: 122,
    },
    Interrupt {
        name: "I3C1_EV",
        number: 123,
    },
    Interrupt {
        name: "I3C1_ER",
        number: 124,
    },
    Interrupt {
        name: "I2C4_EV",
        number: 125,
    },
    Interrupt {
        name: "I2C4_ER",
        number: 126,
    },
    Interrupt {
        name: "LPTIM3",
        number: 127,
    },
    Interrupt {
        name: "LPTIM4",
        number: 128,
    },
    Interrupt {
        name: "LPTIM5",
        number: 129,
    },
    Interrupt {
        name: "LPTIM6",
        number: 130,
    },
    Interrupt {
        name: "I3C2_EV",
        number: 131,
    },
    Interrupt {
        name: "I3C2_ER",
        number: 132,
    },
    Interrupt {
        name: "COMP",
        number: 133,
    },
    Interrupt {
        name: "DMA2D",
        number: 134,
    },
    Interrupt {
        name: "JPEG",
        number: 135,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL8",
        number: 136,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL9",
        number: 137,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL10",
        number: 138,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL11",
        number: 139,
    },
    Interrupt {
        name: "GPDMA2_CHANNEL8",
        number: 140,
    },
    Interrupt {
        name: "GPDMA2_CHANNEL9",
        number: 141,
    },
    Interrupt {
        name: "GPDMA2_CHANNEL10",
        number: 142,
    },
    Interrupt {
        name: "GPDMA2_CHANNEL11",
        number: 143,
    },
    Interrupt {
        name: "GFXTIM",
        number: 144,
    },
    Interrupt {
        name: "LCD",
        number: 145,
    },
    Interrupt {
        name: "LCD_GBL_ERROR",
        number: 146,
    },
    Interrupt {
        name: "PLAY1",
        number: 147,
    },
    Interrupt {
        name: "PLAY1_S",
        number: 148,
    },
    Interrupt {
        name: "ADC3",
        number: 149,
    },
    Interrupt {
        name: "OCTOSPI2",
        number: 150,
    },
    Interrupt {
        name: "OTFDEC2",
        number: 151,
    },
    Interrupt {
        name: "FDCAN3_IT0",
        number: 152,
    },
    Interrupt {
        name: "FDCAN3_IT1",
        number: 153,
    },
    Interrupt {
        name: "MDF1_FLT0",
        number: 154,
    },
    Interrupt {
        name: "MDF1_FLT1",
        number: 155,
    },
    Interrupt {
        name: "MDF1_FLT2",
        number: 156,
    },
    Interrupt {
        name: "MDF1_FLT3",
        number: 157,
    },
    Interrupt {
        name: "MDF1_FLT4",
        number: 158,
    },
    Interrupt {
        name: "MDF1_FLT5",
        number: 159,
    },
    Interrupt {
        name: "ADF1_FLT0",
        number: 160,
    },
    Interrupt {
        name: "OTG_HS",
        number: 161,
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
        supports_2d: Some(true),
    },
    DmaChannel {
        name: "GPDMA1_CH11",
        dma: "GPDMA1",
        channel: 11,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(true),
    },
    DmaChannel {
        name: "GPDMA2_CH0",
        dma: "GPDMA2",
        channel: 0,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA2_CH1",
        dma: "GPDMA2",
        channel: 1,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA2_CH2",
        dma: "GPDMA2",
        channel: 2,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA2_CH3",
        dma: "GPDMA2",
        channel: 3,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA2_CH4",
        dma: "GPDMA2",
        channel: 4,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA2_CH5",
        dma: "GPDMA2",
        channel: 5,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA2_CH6",
        dma: "GPDMA2",
        channel: 6,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA2_CH7",
        dma: "GPDMA2",
        channel: 7,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA2_CH8",
        dma: "GPDMA2",
        channel: 8,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA2_CH9",
        dma: "GPDMA2",
        channel: 9,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(false),
    },
    DmaChannel {
        name: "GPDMA2_CH10",
        dma: "GPDMA2",
        channel: 10,
        dmamux: None,
        dmamux_channel: None,
        supports_2d: Some(true),
    },
    DmaChannel {
        name: "GPDMA2_CH11",
        dma: "GPDMA2",
        channel: 11,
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
    Pin { name: "PH10" },
    Pin { name: "PH11" },
    Pin { name: "PH12" },
    Pin { name: "PH13" },
    Pin { name: "PH14" },
    Pin { name: "PH15" },
    Pin { name: "PI0" },
    Pin { name: "PI1" },
    Pin { name: "PI2" },
    Pin { name: "PI3" },
    Pin { name: "PI4" },
    Pin { name: "PI5" },
    Pin { name: "PI6" },
    Pin { name: "PI7" },
    Pin { name: "PI8" },
    Pin { name: "PI9" },
    Pin { name: "PI10" },
    Pin { name: "PI11" },
    Pin { name: "PI12" },
    Pin { name: "PI13" },
    Pin { name: "PI14" },
    Pin { name: "PI15" },
    Pin { name: "PJ0" },
    Pin { name: "PJ1" },
    Pin { name: "PJ2" },
    Pin { name: "PJ3" },
    Pin { name: "PJ4" },
    Pin { name: "PJ5" },
    Pin { name: "PJ6" },
    Pin { name: "PJ7" },
    Pin { name: "PJ8" },
    Pin { name: "PJ9" },
    Pin { name: "PJ10" },
    Pin { name: "PJ11" },
    Pin { name: "PJ12" },
    Pin { name: "PJ13" },
    Pin { name: "PJ14" },
    Pin { name: "PJ15" },
    Pin { name: "PK0" },
    Pin { name: "PK1" },
    Pin { name: "PK2" },
    Pin { name: "PK3" },
    Pin { name: "PK4" },
    Pin { name: "PK5" },
    Pin { name: "PK6" },
    Pin { name: "PK7" },
    Pin { name: "PK8" },
    Pin { name: "PK9" },
    Pin { name: "PK10" },
    Pin { name: "PK11" },
    Pin { name: "PK12" },
    Pin { name: "PK13" },
    Pin { name: "PK14" },
    Pin { name: "PK15" },
];
#[path = "../registers/adc_v3_g4.rs"]
pub mod adc;
#[path = "../registers/adccommon_v3.rs"]
pub mod adccommon;
#[path = "../registers/adf_v1.rs"]
pub mod adf;
#[path = "../registers/aes_v3b.rs"]
pub mod aes;
#[path = "../registers/can_fdcan_v1.rs"]
pub mod can;
#[path = "../registers/ccb_v1.rs"]
pub mod ccb;
#[path = "../registers/cec_v2.rs"]
pub mod cec;
#[path = "../registers/comp_c5.rs"]
pub mod comp;
#[path = "../registers/cordic_v1.rs"]
pub mod cordic;
#[path = "../registers/crc_v3_h5_ef.rs"]
pub mod crc;
#[path = "../registers/crs_v1.rs"]
pub mod crs;
#[path = "../registers/dac_v6.rs"]
pub mod dac;
#[path = "../registers/dbgmcu_h5.rs"]
pub mod dbgmcu;
#[path = "../registers/dcache_v1.rs"]
pub mod dcache;
#[path = "../registers/dcmi_v2.rs"]
pub mod dcmi;
#[path = "../registers/dlyb_v1.rs"]
pub mod dlyb;
#[path = "../registers/dma2d_v3.rs"]
pub mod dma2d;
#[path = "../registers/dts_v1.rs"]
pub mod dts;
#[path = "../registers/eth_v2b.rs"]
pub mod eth;
#[path = "../registers/exti_h5.rs"]
pub mod exti;
#[path = "../registers/fdcanram_v1.rs"]
pub mod fdcanram;
#[path = "../registers/flash_v5_h5_ef.rs"]
pub mod flash;
#[path = "../registers/fmac_v1.rs"]
pub mod fmac;
#[path = "../registers/fmc_v4.rs"]
pub mod fmc;
#[path = "../registers/gfxtim_v1.rs"]
pub mod gfxtim;
#[path = "../registers/gpdma_v1.rs"]
pub mod gpdma;
#[path = "../registers/gpio_v2.rs"]
pub mod gpio;
#[path = "../registers/gtzc_v1.rs"]
pub mod gtzc;
#[path = "../registers/hash_v3.rs"]
pub mod hash;
#[path = "../registers/i2c_v3.rs"]
pub mod i2c;
#[path = "../registers/i3c_v1.rs"]
pub mod i3c;
#[path = "../registers/icache_v1_4crr.rs"]
pub mod icache;
#[path = "../registers/iwdg_v3.rs"]
pub mod iwdg;
#[path = "../registers/jpeg_v1.rs"]
pub mod jpeg;
#[path = "../registers/lptim_v2a.rs"]
pub mod lptim;
#[path = "../registers/ltdc_v1.rs"]
pub mod ltdc;
#[path = "../registers/mdf_u5.rs"]
pub mod mdf;
#[path = "../registers/octospi_v2.rs"]
pub mod octospi;
#[path = "../registers/octospim_v2.rs"]
pub mod octospim;
#[path = "../registers/opamp_v4.rs"]
pub mod opamp;
#[path = "../registers/otfdec_v1.rs"]
pub mod otfdec;
#[path = "../registers/otg_v1.rs"]
pub mod otg;
#[path = "../registers/pka_c5.rs"]
pub mod pka;
#[path = "../registers/play_v1.rs"]
pub mod play;
#[path = "../registers/pssi_v1.rs"]
pub mod pssi;
#[path = "../registers/pwr_h5_ef.rs"]
pub mod pwr;
#[path = "../registers/ramcfg_h5_ef.rs"]
pub mod ramcfg;
#[path = "../registers/rcc_h5_ef.rs"]
pub mod rcc;
#[path = "../registers/rng_v4.rs"]
pub mod rng;
#[path = "../registers/rtc_v3_h5.rs"]
pub mod rtc;
#[path = "../registers/saes_v1a.rs"]
pub mod saes;
#[path = "../registers/sai_v4_2pdm.rs"]
pub mod sai;
#[path = "../registers/sdmmc_v3_u5.rs"]
pub mod sdmmc;
#[path = "../registers/spi_v5_i2s.rs"]
pub mod spi;
#[path = "../registers/syscfg_h5_ef.rs"]
pub mod syscfg;
#[path = "../registers/tamp_h5.rs"]
pub mod tamp;
#[path = "../registers/timer_v2.rs"]
pub mod timer;
#[path = "../registers/tscal_v1.rs"]
pub mod tscal;
#[path = "../registers/ucpd_h5.rs"]
pub mod ucpd;
#[path = "../registers/uid_v1.rs"]
pub mod uid;
#[path = "../registers/usart_v4.rs"]
pub mod usart;
#[path = "../registers/vrefbuf_v2a2.rs"]
pub mod vrefbuf;
#[path = "../registers/vrefintcal_v1.rs"]
pub mod vrefintcal;
#[path = "../registers/wwdg_v2.rs"]
pub mod wwdg;
