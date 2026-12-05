include!("../metadata_0478.rs");
use crate::metadata::PeripheralRccKernelClock::{Clock, Mux};
pub static METADATA: Metadata = Metadata {
    name: "STM32H523VC",
    family: "STM32H5",
    line: "STM32H5x3",
    memory: &[&[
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
            address: 0x8fff000,
            size: 2048,
            settings: Some(FlashSettings {
                erase_size: 0,
                write_size: 16,
                erase_value: 255,
            }),
        },
        MemoryRegion {
            name: "SRAM1",
            kind: MemoryRegionKind::Ram,
            address: 0x20000000,
            size: 131072,
            settings: None,
        },
        MemoryRegion {
            name: "SRAM2",
            kind: MemoryRegionKind::Ram,
            address: 0x20020000,
            size: 81920,
            settings: None,
        },
        MemoryRegion {
            name: "SRAM3",
            kind: MemoryRegionKind::Ram,
            address: 0x20034000,
            size: 65536,
            settings: None,
        },
        MemoryRegion {
            name: "BKPSRAM",
            kind: MemoryRegionKind::Ram,
            address: 0x40036400,
            size: 2048,
            settings: None,
        },
        MemoryRegion {
            name: "FMC_BANK_1",
            kind: MemoryRegionKind::Ram,
            address: 0x60000000,
            size: 268435456,
            settings: None,
        },
        MemoryRegion {
            name: "FMC_BANK_3",
            kind: MemoryRegionKind::Ram,
            address: 0x80000000,
            size: 268435456,
            settings: None,
        },
        MemoryRegion {
            name: "OCTOSPI_BANK_1",
            kind: MemoryRegionKind::Ram,
            address: 0x90000000,
            size: 268435456,
            settings: None,
        },
    ]],
    peripherals: PERIPHERALS,
    nvic_priority_bits: Some(4),
    interrupts: INTERRUPTS,
    dma_channels: DMA_CHANNELS,
    pins: PINS,
    power: Some(Power {
        stopwuck: true,
        modes: &[PowerMode {
            kind: PowerModeKind::Stop,
        }],
    }),
    adc_calibration: Some(AdcCalibration {
        vrefint: Some(VrefCalibration {
            vref_mv: 3300,
            cal_bits: 12,
        }),
        temp: Some(TempCalibration::TwoPoint(TwoPointTempCal {
            vref_mv: 3300,
            cal_bits: 12,
            cal1_temp_c: 30,
            cal2_temp_c: 130,
        })),
    }),
};
