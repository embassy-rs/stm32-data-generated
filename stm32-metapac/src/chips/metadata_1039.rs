
pub(crate) static PERIPHERALS: &[Peripheral] = &[
    Peripheral {
        name: "ADC4",
        address: 0x46021000,
        registers: Some(PeripheralRegisters {
            kind: "adc",
            version: "v2_wba",
            block: "ADC",
            ir: &adc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK4",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("ADCSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "AHB4ENR",
                field: "ADC4EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB4RSTR",
                field: "ADC4RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4SMENR",
                field: "ADC4SMEN",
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
                signal: "IN9",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "IN8",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "IN7",
                af: None,
            },
            PeripheralPin {
                pin: "PA3",
                signal: "IN6",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "IN5",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "IN4",
                af: None,
            },
            PeripheralPin {
                pin: "PA6",
                signal: "IN3",
                af: None,
            },
            PeripheralPin {
                pin: "PA7",
                signal: "IN2",
                af: None,
            },
            PeripheralPin {
                pin: "PA8",
                signal: "IN1",
                af: None,
            },
            PeripheralPin {
                pin: "PB9",
                signal: "IN10",
                af: None,
            },
        ],
        dma_channels: &[PeripheralDmaChannel {
            signal: "ADC4",
            channel: None,
            dmamux: None,
            remap: &[],
            dma: Some("GPDMA1"),
            request: Some(0),
        }],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "EXT_TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "TIM1_TRGO2",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "TIM1_OC4",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "TIM2_TRGO",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 7,
                    source: "EXTI15_TRG",
                },
            ],
        }],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "ADC4",
        }],
        afio: None,
    },
    Peripheral {
        name: "ADC4_COMMON",
        address: 0x46021308,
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
                register: "AHB2SMENR",
                field: "AESSMEN",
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
                dma: Some("GPDMA1"),
                request: Some(41),
            },
            PeripheralDmaChannel {
                signal: "OUT",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(42),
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
        name: "COMP1",
        address: 0x46005400,
        registers: Some(PeripheralRegisters {
            kind: "comp",
            version: "u5",
            block: "COMP",
            ir: &comp::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK7",
            kernel_clock: Clock("PCLK7"),
            enable: Some(PeripheralRccRegister {
                register: "APB7ENR",
                field: "COMPEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB7RSTR",
                field: "COMPRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB7SMENR",
                field: "COMPSMEN",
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
                signal: "INM",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "INP",
                af: None,
            },
            PeripheralPin {
                pin: "PA7",
                signal: "OUT",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "OUT",
                af: Some(12),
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
        name: "COMP2",
        address: 0x46005404,
        registers: Some(PeripheralRegisters {
            kind: "comp",
            version: "u5",
            block: "COMP",
            ir: &comp::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK7",
            kernel_clock: Clock("PCLK7"),
            enable: Some(PeripheralRccRegister {
                register: "APB7ENR",
                field: "COMPEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB7RSTR",
                field: "COMPRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB7SMENR",
                field: "COMPSMEN",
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
                signal: "INP",
                af: None,
            },
            PeripheralPin {
                pin: "PA12",
                signal: "OUT",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PA14",
                signal: "OUT",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "INM",
                af: None,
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
                register: "AHB1SMENR",
                field: "CRCSMEN",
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
        name: "DBGMCU",
        address: 0xe0044000,
        registers: Some(PeripheralRegisters {
            kind: "dbgmcu",
            version: "wba",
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
        name: "DESIG",
        address: 0xbfa0500,
        registers: Some(PeripheralRegisters {
            kind: "desig",
            version: "wba",
            block: "DESIG",
            ir: &desig::REGISTERS,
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
        name: "EXTI",
        address: 0x46022000,
        registers: Some(PeripheralRegisters {
            kind: "exti",
            version: "u3",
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
        name: "FLASH",
        address: 0x40022000,
        registers: Some(PeripheralRegisters {
            kind: "flash",
            version: "v4_wba",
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
                register: "AHB1SMENR",
                field: "FLASHSMEN",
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
                register: "AHB1SMENR",
                field: "GPDMA1SMEN",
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
                    source: "LPTIM2_CH1",
                },
                PeripheralTriggerSource {
                    value: 14,
                    source: "LPTIM2_CH2",
                },
                PeripheralTriggerSource {
                    value: 15,
                    source: "COMP1_OUT",
                },
                PeripheralTriggerSource {
                    value: 16,
                    source: "COMP2_OUT",
                },
                PeripheralTriggerSource {
                    value: 17,
                    source: "RTC_ALRA_TRG",
                },
                PeripheralTriggerSource {
                    value: 18,
                    source: "RTC_ALRB_TRG",
                },
                PeripheralTriggerSource {
                    value: 19,
                    source: "RTC_WUT_TRG",
                },
                PeripheralTriggerSource {
                    value: 20,
                    source: "GPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 21,
                    source: "GPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 22,
                    source: "GPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 23,
                    source: "GPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 24,
                    source: "GPDMA1_CH4_TC",
                },
                PeripheralTriggerSource {
                    value: 25,
                    source: "GPDMA1_CH5_TC",
                },
                PeripheralTriggerSource {
                    value: 26,
                    source: "GPDMA1_CH6_TC",
                },
                PeripheralTriggerSource {
                    value: 27,
                    source: "GPDMA1_CH7_TC",
                },
                PeripheralTriggerSource {
                    value: 28,
                    source: "TIM2_TRGO",
                },
                PeripheralTriggerSource {
                    value: 29,
                    source: "ADC4_AWD1",
                },
                PeripheralTriggerSource {
                    value: 30,
                    source: "TIM3_TRGO",
                },
                PeripheralTriggerSource {
                    value: 31,
                    source: "TIM4_TRGO",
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
                register: "AHB2SMENR",
                field: "GPIOASMEN",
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
                register: "AHB2SMENR",
                field: "GPIOBSMEN",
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
                register: "AHB2SMENR",
                field: "GPIOCSMEN",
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
                register: "AHB2SMENR",
                field: "GPIODSMEN",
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
                register: "AHB2SMENR",
                field: "GPIOESMEN",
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
                register: "AHB2SMENR",
                field: "GPIOGSMEN",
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
                register: "AHB2SMENR",
                field: "GPIOHSMEN",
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
        name: "GTZC",
        address: 0x40032400,
        registers: Some(PeripheralRegisters {
            kind: "gtzc",
            version: "wba",
            block: "TZSC",
            ir: &gtzc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "GTZC1EN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1SMENR",
                field: "GTZC1SMEN",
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
        name: "GTZC_MPCBB1",
        address: 0x40032c00,
        registers: Some(PeripheralRegisters {
            kind: "gtzc",
            version: "wba",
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
            version: "wba",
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
        name: "GTZC_MPCBB6",
        address: 0x40034000,
        registers: Some(PeripheralRegisters {
            kind: "gtzc",
            version: "wba",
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
        address: 0x50032800,
        registers: Some(PeripheralRegisters {
            kind: "gtzc",
            version: "wba",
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
            version: "wba",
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
            version: "v4",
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
                register: "AHB2SMENR",
                field: "HASHSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Stop1,
        }),
        pins: &[],
        dma_channels: &[PeripheralDmaChannel {
            signal: "IN",
            channel: None,
            dmamux: None,
            remap: &[],
            dma: Some("GPDMA1"),
            request: Some(43),
        }],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "HASH",
        }],
        afio: None,
    },
    Peripheral {
        name: "HSEM",
        address: 0x420c1c00,
        registers: Some(PeripheralRegisters {
            kind: "hsem",
            version: "wba",
            block: "HSEM",
            ir: &hsem::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Clock("HCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "AHB2ENR",
                field: "HSEMEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB2RSTR",
                field: "HSEMRST",
            }),
            sleep_enable: None,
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
                interrupt: "HSEM",
            },
            PeripheralInterrupt {
                signal: "HSEM_S",
                interrupt: "HSEM_S",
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
                register: Some("CCIPR1"),
                field: Some("I2C1SEL"),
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
                register: "APB1SMENR1",
                field: "I2C1SMEN",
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
                pin: "PA15",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG15",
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
                request: Some(5),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(6),
            },
            PeripheralDmaChannel {
                signal: "EVC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(7),
            },
        ],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "GPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "GPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "GPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 3,
                    source: "GPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 4,
                    source: "EXTI5_TRG",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "EXTI9_TRG",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 7,
                    source: "LPTIM2_CH1",
                },
                PeripheralTriggerSource {
                    value: 8,
                    source: "COMP1_OUT",
                },
                PeripheralTriggerSource {
                    value: 9,
                    source: "COMP2_OUT",
                },
                PeripheralTriggerSource {
                    value: 10,
                    source: "RTC_ALRA_TRG",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "RTC_WUT_TRG",
                },
            ],
        }],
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
                register: Some("CCIPR1"),
                field: Some("I2C2SEL"),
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
                register: "APB1SMENR1",
                field: "I2C2SMEN",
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
                pin: "PB13",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB14",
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
                request: Some(54),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(55),
            },
            PeripheralDmaChannel {
                signal: "EVC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(56),
            },
        ],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "GPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "GPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "GPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 3,
                    source: "GPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 4,
                    source: "EXTI5_TRG",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "EXTI9_TRG",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 7,
                    source: "LPTIM2_CH1",
                },
                PeripheralTriggerSource {
                    value: 8,
                    source: "COMP1_OUT",
                },
                PeripheralTriggerSource {
                    value: 9,
                    source: "COMP2_OUT",
                },
                PeripheralTriggerSource {
                    value: 10,
                    source: "RTC_ALRA_TRG",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "RTC_WUT_TRG",
                },
            ],
        }],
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
        address: 0x46002800,
        registers: Some(PeripheralRegisters {
            kind: "i2c",
            version: "v3",
            block: "I2C",
            ir: &i2c::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK7",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("I2C3SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB7ENR",
                field: "I2C3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB7RSTR",
                field: "I2C3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB7SMENR",
                field: "I2C3SMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop2,
            idle_deepest_mode: PowerMode::Stop2,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA6",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "SDA",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "SMBA",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "SCL",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "SDA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "SMBA",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "SCL",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PG8",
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
                signal: "EVC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(10),
            },
        ],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "GPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "GPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "GPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 3,
                    source: "GPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 4,
                    source: "EXTI5_TRG",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "EXTI8_TRG",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 8,
                    source: "COMP1_OUT",
                },
                PeripheralTriggerSource {
                    value: 9,
                    source: "COMP2_OUT",
                },
                PeripheralTriggerSource {
                    value: 10,
                    source: "RTC_ALRA_TRG",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "RTC_WUT_TRG",
                },
            ],
        }],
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
        address: 0x40008400,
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
                register: Some("CCIPR1"),
                field: Some("I2C4SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR2",
                field: "I2C4EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR2",
                field: "I2C4RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1SMENR2",
                field: "I2C4SMEN",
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
                pin: "PA14",
                signal: "SMBA",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "SCL",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "SDA",
                af: Some(3),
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
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(57),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(58),
            },
            PeripheralDmaChannel {
                signal: "EVC",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(59),
            },
        ],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "GPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "GPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "GPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 3,
                    source: "GPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 4,
                    source: "EXTI5_TRG",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "EXTI9_TRG",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 7,
                    source: "LPTIM2_CH1",
                },
                PeripheralTriggerSource {
                    value: 8,
                    source: "COMP1_OUT",
                },
                PeripheralTriggerSource {
                    value: 9,
                    source: "COMP2_OUT",
                },
                PeripheralTriggerSource {
                    value: 10,
                    source: "RTC_ALRA_TRG",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "RTC_WUT_TRG",
                },
            ],
        }],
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
        name: "LPTIM1",
        address: 0x46004400,
        registers: Some(PeripheralRegisters {
            kind: "lptim",
            version: "v2a",
            block: "LPTIM",
            ir: &lptim::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK7",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("LPTIM1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB7ENR",
                field: "LPTIM1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB7RSTR",
                field: "LPTIM1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB7SMENR",
                field: "LPTIM1SMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop2,
            idle_deepest_mode: PowerMode::Stop2,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "IN1",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "CH1",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "IN2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "ETR",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "IN1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "IN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "IN1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "IN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG14",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PG15",
                signal: "CH1",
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
                request: Some(46),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(47),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(48),
            },
        ],
        dma_memory_regions: None,
        triggers: &[
            PeripheralTrigger {
                input: "EXT_TRG",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "LPTIM1_ETR",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "RTC_ALRA_TRG",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "RTC_ALRB_TRG",
                    },
                    PeripheralTriggerSource {
                        value: 3,
                        source: "TAMP_TRG1",
                    },
                    PeripheralTriggerSource {
                        value: 4,
                        source: "TAMP_TRG2",
                    },
                    PeripheralTriggerSource {
                        value: 6,
                        source: "COMP1_OUT",
                    },
                    PeripheralTriggerSource {
                        value: 7,
                        source: "COMP2_OUT",
                    },
                ],
            },
            PeripheralTrigger {
                input: "IC1",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "LPTIM1_CH1",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "COMP1_OUT",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "COMP2_OUT",
                    },
                ],
            },
            PeripheralTrigger {
                input: "IC2",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "LPTIM1_CH2",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "LSI",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "LSE",
                    },
                ],
            },
            PeripheralTrigger {
                input: "IN1",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "LPTIM1_IN1",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "COMP1_OUT",
                    },
                ],
            },
            PeripheralTrigger {
                input: "IN2",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "LPTIM1_IN2",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "COMP2_OUT",
                    },
                ],
            },
        ],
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
                register: Some("CCIPR1"),
                field: Some("LPTIM2SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR2",
                field: "LPTIM2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR2",
                field: "LPTIM2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1SMENR2",
                field: "LPTIM2SMEN",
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
                pin: "PA1",
                signal: "CH2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "ETR",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "IN2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "IN2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "IN1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC0",
                signal: "IN1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "ETR",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "CH2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "CH2",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD10",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PD11",
                signal: "ETR",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "IN1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "IN2",
                af: Some(2),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "IC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(49),
            },
            PeripheralDmaChannel {
                signal: "IC2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(50),
            },
            PeripheralDmaChannel {
                signal: "UE",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(51),
            },
        ],
        dma_memory_regions: None,
        triggers: &[
            PeripheralTrigger {
                input: "EXT_TRG",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "LPTIM2_ETR",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "RTC_ALRA_TRG",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "RTC_ALRB_TRG",
                    },
                    PeripheralTriggerSource {
                        value: 3,
                        source: "TAMP_TRG1",
                    },
                    PeripheralTriggerSource {
                        value: 4,
                        source: "GPDMA1_CH0_TC",
                    },
                    PeripheralTriggerSource {
                        value: 5,
                        source: "GPDMA1_CH1_TC",
                    },
                    PeripheralTriggerSource {
                        value: 6,
                        source: "COMP1_OUT",
                    },
                    PeripheralTriggerSource {
                        value: 7,
                        source: "COMP2_OUT",
                    },
                ],
            },
            PeripheralTrigger {
                input: "IC1",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "LPTIM2_CH1",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "COMP1_OUT",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "COMP2_OUT",
                    },
                ],
            },
            PeripheralTrigger {
                input: "IC2",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "LPTIM2_CH2",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "HSI16_DIV256",
                    },
                ],
            },
            PeripheralTrigger {
                input: "IN1",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "LPTIM2_IN1",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "COMP1_OUT",
                    },
                ],
            },
            PeripheralTrigger {
                input: "IN2",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "LPTIM2_IN2",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "COMP2_OUT",
                    },
                ],
            },
        ],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "LPTIM2",
        }],
        afio: None,
    },
    Peripheral {
        name: "LPUART1",
        address: 0x46002400,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "LPUART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK7",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("LPUART1SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB7ENR",
                field: "LPUART1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB7RSTR",
                field: "LPUART1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB7SMENR",
                field: "LPUART1SMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop2,
            idle_deepest_mode: PowerMode::Stop2,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "CTS",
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
                pin: "PA2",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "DE",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "DE",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "RTS",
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
                pin: "PG5",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "DE",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "RTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PG8",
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
            version: "v1a",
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
                register: "AHB2SMENR",
                field: "PKASMEN",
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
        address: 0x46020800,
        registers: Some(PeripheralRegisters {
            kind: "pwr",
            version: "wba",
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
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB4SMENR",
                field: "PWRSMEN",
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
                signal: "WKUP1",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "WKUP3",
                af: None,
            },
            PeripheralPin {
                pin: "PA12",
                signal: "WKUP6",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "WKUP4",
                af: None,
            },
            PeripheralPin {
                pin: "PA3",
                signal: "WKUP5",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "WKUP2",
                af: None,
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CSLEEP",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "WKUP6",
                af: None,
            },
            PeripheralPin {
                pin: "PA6",
                signal: "CSTOP",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "WKUP7",
                af: None,
            },
            PeripheralPin {
                pin: "PA7",
                signal: "WKUP8",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "WKUP4",
                af: None,
            },
            PeripheralPin {
                pin: "PB14",
                signal: "WKUP7",
                af: None,
            },
            PeripheralPin {
                pin: "PB2",
                signal: "WKUP1",
                af: None,
            },
            PeripheralPin {
                pin: "PB6",
                signal: "WKUP3",
                af: None,
            },
            PeripheralPin {
                pin: "PB7",
                signal: "WKUP5",
                af: None,
            },
            PeripheralPin {
                pin: "PB8",
                signal: "PVD_IN",
                af: None,
            },
            PeripheralPin {
                pin: "PB9",
                signal: "WKUP8",
                af: None,
            },
            PeripheralPin {
                pin: "PC13",
                signal: "WKUP2",
                af: None,
            },
            PeripheralPin {
                pin: "PC6",
                signal: "CSLEEP",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "CSTOP",
                af: Some(0),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "WKUP",
            interrupt: "WKUP",
        }],
        afio: None,
    },
    Peripheral {
        name: "RAMCFG",
        address: 0x40026000,
        registers: Some(PeripheralRegisters {
            kind: "ramcfg",
            version: "wba",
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
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1SMENR",
                field: "RAMCFGSMEN",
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
        name: "RCC",
        address: 0x46020c00,
        registers: Some(PeripheralRegisters {
            kind: "rcc",
            version: "wba",
            block: "RCC",
            ir: &rcc::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[
            PeripheralPin {
                pin: "PA2",
                signal: "LSCO",
                af: None,
            },
            PeripheralPin {
                pin: "PA8",
                signal: "MCO",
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
        name: "RNG",
        address: 0x420c0800,
        registers: Some(PeripheralRegisters {
            kind: "rng",
            version: "wba6",
            block: "RNG",
            ir: &rng::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK2",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR2"),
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
                register: "AHB2SMENR",
                field: "RNGSMEN",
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
        address: 0x46007800,
        registers: Some(PeripheralRegisters {
            kind: "rtc",
            version: "v3_wba",
            block: "RTC",
            ir: &rtc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK7",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("BDCR"),
                field: Some("RTCSEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB7ENR",
                field: "RTCAPBEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB7SMENR",
                field: "RTCAPBSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop2,
            idle_deepest_mode: PowerMode::Stop2,
        }),
        pins: &[
            PeripheralPin {
                pin: "PB14",
                signal: "REFIN",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "OUT2",
                af: None,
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
                register: "AHB2SMENR",
                field: "SAESSMEN",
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
                dma: Some("GPDMA1"),
                request: Some(44),
            },
            PeripheralDmaChannel {
                signal: "OUT",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(45),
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
                register: Some("CCIPR2"),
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
                register: "APB2SMENR",
                field: "SAI1SMEN",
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
                pin: "PA1",
                signal: "CK1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "D1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "D1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "D2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "CK2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "MCLK_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "SCK_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "FS_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "CK1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "SD_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "SD_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "MCLK_B",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "D2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "FS_B",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "SCK_B",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "SD_B",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "SD_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "D1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "SD_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "D2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "FS_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "D3",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "SD_B",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "D1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "SD_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "CK1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "MCLK_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "SD_B",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "D2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "FS_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "CK2",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "SCK_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "D1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PE6",
                signal: "SD_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "FS_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "MCLK_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "SD_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "SCK_B",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "FS_B",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG4",
                signal: "MCLK_B",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "SD_B",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "CK1",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PG7",
                signal: "MCLK_A",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "SCK_A",
                af: Some(13),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "A",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(17),
            },
            PeripheralDmaChannel {
                signal: "B",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(18),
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
        name: "SPI1",
        address: 0x40013000,
        registers: Some(PeripheralRegisters {
            kind: "spi",
            version: "v6",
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
                register: "APB2SMENR",
                field: "SPI1SMEN",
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
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "RDY",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG2",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG3",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG4",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG5",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG6",
                signal: "RDY",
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
                request: Some(1),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(2),
            },
        ],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "GPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "GPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "GPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 3,
                    source: "GPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 4,
                    source: "EXTI4_TRG",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "EXTI9_TRG",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 7,
                    source: "LPTIM2_CH1",
                },
                PeripheralTriggerSource {
                    value: 8,
                    source: "COMP1_OUT",
                },
                PeripheralTriggerSource {
                    value: 9,
                    source: "COMP2_OUT",
                },
                PeripheralTriggerSource {
                    value: 10,
                    source: "RTC_ALRA_TRG",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "RTC_WUT_TRG",
                },
            ],
        }],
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
            version: "v6",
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
                register: "APB1ENR1",
                field: "SPI2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "SPI2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1SMENR1",
                field: "SPI2SMEN",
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
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "SCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "MOSI",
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
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "MISO",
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
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC1",
                signal: "MOSI",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC2",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "NSS",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "SCK",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "MISO",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "SCK",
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
                request: Some(52),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(53),
            },
        ],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "GPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "GPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "GPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 3,
                    source: "GPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 4,
                    source: "EXTI4_TRG",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "EXTI9_TRG",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 7,
                    source: "LPTIM2_CH1",
                },
                PeripheralTriggerSource {
                    value: 8,
                    source: "COMP1_OUT",
                },
                PeripheralTriggerSource {
                    value: 9,
                    source: "COMP2_OUT",
                },
                PeripheralTriggerSource {
                    value: 10,
                    source: "RTC_ALRA_TRG",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "RTC_WUT_TRG",
                },
            ],
        }],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "SPI2",
        }],
        afio: None,
    },
    Peripheral {
        name: "SPI3",
        address: 0x46002000,
        registers: Some(PeripheralRegisters {
            kind: "spi",
            version: "v6",
            block: "SPI",
            ir: &spi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK7",
            kernel_clock: Mux(PeripheralRccMux {
                clock: None,
                register: Some("CCIPR3"),
                field: Some("SPI3SEL"),
                prescaler: None,
            }),
            enable: Some(PeripheralRccRegister {
                register: "APB7ENR",
                field: "SPI3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB7RSTR",
                field: "SPI3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB7SMENR",
                field: "SPI3SMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop2,
            idle_deepest_mode: PowerMode::Stop2,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "SCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "MISO",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "RDY",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "SCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "RDY",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "MOSI",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "MISO",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC10",
                signal: "SCK",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC11",
                signal: "MISO",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC12",
                signal: "MOSI",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "MOSI",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PC4",
                signal: "MISO",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "MOSI",
                af: Some(5),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "MISO",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "MOSI",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG12",
                signal: "NSS",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG13",
                signal: "RDY",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PG9",
                signal: "SCK",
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
                request: Some(3),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(4),
            },
        ],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "GPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "GPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "GPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 3,
                    source: "GPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 4,
                    source: "EXTI4_TRG",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "EXTI8_TRG",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 8,
                    source: "COMP1_OUT",
                },
                PeripheralTriggerSource {
                    value: 10,
                    source: "RTC_ALRA_TRG",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "RTC_WUT_TRG",
                },
            ],
        }],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "SPI3",
        }],
        afio: None,
    },
    Peripheral {
        name: "SYSCFG",
        address: 0x46000400,
        registers: Some(PeripheralRegisters {
            kind: "syscfg",
            version: "wba",
            block: "SYSCFG",
            ir: &syscfg::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK7",
            kernel_clock: Clock("PCLK7"),
            enable: Some(PeripheralRccRegister {
                register: "APB7ENR",
                field: "SYSCFGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB7RSTR",
                field: "SYSCFGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB7SMENR",
                field: "SYSCFGSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Stop2,
            idle_deepest_mode: PowerMode::Stop2,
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
        address: 0x46007c00,
        registers: Some(PeripheralRegisters {
            kind: "tamp",
            version: "wba",
            block: "TAMP",
            ir: &tamp::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[
            PeripheralPin {
                pin: "PA14",
                signal: "IN3",
                af: None,
            },
            PeripheralPin {
                pin: "PA14",
                signal: "OUT6",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "IN6",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "OUT3",
                af: None,
            },
            PeripheralPin {
                pin: "PA7",
                signal: "IN1",
                af: None,
            },
            PeripheralPin {
                pin: "PA7",
                signal: "OUT2",
                af: None,
            },
            PeripheralPin {
                pin: "PB7",
                signal: "IN5",
                af: None,
            },
            PeripheralPin {
                pin: "PB7",
                signal: "OUT4",
                af: None,
            },
            PeripheralPin {
                pin: "PC13",
                signal: "IN4",
                af: None,
            },
            PeripheralPin {
                pin: "PC13",
                signal: "OUT5",
                af: None,
            },
            PeripheralPin {
                pin: "PH3",
                signal: "IN2",
                af: None,
            },
            PeripheralPin {
                pin: "PH3",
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
                register: "APB2SMENR",
                field: "TIM1SMEN",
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
                signal: "CH2N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "ETR",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "BKIN",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "CH3N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "CH2N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "BKIN2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "CH1N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "CH4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "CH3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "CH4N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "CH3N",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PC13",
                signal: "BKIN2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC5",
                signal: "CH4N",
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
                request: Some(19),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(20),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(21),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(22),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(23),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(24),
            },
            PeripheralDmaChannel {
                signal: "COM",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(25),
            },
        ],
        dma_memory_regions: None,
        triggers: &[
            PeripheralTrigger {
                input: "BRK",
                sources: &[
                    PeripheralTriggerSource {
                        value: 1,
                        source: "COMP1_OUT",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "COMP2_OUT",
                    },
                ],
            },
            PeripheralTrigger {
                input: "BRK2",
                sources: &[
                    PeripheralTriggerSource {
                        value: 1,
                        source: "COMP1_OUT",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "COMP2_OUT",
                    },
                ],
            },
            PeripheralTrigger {
                input: "ETR",
                sources: &[
                    PeripheralTriggerSource {
                        value: 1,
                        source: "COMP1_OUT",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "COMP2_OUT",
                    },
                    PeripheralTriggerSource {
                        value: 11,
                        source: "ADC4_AWD1",
                    },
                    PeripheralTriggerSource {
                        value: 12,
                        source: "ADC4_AWD2",
                    },
                    PeripheralTriggerSource {
                        value: 13,
                        source: "ADC4_AWD3",
                    },
                ],
            },
            PeripheralTrigger {
                input: "ITR",
                sources: &[
                    PeripheralTriggerSource {
                        value: 1,
                        source: "TIM2_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "TIM3_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 3,
                        source: "TIM4_TRGO",
                    },
                    PeripheralTriggerSource {
                        value: 7,
                        source: "TIM16_OC1",
                    },
                    PeripheralTriggerSource {
                        value: 8,
                        source: "TIM17_OC1",
                    },
                ],
            },
            PeripheralTrigger {
                input: "OCREF_CLR",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "COMP1_OUT",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "COMP2_OUT",
                    },
                ],
            },
            PeripheralTrigger {
                input: "SYS_BRK",
                sources: &[
                    PeripheralTriggerSource {
                        value: 0,
                        source: "CORTEX_M33_LOCKUP",
                    },
                    PeripheralTriggerSource {
                        value: 1,
                        source: "PVD",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "SRAM_PARITY_ERROR",
                    },
                    PeripheralTriggerSource {
                        value: 3,
                        source: "FLASH_ECC_ERROR",
                    },
                    PeripheralTriggerSource {
                        value: 4,
                        source: "HSE32_HSECSS",
                    },
                ],
            },
            PeripheralTrigger {
                input: "TI1",
                sources: &[
                    PeripheralTriggerSource {
                        value: 1,
                        source: "COMP1_OUT",
                    },
                    PeripheralTriggerSource {
                        value: 2,
                        source: "COMP2_OUT",
                    },
                ],
            },
        ],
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
                register: "APB2SMENR",
                field: "TIM16SMEN",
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
                pin: "PA2",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "CH1N",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "BKIN",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "BKIN",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "CH1N",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "CH1",
                af: Some(14),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CC1",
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
                dma: Some("GPDMA1"),
                request: Some(38),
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
                register: "APB2SMENR",
                field: "TIM17SMEN",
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
                pin: "PA1",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "BKIN",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "CH1N",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "CH1",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "CH1",
                af: Some(14),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CC1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(39),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(40),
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
                register: "APB1SMENR1",
                field: "TIM2SMEN",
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
                pin: "PA6",
                signal: "CH4",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "CH3",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "CH2",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CH1",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB6",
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
                request: Some(26),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(27),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(28),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(29),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(30),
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
                register: "APB1ENR1",
                field: "TIM3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "TIM3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1SMENR1",
                field: "TIM3SMEN",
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
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA0",
                signal: "ETR",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "ETR",
                af: Some(14),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "CH4",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC3",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PC4",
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
                pin: "PE2",
                signal: "ETR",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE4",
                signal: "CH2",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE5",
                signal: "CH3",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PE6",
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
                request: Some(31),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(32),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(33),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(34),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(35),
            },
            PeripheralDmaChannel {
                signal: "TRG",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(36),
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
                register: "APB1ENR1",
                field: "TIM4EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "TIM4RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1SMENR1",
                field: "TIM4SMEN",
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
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "CH2",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "CH3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "CH4",
                af: Some(12),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "CH1",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "CH2",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD14",
                signal: "CH3",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "CH4",
                af: Some(13),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "ETR",
                af: Some(13),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(60),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(61),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(62),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(63),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(64),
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
        name: "TSC",
        address: 0x40024000,
        registers: Some(PeripheralRegisters {
            kind: "tsc",
            version: "v3",
            block: "TSC",
            ir: &tsc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHB1ENR",
                field: "TSCEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHB1RSTR",
                field: "TSCRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHB1SMENR",
                field: "TSCSMEN",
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
                signal: "G2_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "G2_IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "G3_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "G3_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "G4_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "G4_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "G4_IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "G1_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "G1_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "G1_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "G1_IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "G4_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "SYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "G6_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "G6_IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "G3_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "G3_IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "G5_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "G5_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "G5_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "G2_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "G2_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PC13",
                signal: "G5_IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD0",
                signal: "G8_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD1",
                signal: "G8_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD12",
                signal: "G6_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD13",
                signal: "G6_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD15",
                signal: "G8_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "SYNC",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "G8_IO1",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE0",
                signal: "G7_IO4",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE1",
                signal: "G7_IO3",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE2",
                signal: "G7_IO2",
                af: Some(9),
            },
            PeripheralPin {
                pin: "PE3",
                signal: "G7_IO1",
                af: Some(9),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "TSC",
        }],
        afio: None,
    },
    Peripheral {
        name: "TS_CAL1",
        address: 0xbfa0710,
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
        address: 0xbfa0742,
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
        name: "UID",
        address: 0xbfa0700,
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
                register: "APB2SMENR",
                field: "USART1SMEN",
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
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG10",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG11",
                signal: "CTS",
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
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PG9",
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
                request: Some(11),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(12),
            },
        ],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "GPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "GPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "GPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 3,
                    source: "GPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 4,
                    source: "EXTI6_TRG",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "EXTI9_TRG",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 7,
                    source: "LPTIM2_CH1",
                },
                PeripheralTriggerSource {
                    value: 8,
                    source: "COMP1_OUT",
                },
                PeripheralTriggerSource {
                    value: 9,
                    source: "COMP2_OUT",
                },
                PeripheralTriggerSource {
                    value: 10,
                    source: "RTC_ALRA_TRG",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "RTC_WUT_TRG",
                },
            ],
        }],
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
                register: "APB1ENR1",
                field: "USART2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "USART2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1SMENR1",
                field: "USART2SMEN",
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
                pin: "PA11",
                signal: "RX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "TX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA14",
                signal: "TX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "DE",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "RTS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "TX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "DE",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "RTS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "CTS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "CTS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "CK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "RX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "RX",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC7",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC8",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC9",
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD3",
                signal: "CTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD5",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD8",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD9",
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
                dma: Some("GPDMA1"),
                request: Some(13),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(14),
            },
        ],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            input: "TRG",
            sources: &[
                PeripheralTriggerSource {
                    value: 0,
                    source: "GPDMA1_CH0_TC",
                },
                PeripheralTriggerSource {
                    value: 1,
                    source: "GPDMA1_CH1_TC",
                },
                PeripheralTriggerSource {
                    value: 2,
                    source: "GPDMA1_CH2_TC",
                },
                PeripheralTriggerSource {
                    value: 3,
                    source: "GPDMA1_CH3_TC",
                },
                PeripheralTriggerSource {
                    value: 4,
                    source: "EXTI6_TRG",
                },
                PeripheralTriggerSource {
                    value: 5,
                    source: "EXTI9_TRG",
                },
                PeripheralTriggerSource {
                    value: 6,
                    source: "LPTIM1_CH1",
                },
                PeripheralTriggerSource {
                    value: 7,
                    source: "LPTIM2_CH1",
                },
                PeripheralTriggerSource {
                    value: 8,
                    source: "COMP1_OUT",
                },
                PeripheralTriggerSource {
                    value: 9,
                    source: "COMP2_OUT",
                },
                PeripheralTriggerSource {
                    value: 10,
                    source: "RTC_ALRA_TRG",
                },
                PeripheralTriggerSource {
                    value: 11,
                    source: "RTC_WUT_TRG",
                },
            ],
        }],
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
                register: "APB1ENR1",
                field: "USART3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR1",
                field: "USART3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1SMENR1",
                field: "USART3SMEN",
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
                pin: "PA15",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "RX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "CTS",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "CK",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "TX",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "CK",
                af: Some(8),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "CTS",
                af: Some(7),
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
                signal: "TX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PC5",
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
                pin: "PD2",
                signal: "DE",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD2",
                signal: "RTS",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD4",
                signal: "RX",
                af: Some(7),
            },
            PeripheralPin {
                pin: "PD9",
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
                request: Some(65),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: None,
                remap: &[],
                dma: Some("GPDMA1"),
                request: Some(66),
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
                register: Some("CCIPR2"),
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
                register: "AHB2SMENR",
                field: "USB_OTG_HSSMEN",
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
                pin: "PA14",
                signal: "SOF",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "SOF",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD6",
                signal: "DP",
                af: None,
            },
            PeripheralPin {
                pin: "PD7",
                signal: "DM",
                af: None,
            },
            PeripheralPin {
                pin: "PD8",
                signal: "ID",
                af: Some(10),
            },
            PeripheralPin {
                pin: "PD9",
                signal: "VBUS",
                af: None,
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "EP1_IN",
                interrupt: "USB_OTG_HS",
            },
            PeripheralInterrupt {
                signal: "EP1_OUT",
                interrupt: "USB_OTG_HS",
            },
            PeripheralInterrupt {
                signal: "GLOBAL",
                interrupt: "USB_OTG_HS",
            },
            PeripheralInterrupt {
                signal: "OTG",
                interrupt: "USB_OTG_HS",
            },
            PeripheralInterrupt {
                signal: "WKUP",
                interrupt: "USB_OTG_HS",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "VREFBUF",
        address: 0x46007400,
        registers: Some(PeripheralRegisters {
            kind: "vrefbuf",
            version: "v2a1",
            block: "VREFBUF",
            ir: &vrefbuf::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK7",
            kernel_clock: Clock("PCLK7"),
            enable: Some(PeripheralRccRegister {
                register: "APB7ENR",
                field: "VREFEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB7RSTR",
                field: "VREFRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB7SMENR",
                field: "VREFSMEN",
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
        name: "VREFINTCAL",
        address: 0xbfa07a5,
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
                register: "APB1ENR1",
                field: "WWDGEN",
            }),
            reset: None,
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1SMENR1",
                field: "WWDGSMEN",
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
];
pub(crate) static INTERRUPTS: &[Interrupt] = &[
    Interrupt {
        name: "WWDG",
        number: 0,
    },
    Interrupt { name: "PVD", number: 1 },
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
        name: "IWDG",
        number: 27,
    },
    Interrupt {
        name: "SAES",
        number: 28,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL0",
        number: 29,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL1",
        number: 30,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL2",
        number: 31,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL3",
        number: 32,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL4",
        number: 33,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL5",
        number: 34,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL6",
        number: 35,
    },
    Interrupt {
        name: "GPDMA1_CHANNEL7",
        number: 36,
    },
    Interrupt {
        name: "TIM1_BRK",
        number: 37,
    },
    Interrupt {
        name: "TIM1_UP",
        number: 38,
    },
    Interrupt {
        name: "TIM1_TRG_COM",
        number: 39,
    },
    Interrupt {
        name: "TIM1_CC",
        number: 40,
    },
    Interrupt {
        name: "TIM2",
        number: 41,
    },
    Interrupt {
        name: "TIM3",
        number: 42,
    },
    Interrupt {
        name: "I2C1_EV",
        number: 43,
    },
    Interrupt {
        name: "I2C1_ER",
        number: 44,
    },
    Interrupt {
        name: "SPI1",
        number: 45,
    },
    Interrupt {
        name: "USART1",
        number: 46,
    },
    Interrupt {
        name: "USART2",
        number: 47,
    },
    Interrupt {
        name: "LPUART1",
        number: 48,
    },
    Interrupt {
        name: "LPTIM1",
        number: 49,
    },
    Interrupt {
        name: "LPTIM2",
        number: 50,
    },
    Interrupt {
        name: "TIM16",
        number: 51,
    },
    Interrupt {
        name: "TIM17",
        number: 52,
    },
    Interrupt {
        name: "COMP",
        number: 53,
    },
    Interrupt {
        name: "I2C3_EV",
        number: 54,
    },
    Interrupt {
        name: "I2C3_ER",
        number: 55,
    },
    Interrupt {
        name: "SAI1",
        number: 56,
    },
    Interrupt {
        name: "TSC",
        number: 57,
    },
    Interrupt {
        name: "AES",
        number: 58,
    },
    Interrupt {
        name: "RNG",
        number: 59,
    },
    Interrupt {
        name: "FPU",
        number: 60,
    },
    Interrupt {
        name: "HASH",
        number: 61,
    },
    Interrupt {
        name: "PKA",
        number: 62,
    },
    Interrupt {
        name: "SPI3",
        number: 63,
    },
    Interrupt {
        name: "ICACHE",
        number: 64,
    },
    Interrupt {
        name: "ADC4",
        number: 65,
    },
    Interrupt {
        name: "RADIO",
        number: 66,
    },
    Interrupt {
        name: "WKUP",
        number: 67,
    },
    Interrupt {
        name: "HSEM",
        number: 68,
    },
    Interrupt {
        name: "HSEM_S",
        number: 69,
    },
    Interrupt {
        name: "WKUP_S",
        number: 70,
    },
    Interrupt {
        name: "RCC_AUDIOSYNC",
        number: 71,
    },
    Interrupt {
        name: "TIM4",
        number: 72,
    },
    Interrupt {
        name: "I2C2_EV",
        number: 73,
    },
    Interrupt {
        name: "I2C2_ER",
        number: 74,
    },
    Interrupt {
        name: "SPI2",
        number: 75,
    },
    Interrupt {
        name: "USB_OTG_HS",
        number: 76,
    },
    Interrupt {
        name: "I2C4_EV",
        number: 77,
    },
    Interrupt {
        name: "I2C4_ER",
        number: 78,
    },
    Interrupt {
        name: "USART3",
        number: 79,
    },
    Interrupt {
        name: "EXTI19_RADIO_IO",
        number: 80,
    },
    Interrupt {
        name: "EXTI20_RADIO_IO",
        number: 81,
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
    Pin { name: "PH3" },
];
#[path = "../registers/adc_v2_wba.rs"]
pub mod adc;
#[path = "../registers/aes_v3b.rs"]
pub mod aes;
#[path = "../registers/comp_u5.rs"]
pub mod comp;
#[path = "../registers/crc_v3_h5_ef.rs"]
pub mod crc;
#[path = "../registers/dbgmcu_wba.rs"]
pub mod dbgmcu;
#[path = "../registers/desig_wba.rs"]
pub mod desig;
#[path = "../registers/exti_u3.rs"]
pub mod exti;
#[path = "../registers/flash_v4_wba.rs"]
pub mod flash;
#[path = "../registers/gpdma_v1.rs"]
pub mod gpdma;
#[path = "../registers/gpio_v2.rs"]
pub mod gpio;
#[path = "../registers/gtzc_wba.rs"]
pub mod gtzc;
#[path = "../registers/hash_v4.rs"]
pub mod hash;
#[path = "../registers/hsem_wba.rs"]
pub mod hsem;
#[path = "../registers/i2c_v3.rs"]
pub mod i2c;
#[path = "../registers/icache_v1_4crr.rs"]
pub mod icache;
#[path = "../registers/iwdg_v3.rs"]
pub mod iwdg;
#[path = "../registers/lptim_v2a.rs"]
pub mod lptim;
#[path = "../registers/otg_v1.rs"]
pub mod otg;
#[path = "../registers/pka_v1a.rs"]
pub mod pka;
#[path = "../registers/pwr_wba.rs"]
pub mod pwr;
#[path = "../registers/ramcfg_wba.rs"]
pub mod ramcfg;
#[path = "../registers/rcc_wba.rs"]
pub mod rcc;
#[path = "../registers/rng_wba6.rs"]
pub mod rng;
#[path = "../registers/rtc_v3_wba.rs"]
pub mod rtc;
#[path = "../registers/saes_v1a.rs"]
pub mod saes;
#[path = "../registers/sai_v4_2pdm.rs"]
pub mod sai;
#[path = "../registers/spi_v6.rs"]
pub mod spi;
#[path = "../registers/syscfg_wba.rs"]
pub mod syscfg;
#[path = "../registers/tamp_wba.rs"]
pub mod tamp;
#[path = "../registers/timer_v2.rs"]
pub mod timer;
#[path = "../registers/tsc_v3.rs"]
pub mod tsc;
#[path = "../registers/tscal_v1.rs"]
pub mod tscal;
#[path = "../registers/uid_v1.rs"]
pub mod uid;
#[path = "../registers/usart_v4.rs"]
pub mod usart;
#[path = "../registers/vrefbuf_v2a1.rs"]
pub mod vrefbuf;
#[path = "../registers/vrefintcal_v1.rs"]
pub mod vrefintcal;
#[path = "../registers/wwdg_v2.rs"]
pub mod wwdg;
