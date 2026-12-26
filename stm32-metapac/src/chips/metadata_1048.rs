
pub(crate) static PERIPHERALS: &[Peripheral] = &[
    Peripheral {
        name: "ADC1",
        address: 0x41006000,
        registers: None,
        rcc: None,
        power: None,
        pins: &[
            PeripheralPin {
                pin: "PA2",
                signal: "VINM2",
                af: None,
            },
            PeripheralPin {
                pin: "PA3",
                signal: "VINP2",
                af: None,
            },
            PeripheralPin {
                pin: "PB0",
                signal: "VINM1",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "VINP1",
                af: None,
            },
            PeripheralPin {
                pin: "PB2",
                signal: "VINM0",
                af: None,
            },
            PeripheralPin {
                pin: "PB3",
                signal: "VINP0",
                af: None,
            },
            PeripheralPin {
                pin: "PB4",
                signal: "VINM3",
                af: None,
            },
            PeripheralPin {
                pin: "PB5",
                signal: "VINP3",
                af: None,
            },
        ],
        dma_channels: &[PeripheralDmaChannel {
            signal: "ADC",
            channel: None,
            dmamux: Some("DMAMUX1"),
            remap: &[],
            dma: None,
            request: Some(5),
        }],
        dma_memory_regions: None,
        triggers: &[
            PeripheralTrigger {
                signal: "ADC_EXT_TRG2",
                source: "TIM2_TRGO",
            },
            PeripheralTrigger {
                signal: "ADC_EXT_TRG3",
                source: "TIM2_CC4",
            },
            PeripheralTrigger {
                signal: "ADC_EXT_TRG5",
                source: "TIM2_CC3",
            },
        ],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "ADC",
        }],
        afio: None,
    },
    Peripheral {
        name: "AES",
        address: 0x48900000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHBENR",
                field: "AESEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHBRSTR",
                field: "AESRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHBSMENR",
                field: "AESSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "IN",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(39),
            },
            PeripheralDmaChannel {
                signal: "OUT",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(40),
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
        address: 0x40009000,
        registers: Some(PeripheralRegisters {
            kind: "comp",
            version: "v3",
            block: "COMP",
            ir: &comp::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK0",
            kernel_clock: Clock("PCLK0"),
            enable: Some(PeripheralRccRegister {
                register: "APB0ENR",
                field: "COMPEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB0RSTR",
                field: "COMPRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB0SMENR",
                field: "COMPSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA13",
                signal: "INM",
                af: None,
            },
            PeripheralPin {
                pin: "PA14",
                signal: "INP",
                af: None,
            },
            PeripheralPin {
                pin: "PA4",
                signal: "OUT",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "INM",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "INP",
                af: None,
            },
            PeripheralPin {
                pin: "PB15",
                signal: "OUT",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "INP",
                af: None,
            },
            PeripheralPin {
                pin: "PB3",
                signal: "INM",
                af: None,
            },
            PeripheralPin {
                pin: "PB6",
                signal: "OUT",
                af: Some(2),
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
        name: "CRC",
        address: 0x48200000,
        registers: Some(PeripheralRegisters {
            kind: "crc",
            version: "v3",
            block: "CRC",
            ir: &crc::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHBENR",
                field: "CRCEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHBRSTR",
                field: "CRCRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHBSMENR",
                field: "CRCSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "DAC1",
        address: 0x40006000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK0",
            kernel_clock: Clock("PCLK0"),
            enable: Some(PeripheralRccRegister {
                register: "APB0ENR",
                field: "DACEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB0RSTR",
                field: "DACRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB0SMENR",
                field: "DACSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA13",
                signal: "OUT1",
                af: None,
            },
            PeripheralPin {
                pin: "PB4",
                signal: "VCMBUFF",
                af: None,
            },
        ],
        dma_channels: &[PeripheralDmaChannel {
            signal: "OUT1",
            channel: None,
            dmamux: Some("DMAMUX1"),
            remap: &[],
            dma: None,
            request: Some(6),
        }],
        dma_memory_regions: None,
        triggers: &[PeripheralTrigger {
            signal: "DAC_CHX_TRG2",
            source: "TIM2_TRGO",
        }],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "DAC",
        }],
        afio: None,
    },
    Peripheral {
        name: "DBGMCU",
        address: 0x40008000,
        registers: Some(PeripheralRegisters {
            kind: "dbgmcu",
            version: "wl3",
            block: "DBGMCU",
            ir: &dbgmcu::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK0",
            kernel_clock: Clock("PCLK0"),
            enable: Some(PeripheralRccRegister {
                register: "APB0ENR",
                field: "DBGMCUEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB0RSTR",
                field: "DBGMCURST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB0SMENR",
                field: "DBGMCUSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "DMA1",
        address: 0x48700000,
        registers: Some(PeripheralRegisters {
            kind: "bdma",
            version: "v1",
            block: "DMA",
            ir: &bdma::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHBENR",
                field: "DMAEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHBRSTR",
                field: "DMARST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHBSMENR",
                field: "DMASMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "CH1",
                interrupt: "DMA",
            },
            PeripheralInterrupt {
                signal: "CH2",
                interrupt: "DMA",
            },
            PeripheralInterrupt {
                signal: "CH3",
                interrupt: "DMA",
            },
            PeripheralInterrupt {
                signal: "CH4",
                interrupt: "DMA",
            },
            PeripheralInterrupt {
                signal: "CH5",
                interrupt: "DMA",
            },
            PeripheralInterrupt {
                signal: "CH6",
                interrupt: "DMA",
            },
            PeripheralInterrupt {
                signal: "CH7",
                interrupt: "DMA",
            },
            PeripheralInterrupt {
                signal: "CH8",
                interrupt: "DMA",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "DMAMUX1",
        address: 0x48800000,
        registers: Some(PeripheralRegisters {
            kind: "dmamux",
            version: "v1",
            block: "DMAMUX",
            ir: &dmamux::REGISTERS,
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
        address: 0x40001000,
        registers: Some(PeripheralRegisters {
            kind: "flash",
            version: "wl3",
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
        name: "GPIOA",
        address: 0x48000000,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHBENR",
                field: "GPIOAEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHBRSTR",
                field: "GPIOARST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHBSMENR",
                field: "GPIOASMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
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
        address: 0x48100000,
        registers: Some(PeripheralRegisters {
            kind: "gpio",
            version: "v2",
            block: "GPIO",
            ir: &gpio::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHBENR",
                field: "GPIOBEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHBRSTR",
                field: "GPIOBRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHBSMENR",
                field: "GPIOBSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "I2C1",
        address: 0x41000000,
        registers: Some(PeripheralRegisters {
            kind: "i2c",
            version: "v2",
            block: "I2C",
            ir: &i2c::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR",
                field: "I2C1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR",
                field: "I2C1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1SMENR",
                field: "I2C1SMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "SCL",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "SDA",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "SMBA",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "SDA",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "SCL",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "SMBA",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "SCL",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "SDA",
                af: Some(0),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(11),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(12),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "I2C1",
            },
            PeripheralInterrupt {
                signal: "EV",
                interrupt: "I2C1",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "I2C2",
        address: 0x41001000,
        registers: Some(PeripheralRegisters {
            kind: "i2c",
            version: "v2",
            block: "I2C",
            ir: &i2c::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR",
                field: "I2C2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR",
                field: "I2C2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1SMENR",
                field: "I2C2SMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA13",
                signal: "SCL",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA14",
                signal: "SDA",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "SMBA",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "SCL",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "SDA",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "SMBA",
                af: Some(0),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(13),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(14),
            },
        ],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[
            PeripheralInterrupt {
                signal: "ER",
                interrupt: "I2C2",
            },
            PeripheralInterrupt {
                signal: "EV",
                interrupt: "I2C2",
            },
        ],
        afio: None,
    },
    Peripheral {
        name: "IWDG",
        address: 0x40003000,
        registers: Some(PeripheralRegisters {
            kind: "iwdg",
            version: "v2",
            block: "IWDG",
            ir: &iwdg::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK0",
            kernel_clock: Clock("PCLK0"),
            enable: Some(PeripheralRccRegister {
                register: "APB0ENR",
                field: "WDGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB0RSTR",
                field: "WDGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB0SMENR",
                field: "WDGSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "LCD",
        address: 0x40007000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK0",
            kernel_clock: Clock("PCLK0"),
            enable: Some(PeripheralRccRegister {
                register: "APB0ENR",
                field: "LCDEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB0RSTR",
                field: "LCDRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB0SMENR",
                field: "LCDSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "COM4",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA0",
                signal: "SEG12",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "SEG0",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA10",
                signal: "SEG4",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "SEG5",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA13",
                signal: "SEG10",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA14",
                signal: "SEG11",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "SEG1",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "SEG2",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "SEG9",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "COM0",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "SEG3",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "COM1",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "SEG6",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "COM3",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "VLCD",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "SEG7",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "SEG8",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "COM5",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "SEG13",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "COM6",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "SEG14",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "COM7",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "SEG15",
                af: Some(6),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "COM2",
                af: Some(6),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "LCD",
        }],
        afio: None,
    },
    Peripheral {
        name: "LCSC",
        address: 0x4000a000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK0",
            kernel_clock: Clock("PCLK0"),
            enable: Some(PeripheralRccRegister {
                register: "APB0ENR",
                field: "LCSCEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB0RSTR",
                field: "LCSCRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB0SMENR",
                field: "LCSCSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA14",
                signal: "LCB",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "LCA",
                af: None,
            },
            PeripheralPin {
                pin: "PB2",
                signal: "LCT",
                af: None,
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "LCSC",
        }],
        afio: None,
    },
    Peripheral {
        name: "LPAWUR",
        address: 0x49001000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK2",
            kernel_clock: Clock("PCLK2"),
            enable: Some(PeripheralRccRegister {
                register: "APB2ENR",
                field: "LPAWUREN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB2RSTR",
                field: "LPAWURRST",
            }),
            sleep_enable: None,
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "LPAWUR",
        }],
        afio: None,
    },
    Peripheral {
        name: "LPUART1",
        address: 0x41005000,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "LPUART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR",
                field: "LPUARTEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR",
                field: "LPUARTRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1SMENR",
                field: "LPUARTSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA10",
                signal: "CTS",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "TX",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "RX",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "DE",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "RTS",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "DE",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "RTS",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "CTS",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "TX",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "TX",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "RX",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "TX",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "RX",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "RX",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "CTS",
                af: Some(1),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(21),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(22),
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
        name: "PWR",
        address: 0x48500000,
        registers: None,
        rcc: None,
        power: None,
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "WKUP12",
                af: None,
            },
            PeripheralPin {
                pin: "PA1",
                signal: "WKUP13",
                af: None,
            },
            PeripheralPin {
                pin: "PA10",
                signal: "WKUP10",
                af: None,
            },
            PeripheralPin {
                pin: "PA11",
                signal: "WKUP11",
                af: None,
            },
            PeripheralPin {
                pin: "PA2",
                signal: "WKUP14",
                af: None,
            },
            PeripheralPin {
                pin: "PA3",
                signal: "WKUP15",
                af: None,
            },
            PeripheralPin {
                pin: "PA7",
                signal: "WKUP7",
                af: None,
            },
            PeripheralPin {
                pin: "PA8",
                signal: "WKUP8",
                af: None,
            },
            PeripheralPin {
                pin: "PA9",
                signal: "WKUP9",
                af: None,
            },
            PeripheralPin {
                pin: "PB0",
                signal: "WKUP0",
                af: None,
            },
            PeripheralPin {
                pin: "PB1",
                signal: "WKUP1",
                af: None,
            },
            PeripheralPin {
                pin: "PB14",
                signal: "PVD_IN",
                af: None,
            },
            PeripheralPin {
                pin: "PB2",
                signal: "WKUP2",
                af: None,
            },
            PeripheralPin {
                pin: "PB3",
                signal: "WKUP3",
                af: None,
            },
            PeripheralPin {
                pin: "PB4",
                signal: "WKUP4",
                af: None,
            },
            PeripheralPin {
                pin: "PB5",
                signal: "WKUP5",
                af: None,
            },
            PeripheralPin {
                pin: "PB6",
                signal: "WKUP6",
                af: None,
            },
            PeripheralPin {
                pin: "PB7",
                signal: "WKUP7",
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
        name: "RCC",
        address: 0x48400000,
        registers: Some(PeripheralRegisters {
            kind: "rcc",
            version: "wl3",
            block: "RCC",
            ir: &rcc::REGISTERS,
        }),
        rcc: None,
        power: None,
        pins: &[
            PeripheralPin {
                pin: "PA11",
                signal: "MCO",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA4",
                signal: "LCO",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "MCO",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "LCO",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "OSC32_OUT",
                af: None,
            },
            PeripheralPin {
                pin: "PB13",
                signal: "OSC32_IN",
                af: None,
            },
            PeripheralPin {
                pin: "PB14",
                signal: "MCO",
                af: Some(3),
            },
        ],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[PeripheralInterrupt {
            signal: "GLOBAL",
            interrupt: "RCC",
        }],
        afio: None,
    },
    Peripheral {
        name: "RNG",
        address: 0x48600000,
        registers: Some(PeripheralRegisters {
            kind: "rng",
            version: "wb0",
            block: "RNG",
            ir: &rng::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "HCLK1",
            kernel_clock: Clock("HCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "AHBENR",
                field: "RNGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "AHBRSTR",
                field: "RNGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "AHBSMENR",
                field: "RNGSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "RTC",
        address: 0x40004000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK0",
            kernel_clock: Clock("PCLK0"),
            enable: Some(PeripheralRccRegister {
                register: "APB0ENR",
                field: "RTCEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB0RSTR",
                field: "RTCRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB0SMENR",
                field: "RTCSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA8",
                signal: "OUT",
                af: None,
            },
            PeripheralPin {
                pin: "PA8",
                signal: "TAMP1",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "TS",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "OUT",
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
        name: "SPI1",
        address: 0x41002000,
        registers: Some(PeripheralRegisters {
            kind: "spi",
            version: "v3_i2s",
            block: "SPI",
            ir: &spi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR",
                field: "SPI1EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR",
                field: "SPI1RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1SMENR",
                field: "SPI1SMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA12",
                signal: "NSS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA13",
                signal: "SCK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA14",
                signal: "MISO",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "MOSI",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "NSS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "SCK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "NSS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "SCK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "MISO",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "MOSI",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "MISO",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "MOSI",
                af: Some(3),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(7),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(8),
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
        name: "SPI3",
        address: 0x41007000,
        registers: Some(PeripheralRegisters {
            kind: "spi",
            version: "v3_i2s",
            block: "SPI",
            ir: &spi::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR",
                field: "SPI3EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR",
                field: "SPI3RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1SMENR",
                field: "SPI3SMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA10",
                signal: "I2S_MCK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "I2S_SD",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA11",
                signal: "MOSI",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "I2S_MCK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "I2S_CK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "SCK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "MISO",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "I2S_WS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "NSS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB4",
                signal: "MISO",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "I2S_WS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB5",
                signal: "NSS",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "I2S_CK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "SCK",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "I2S_SD",
                af: Some(3),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "MOSI",
                af: Some(3),
            },
        ],
        dma_channels: &[],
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
        address: 0x40000000,
        registers: None,
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK0",
            kernel_clock: Clock("PCLK0"),
            enable: Some(PeripheralRccRegister {
                register: "APB0ENR",
                field: "SYSCFGEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB0RSTR",
                field: "SYSCFGRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB0SMENR",
                field: "SYSCFGSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[],
        dma_channels: &[],
        dma_memory_regions: None,
        triggers: &[],
        interrupts: &[],
        afio: None,
    },
    Peripheral {
        name: "TIM16",
        address: 0x40005000,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v3",
            block: "TIM_1CH_CMP",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK0",
            kernel_clock: Clock("PCLK0_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB0ENR",
                field: "TIM16EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB0RSTR",
                field: "TIM16RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB0SMENR",
                field: "TIM16SMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA1",
                signal: "BRK",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "CH1N",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "CH1",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "CH1N",
                af: Some(2),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "BRK",
                af: Some(2),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(35),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(36),
            },
        ],
        dma_memory_regions: None,
        triggers: &[
            PeripheralTrigger {
                signal: "TIMX_TI1_IN1",
                source: "LSI",
            },
            PeripheralTrigger {
                signal: "TIMX_TI1_IN2",
                source: "LSE",
            },
            PeripheralTrigger {
                signal: "TIMX_TI1_IN3",
                source: "RTC_WAKEUP",
            },
            PeripheralTrigger {
                signal: "TIMX_BRK_IN1",
                source: "COMP1_OUT",
            },
        ],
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
        name: "TIM2",
        address: 0x40002000,
        registers: Some(PeripheralRegisters {
            kind: "timer",
            version: "v3",
            block: "TIM_GP16",
            ir: &timer::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK0",
            kernel_clock: Clock("PCLK0_TIM"),
            enable: Some(PeripheralRccRegister {
                register: "APB0ENR",
                field: "TIM2EN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB0RSTR",
                field: "TIM2RST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB0SMENR",
                field: "TIM2SMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "CH3",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "CH4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA12",
                signal: "CH1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA13",
                signal: "ETR",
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
                pin: "PA4",
                signal: "CH1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA5",
                signal: "CH2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "CH1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA7",
                signal: "CH2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "CH3",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "CH4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB10",
                signal: "CH2",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "CH1",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "CH3",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB13",
                signal: "CH4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "ETR",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "CH4",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB6",
                signal: "CH3",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB7",
                signal: "ETR",
                af: Some(4),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "CH4",
                af: Some(4),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "CH1",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(30),
            },
            PeripheralDmaChannel {
                signal: "CH2",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(31),
            },
            PeripheralDmaChannel {
                signal: "CH3",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(32),
            },
            PeripheralDmaChannel {
                signal: "CH4",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(33),
            },
            PeripheralDmaChannel {
                signal: "UP",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(34),
            },
        ],
        dma_memory_regions: None,
        triggers: &[
            PeripheralTrigger {
                signal: "TIMX_TI4_IN1",
                source: "COMP1_OUT",
            },
            PeripheralTrigger {
                signal: "TIMX_TI4_IN3",
                source: "COMP1_OUT_OR_COMP2_OUT",
            },
            PeripheralTrigger {
                signal: "TIMX_ETR_IN1",
                source: "COMP1_OUT",
            },
        ],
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
        name: "USART1",
        address: 0x41004000,
        registers: Some(PeripheralRegisters {
            kind: "usart",
            version: "v4",
            block: "USART",
            ir: &usart::REGISTERS,
        }),
        rcc: Some(PeripheralRcc {
            bus_clock: "PCLK1",
            kernel_clock: Clock("PCLK1"),
            enable: Some(PeripheralRccRegister {
                register: "APB1ENR",
                field: "USARTEN",
            }),
            reset: Some(PeripheralRccRegister {
                register: "APB1RSTR",
                field: "USARTRST",
            }),
            sleep_enable: Some(PeripheralRccRegister {
                register: "APB1SMENR",
                field: "USARTSMEN",
            }),
            stop_enable: None,
            autonomous_enable: None,
        }),
        power: Some(PeripheralPower {
            active_deepest_mode: PowerMode::Sleep,
            idle_deepest_mode: PowerMode::Sleep,
        }),
        pins: &[
            PeripheralPin {
                pin: "PA0",
                signal: "CTS",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA1",
                signal: "TX",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA15",
                signal: "RX",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA2",
                signal: "CK",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "DE",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA3",
                signal: "RTS",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA6",
                signal: "CTS",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA8",
                signal: "RX",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PA9",
                signal: "TX",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB0",
                signal: "RX",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB1",
                signal: "CK",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "DE",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB11",
                signal: "RTS",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "DE",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB12",
                signal: "RTS",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB14",
                signal: "RX",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB15",
                signal: "TX",
                af: Some(1),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "DE",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB2",
                signal: "RTS",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB3",
                signal: "CTS",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB8",
                signal: "CK",
                af: Some(0),
            },
            PeripheralPin {
                pin: "PB9",
                signal: "TX",
                af: Some(0),
            },
        ],
        dma_channels: &[
            PeripheralDmaChannel {
                signal: "RX",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(17),
            },
            PeripheralDmaChannel {
                signal: "TX",
                channel: None,
                dmamux: Some("DMAMUX1"),
                remap: &[],
                dma: None,
                request: Some(18),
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
];
pub(crate) static INTERRUPTS: &[Interrupt] = &[
    Interrupt {
        name: "FLASH",
        number: 0,
    },
    Interrupt { name: "RCC", number: 1 },
    Interrupt { name: "PVD", number: 2 },
    Interrupt {
        name: "I2C1",
        number: 3,
    },
    Interrupt {
        name: "I2C2",
        number: 4,
    },
    Interrupt {
        name: "SPI1",
        number: 5,
    },
    Interrupt {
        name: "SPI3",
        number: 7,
    },
    Interrupt {
        name: "USART1",
        number: 8,
    },
    Interrupt {
        name: "LPUART1",
        number: 9,
    },
    Interrupt {
        name: "TIM2",
        number: 10,
    },
    Interrupt {
        name: "RTC",
        number: 11,
    },
    Interrupt {
        name: "ADC",
        number: 12,
    },
    Interrupt {
        name: "AES",
        number: 13,
    },
    Interrupt {
        name: "GPIOA",
        number: 15,
    },
    Interrupt {
        name: "GPIOB",
        number: 16,
    },
    Interrupt {
        name: "DMA",
        number: 17,
    },
    Interrupt {
        name: "LPAWUR",
        number: 18,
    },
    Interrupt {
        name: "COMP1",
        number: 19,
    },
    Interrupt {
        name: "MRSUBG_BUSY",
        number: 20,
    },
    Interrupt {
        name: "MRSUBG",
        number: 21,
    },
    Interrupt {
        name: "MRSUBG_TX_RX_SEQUENCE",
        number: 22,
    },
    Interrupt {
        name: "MRSUBG_TIMER_CPU_WKUP",
        number: 23,
    },
    Interrupt {
        name: "MRSUBG_WKUP",
        number: 24,
    },
    Interrupt {
        name: "DAC",
        number: 25,
    },
    Interrupt {
        name: "TIM16",
        number: 26,
    },
    Interrupt {
        name: "LCD",
        number: 27,
    },
    Interrupt {
        name: "LCSC",
        number: 28,
    },
    Interrupt {
        name: "LCSC_LC_ACTIVITY",
        number: 29,
    },
];
pub(crate) static DMA_CHANNELS: &[DmaChannel] = &[
    DmaChannel {
        name: "DMA1_CH1",
        dma: "DMA1",
        channel: 0,
        dmamux: Some("DMAMUX1"),
        dmamux_channel: Some(0),
        supports_2d: None,
    },
    DmaChannel {
        name: "DMA1_CH2",
        dma: "DMA1",
        channel: 1,
        dmamux: Some("DMAMUX1"),
        dmamux_channel: Some(1),
        supports_2d: None,
    },
    DmaChannel {
        name: "DMA1_CH3",
        dma: "DMA1",
        channel: 2,
        dmamux: Some("DMAMUX1"),
        dmamux_channel: Some(2),
        supports_2d: None,
    },
    DmaChannel {
        name: "DMA1_CH4",
        dma: "DMA1",
        channel: 3,
        dmamux: Some("DMAMUX1"),
        dmamux_channel: Some(3),
        supports_2d: None,
    },
    DmaChannel {
        name: "DMA1_CH5",
        dma: "DMA1",
        channel: 4,
        dmamux: Some("DMAMUX1"),
        dmamux_channel: Some(4),
        supports_2d: None,
    },
    DmaChannel {
        name: "DMA1_CH6",
        dma: "DMA1",
        channel: 5,
        dmamux: Some("DMAMUX1"),
        dmamux_channel: Some(5),
        supports_2d: None,
    },
    DmaChannel {
        name: "DMA1_CH7",
        dma: "DMA1",
        channel: 6,
        dmamux: Some("DMAMUX1"),
        dmamux_channel: Some(6),
        supports_2d: None,
    },
    DmaChannel {
        name: "DMA1_CH8",
        dma: "DMA1",
        channel: 7,
        dmamux: Some("DMAMUX1"),
        dmamux_channel: Some(7),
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
];
#[path = "../registers/bdma_v1.rs"]
pub mod bdma;
#[path = "../registers/comp_v3.rs"]
pub mod comp;
#[path = "../registers/crc_v3.rs"]
pub mod crc;
#[path = "../registers/dbgmcu_wl3.rs"]
pub mod dbgmcu;
#[path = "../registers/dmamux_v1.rs"]
pub mod dmamux;
#[path = "../registers/flash_wl3.rs"]
pub mod flash;
#[path = "../registers/gpio_v2.rs"]
pub mod gpio;
#[path = "../registers/i2c_v2.rs"]
pub mod i2c;
#[path = "../registers/iwdg_v2.rs"]
pub mod iwdg;
#[path = "../registers/rcc_wl3.rs"]
pub mod rcc;
#[path = "../registers/rng_wb0.rs"]
pub mod rng;
#[path = "../registers/spi_v3_i2s.rs"]
pub mod spi;
#[path = "../registers/timer_v3.rs"]
pub mod timer;
#[path = "../registers/usart_v4.rs"]
pub mod usart;
