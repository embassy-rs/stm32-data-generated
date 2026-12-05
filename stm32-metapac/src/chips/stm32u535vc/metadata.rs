include!("../metadata_0961.rs");
use crate::metadata::PeripheralRccKernelClock::{Clock, Mux};
pub static METADATA: Metadata = Metadata {
    name: "STM32U535VC",
    family: "STM32U5",
    line: "STM32U5x5",
    memory: &[
        &[
            MemoryRegion {
                name: "BANK_1",
                kind: MemoryRegionKind::Flash,
                address: 0x8000000,
                size: 262144,
                settings: Some(FlashSettings {
                    erase_size: 8192,
                    write_size: 16,
                    erase_value: 255,
                }),
            },
            MemoryRegion {
                name: "OTP",
                kind: MemoryRegionKind::Flash,
                address: 0xbfa0000,
                size: 512,
                settings: Some(FlashSettings {
                    erase_size: 0,
                    write_size: 16,
                    erase_value: 255,
                }),
            },
            MemoryRegion {
                name: "SRAM",
                kind: MemoryRegionKind::Ram,
                address: 0x20000000,
                size: 196608,
                settings: None,
            },
            MemoryRegion {
                name: "SRAM2",
                kind: MemoryRegionKind::Ram,
                address: 0x20030000,
                size: 65536,
                settings: None,
            },
            MemoryRegion {
                name: "SRAM4",
                kind: MemoryRegionKind::Ram,
                address: 0x28000000,
                size: 16384,
                settings: None,
            },
            MemoryRegion {
                name: "BKPSRAM",
                kind: MemoryRegionKind::Ram,
                address: 0x40036400,
                size: 2048,
                settings: None,
            },
        ],
        &[
            MemoryRegion {
                name: "BANK_1",
                kind: MemoryRegionKind::Flash,
                address: 0x8000000,
                size: 131072,
                settings: Some(FlashSettings {
                    erase_size: 8192,
                    write_size: 16,
                    erase_value: 255,
                }),
            },
            MemoryRegion {
                name: "BANK_2",
                kind: MemoryRegionKind::Flash,
                address: 0x8020000,
                size: 131072,
                settings: Some(FlashSettings {
                    erase_size: 8192,
                    write_size: 16,
                    erase_value: 255,
                }),
            },
            MemoryRegion {
                name: "OTP",
                kind: MemoryRegionKind::Flash,
                address: 0xbfa0000,
                size: 512,
                settings: Some(FlashSettings {
                    erase_size: 0,
                    write_size: 16,
                    erase_value: 255,
                }),
            },
            MemoryRegion {
                name: "SRAM",
                kind: MemoryRegionKind::Ram,
                address: 0x20000000,
                size: 196608,
                settings: None,
            },
            MemoryRegion {
                name: "SRAM2",
                kind: MemoryRegionKind::Ram,
                address: 0x20030000,
                size: 65536,
                settings: None,
            },
            MemoryRegion {
                name: "SRAM4",
                kind: MemoryRegionKind::Ram,
                address: 0x28000000,
                size: 16384,
                settings: None,
            },
            MemoryRegion {
                name: "BKPSRAM",
                kind: MemoryRegionKind::Ram,
                address: 0x40036400,
                size: 2048,
                settings: None,
            },
        ],
    ],
    peripherals: PERIPHERALS,
    nvic_priority_bits: Some(4),
    interrupts: INTERRUPTS,
    dma_channels: DMA_CHANNELS,
    pins: PINS,
    power: Some(Power {
        stopwuck: true,
        modes: &[
            PowerMode {
                kind: PowerModeKind::Stop0,
            },
            PowerMode {
                kind: PowerModeKind::Stop1,
            },
            PowerMode {
                kind: PowerModeKind::Stop2,
            },
            PowerMode {
                kind: PowerModeKind::Stop3,
            },
        ],
    }),
    adc_calibration: Some(AdcCalibration {
        vrefint: Some(VrefCalibration {
            vref_mv: 3000,
            cal_bits: 14,
        }),
        temp: Some(TempCalibration::TwoPoint(TwoPointTempCal {
            vref_mv: 3000,
            cal_bits: 14,
            cal1_temp_c: 30,
            cal2_temp_c: 130,
        })),
    }),
};
