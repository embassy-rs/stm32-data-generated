#[derive(Copy, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Interrupt {
    #[doc = "0 - FLASH"]
    FLASH = 0,
    #[doc = "1 - RCC"]
    RCC = 1,
    #[doc = "2 - PVD"]
    PVD = 2,
    #[doc = "3 - I2C1"]
    I2C1 = 3,
    #[doc = "4 - I2C2"]
    I2C2 = 4,
    #[doc = "5 - SPI1"]
    SPI1 = 5,
    #[doc = "7 - SPI3"]
    SPI3 = 7,
    #[doc = "8 - USART1"]
    USART1 = 8,
    #[doc = "9 - LPUART1"]
    LPUART1 = 9,
    #[doc = "10 - TIM2"]
    TIM2 = 10,
    #[doc = "11 - RTC"]
    RTC = 11,
    #[doc = "12 - ADC"]
    ADC = 12,
    #[doc = "13 - AES"]
    AES = 13,
    #[doc = "15 - GPIOA"]
    GPIOA = 15,
    #[doc = "16 - GPIOB"]
    GPIOB = 16,
    #[doc = "17 - DMA"]
    DMA = 17,
    #[doc = "18 - LPAWUR"]
    LPAWUR = 18,
    #[doc = "19 - COMP1"]
    COMP1 = 19,
    #[doc = "20 - MRSUBG_BUSY"]
    MRSUBG_BUSY = 20,
    #[doc = "21 - MRSUBG"]
    MRSUBG = 21,
    #[doc = "22 - MRSUBG_TX_RX_SEQUENCE"]
    MRSUBG_TX_RX_SEQUENCE = 22,
    #[doc = "23 - MRSUBG_TIMER_CPU_WKUP"]
    MRSUBG_TIMER_CPU_WKUP = 23,
    #[doc = "24 - MRSUBG_WKUP"]
    MRSUBG_WKUP = 24,
    #[doc = "25 - DAC"]
    DAC = 25,
    #[doc = "26 - TIM16"]
    TIM16 = 26,
    #[doc = "27 - LCD"]
    LCD = 27,
    #[doc = "28 - LCSC"]
    LCSC = 28,
    #[doc = "29 - LCSC_LC_ACTIVITY"]
    LCSC_LC_ACTIVITY = 29,
}
unsafe impl cortex_m::interrupt::InterruptNumber for Interrupt {
    #[inline(always)]
    fn number(self) -> u16 {
        self as u16
    }
}
#[cfg(feature = "rt")]
mod _vectors {
    unsafe extern "C" {
        fn FLASH();
        fn RCC();
        fn PVD();
        fn I2C1();
        fn I2C2();
        fn SPI1();
        fn SPI3();
        fn USART1();
        fn LPUART1();
        fn TIM2();
        fn RTC();
        fn ADC();
        fn AES();
        fn GPIOA();
        fn GPIOB();
        fn DMA();
        fn LPAWUR();
        fn COMP1();
        fn MRSUBG_BUSY();
        fn MRSUBG();
        fn MRSUBG_TX_RX_SEQUENCE();
        fn MRSUBG_TIMER_CPU_WKUP();
        fn MRSUBG_WKUP();
        fn DAC();
        fn TIM16();
        fn LCD();
        fn LCSC();
        fn LCSC_LC_ACTIVITY();
    }
    pub union Vector {
        _handler: unsafe extern "C" fn(),
        _reserved: u32,
    }
    #[unsafe(link_section = ".vector_table.interrupts")]
    #[unsafe(no_mangle)]
    pub static __INTERRUPTS: [Vector; 30] = [
        Vector { _handler: FLASH },
        Vector { _handler: RCC },
        Vector { _handler: PVD },
        Vector { _handler: I2C1 },
        Vector { _handler: I2C2 },
        Vector { _handler: SPI1 },
        Vector { _reserved: 0 },
        Vector { _handler: SPI3 },
        Vector { _handler: USART1 },
        Vector { _handler: LPUART1 },
        Vector { _handler: TIM2 },
        Vector { _handler: RTC },
        Vector { _handler: ADC },
        Vector { _handler: AES },
        Vector { _reserved: 0 },
        Vector { _handler: GPIOA },
        Vector { _handler: GPIOB },
        Vector { _handler: DMA },
        Vector { _handler: LPAWUR },
        Vector { _handler: COMP1 },
        Vector { _handler: MRSUBG_BUSY },
        Vector { _handler: MRSUBG },
        Vector {
            _handler: MRSUBG_TX_RX_SEQUENCE,
        },
        Vector {
            _handler: MRSUBG_TIMER_CPU_WKUP,
        },
        Vector { _handler: MRSUBG_WKUP },
        Vector { _handler: DAC },
        Vector { _handler: TIM16 },
        Vector { _handler: LCD },
        Vector { _handler: LCSC },
        Vector {
            _handler: LCSC_LC_ACTIVITY,
        },
    ];
}
pub const SYSCFG: *mut () = 0x4000_0000usize as _;
pub const FLASH: flash::Flash = unsafe { flash::Flash::from_ptr(0x4000_1000usize as _) };
pub const TIM2: timer::TimGp16 = unsafe { timer::TimGp16::from_ptr(0x4000_2000usize as _) };
pub const IWDG: iwdg::Iwdg = unsafe { iwdg::Iwdg::from_ptr(0x4000_3000usize as _) };
pub const RTC: *mut () = 0x4000_4000usize as _;
pub const TIM16: timer::Tim1chCmp = unsafe { timer::Tim1chCmp::from_ptr(0x4000_5000usize as _) };
pub const DAC1: *mut () = 0x4000_6000usize as _;
pub const LCD: *mut () = 0x4000_7000usize as _;
pub const DBGMCU: dbgmcu::Dbgmcu = unsafe { dbgmcu::Dbgmcu::from_ptr(0x4000_8000usize as _) };
pub const COMP1: comp::Comp = unsafe { comp::Comp::from_ptr(0x4000_9000usize as _) };
pub const LCSC: *mut () = 0x4000_a000usize as _;
pub const I2C1: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4100_0000usize as _) };
pub const I2C2: i2c::I2c = unsafe { i2c::I2c::from_ptr(0x4100_1000usize as _) };
pub const SPI1: spi::Spi = unsafe { spi::Spi::from_ptr(0x4100_2000usize as _) };
pub const USART1: usart::Usart = unsafe { usart::Usart::from_ptr(0x4100_4000usize as _) };
pub const LPUART1: usart::Lpuart = unsafe { usart::Lpuart::from_ptr(0x4100_5000usize as _) };
pub const ADC1: *mut () = 0x4100_6000usize as _;
pub const SPI3: spi::Spi = unsafe { spi::Spi::from_ptr(0x4100_7000usize as _) };
pub const GPIOA: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0x4800_0000usize as _) };
pub const GPIOB: gpio::Gpio = unsafe { gpio::Gpio::from_ptr(0x4810_0000usize as _) };
pub const CRC: crc::Crc = unsafe { crc::Crc::from_ptr(0x4820_0000usize as _) };
pub const RCC: rcc::Rcc = unsafe { rcc::Rcc::from_ptr(0x4840_0000usize as _) };
pub const PWR: *mut () = 0x4850_0000usize as _;
pub const RNG: rng::Rng = unsafe { rng::Rng::from_ptr(0x4860_0000usize as _) };
pub const DMA1: bdma::Dma = unsafe { bdma::Dma::from_ptr(0x4870_0000usize as _) };
pub const DMAMUX1: dmamux::Dmamux = unsafe { dmamux::Dmamux::from_ptr(0x4880_0000usize as _) };
pub const AES: aes::Aes = unsafe { aes::Aes::from_ptr(0x4890_0000usize as _) };
pub const LPAWUR: *mut () = 0x4900_1000usize as _;
#[doc = r" Number available in the NVIC for configuring priority"]
#[cfg(feature = "rt")]
pub const NVIC_PRIO_BITS: u8 = 2;
#[cfg(feature = "rt")]
pub use Interrupt as interrupt;
#[cfg(feature = "rt")]
pub use cortex_m_rt::interrupt;
#[path = "../../peripherals/aes_v2.rs"]
pub mod aes;
#[path = "../../peripherals/bdma_v1.rs"]
pub mod bdma;
#[path = "../../peripherals/comp_v3.rs"]
pub mod comp;
#[path = "../../peripherals/crc_v3.rs"]
pub mod crc;
#[path = "../../peripherals/dbgmcu_wl3.rs"]
pub mod dbgmcu;
#[path = "../../peripherals/dmamux_v1.rs"]
pub mod dmamux;
#[path = "../../peripherals/flash_wl3.rs"]
pub mod flash;
#[path = "../../peripherals/gpio_v2.rs"]
pub mod gpio;
#[path = "../../peripherals/i2c_v2.rs"]
pub mod i2c;
#[path = "../../peripherals/iwdg_v2.rs"]
pub mod iwdg;
#[path = "../../peripherals/rcc_wl3.rs"]
pub mod rcc;
#[path = "../../peripherals/rng_wb0.rs"]
pub mod rng;
#[path = "../../peripherals/spi_v3_i2s.rs"]
pub mod spi;
#[path = "../../peripherals/timer_v3.rs"]
pub mod timer;
#[path = "../../peripherals/usart_v4.rs"]
pub mod usart;
