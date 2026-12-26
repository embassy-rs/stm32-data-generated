include!("../metadata_1050.rs");
use crate::metadata::PeripheralRccKernelClock::{Clock, Mux};
pub static METADATA: Metadata = Metadata {
    name: "STM32WL3RKB",
    family: "STM32WL3",
    line: "STM32WL3R",
    memory: &[&[
        MemoryRegion {
            name: "OTP",
            kind: MemoryRegionKind::Flash,
            address: 0x10001800,
            size: 1024,
            settings: Some(FlashSettings {
                erase_size: 0,
                write_size: 4,
                erase_value: 255,
            }),
        },
        MemoryRegion {
            name: "BANK_1",
            kind: MemoryRegionKind::Flash,
            address: 0x10040000,
            size: 131072,
            settings: Some(FlashSettings {
                erase_size: 2048,
                write_size: 4,
                erase_value: 255,
            }),
        },
        MemoryRegion {
            name: "SRAM0",
            kind: MemoryRegionKind::Ram,
            address: 0x20000030,
            size: 16336,
            settings: None,
        },
    ]],
    peripherals: PERIPHERALS,
    nvic_priority_bits: Some(2),
    interrupts: INTERRUPTS,
    dma_channels: DMA_CHANNELS,
    pins: PINS,
    power: Some(Power {
        modes: &[PowerMode::Sleep, PowerMode::Deepstop, PowerMode::UltraDeepstop],
    }),
    adc_calibration: None,
};
