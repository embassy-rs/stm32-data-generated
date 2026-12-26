# stm32-data generated output

This repo contains generated output for [`stm32-data`](https://github.com/embassy-rs/stm32-data). It is updated for every push to the `main` branch. See the `stm32-data` README for more details.

## STM32 Peripheral Support Matrix

The following table shows which STM32 peripheral versions are supported across different families:

## Peripheral support by family

| Peripheral | C0 | C5 | F0 | F1 | F2 | F3 | F4 | F7 | G0 | G4 | G5 | H5 | H7 | H7P | L0 | L1 | L4 | L4+ | L5 | MP1 | N6 | U0 | U3 | U5 | WB | WB0 | WBA | WL | WL3 |
|------------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|--------|
| [ADC](#adc) | v2_g0, ❌ | v3_c5 | v2_f0, ❌ | v1_f1, ❌ | v1_f4 | v1_f1, v3_f3, ❌ | v1_f4 | v1_f4 | v2_g0, ❌ | v3_g4 | v3_g5 | v3_g4 | v3_g4, v3_h7 | ❌ | v2_l0, ❌ | v1_l1, ❌ | v3_l4 | v3_l4 | v3_l4 | ❌ | v3_n6 | v2_g0, ❌ | v3_u3 | v3_u5, ❌ | v2_wb1, v3_l4, ❌ | wb0, wb07 | v2_wba, ❌ | v2_g0, ❌ | ❌ |
| [ADCCOMMON](#adccommon) | | v4 | | | v2 | v3 | v2 | v2 | | v3 | v4 | v3 | v3, v4 | v4 | | | v3 | v3 | v3 | | v4 | | v4 | v4 | v3 | | | | |
| [ADF](#adf) | | | | | | | | | | | | v1 | v1 | ❌ | | | | | | | v1 | | v1 | v1 | | | | | |
| [AES](#aes) | | v3b | | | | | f7 | f7 | v2 | v2 | v3b | v3b | | | v1 | v1 | f7 | v2 | v2 | | | v2 | v3b | v3a | v2 | | v3b | v2 | ❌ |
| [AFIO](#afio) | | | | f1 | | | | | | | | | | | | | | | | | | | | | | | | | |
| [BDMA](#bdma) | v1 | | v1, v2 | v1 | | v1 | | | v1 | v1 | | | v1 | | v2 | v1 | v2 | v1 | v1 | | | v1 | | | v1 | v1 | | v1 | v1 |
| [BKP](#bkp) | | | | v1 | | | | | | | | | | | | | | | | | | | | | | | | | |
| [BSEC](#bsec) | | | | | | | | | | | | | | | | | | | | ❌ | v2 | | | | | | | | |
| [CACHEAXI](#cacheaxi) | | | | | | | | | | | | | | | | | | | | | n6 | | | | | | | | |
| [CAN](#can) | fdcan_v1 | fdcan_v1 | bxcan | bxcan | bxcan | bxcan | bxcan | bxcan | fdcan_v1 | fdcan_v1 | fdcan_v1 | fdcan_v1 | fdcan_v1, fdcan_v2 | | | | bxcan | bxcan | fdcan_v1 | fdcan_v2 | fdcan_v2 | | fdcan_v1 | fdcan_v1 | | | | | |
| [CCB](#ccb) | | v1 | | | | | | | | | v1 | v1 | | | | | | | | | | | v1 | | | | | | |
| [CEC](#cec) | | | v2 | v1 | | v2 | v2 | v2 | v2 | | | v2 | v2 | | | | | | | v2 | | | | | | | | | |
| [COMP](#comp) | | c5 | f3_v1 | | | f3_v1, f3_v2 | | | v1 | v2 | g5 | c5, h5 | h7_a, h7_b | ❌ | l0 | l1 | v3 | v3 | v3 | | | u0 | u3 | u5 | v3 | | u5 | v3 | v3 |
| [CORDIC](#cordic) | | v1 | | | | | | | | v1 | v1 | v1 | v1 | v1 | | | | | | | | | | v1 | | | | | |
| [CRC](#crc) | v3 | v3_h5_ef | v2, v3 | v1 | v1 | v3 | v1 | v3 | v3 | v3 | v3_h5_ef | v3, v3_h5_ef | v3 | v3_h5_ef | v3 | v1 | v3 | v3 | v3 | ❌ | v3_h5_ef | v3_h5_ef | v3_h5_ef | v3 | v3 | v3 | v3, v3_h5_ef | v3 | v3 |
| [CRS](#crs) | v1 | v1 | v1 | | | | | | v1 | v1 | v1 | v1 | v1 | v1 | v1 | | v1 | v1 | v1 | | | v1 | v1 | v1 | v1 | | | | |
| [CRYP](#cryp) | | | | | v1 | | v1, v2 | v2 | | | | | v3, v4 | | | | | | | v3 | v4 | | | | | | | | |
| [CSI](#csi) | | | | | | | | | | | | | | | | | | | | | v1 | | | | | | | | |
| [DAC](#dac) | | v8 | v2 | v1, v2 | v2 | v2, v2_f334 | v2 | v2 | v4 | v7 | g5 | v6 | v4 | ❌ | v2 | v2 | v3 | v5 | v5 | ❌ | | v4 | v6 | v6 | | | | v4 | ❌ |
| [DBGMCU](#dbgmcu) | g0 | c5 | f0 | f1 | f4 | f3 | f4 | f7 | g0 | g4 | g5 | h5 | h7, h7rm0399, h7rs | h7rs | l0 | l1 | l4 | l4 | l5 | ❌ | n6 | u0 | u3 | u5 | wb | | wba, wba2 | wb | wl3 |
| [DCACHE](#dcache) | | | | | | | | | | | v1 | v1 | | | | | | | | | | | | v1 | | | | | |
| [DCMI](#dcmi) | | | | | v1 | | v1, v2 | v2 | | | | v2 | v2 | | | | v2 | v2 | | v2 | v2 | | | v2 | | | | | |
| [DCMIPP](#dcmipp) | | | | | | | | | | | | | ❌ | | | | | | | | v2 | | | | | | | | |
| [DESIG](#desig) | | | | | | | | | | | | | | | | | | | | | | | | | | | wba | | |
| [DFSDM](#dfsdm) | | | | | | | v1 | v1 | | | | | v1 | | | | v1 | v1 | v1 | v1 | | | | | | | | | |
| [DLYB](#dlyb) | | | | | | | | | | | | v1 | v1 | | | | | | | | | | v1 | v1 | | | | | |
| [DLYBSD](#dlybsd) | | | | | | | | | | | | | | | | | | | | | v1 | | | | | | | | |
| [DMA](#dma) | | | | | v2 | | v2 | v2 | | | | | v1 | | | | | | | v1 | | | | | | | | | |
| [DMA2D](#dma2d) | | | | | | | v1 | v1 | | | | v3 | v2 | | | | v1 | v2 | | | v2 | | | v2 | | | | | |
| [DMAMUX](#dmamux) | v1 | | | | | | | | v1 | v1 | | | v1 | | | | | v1 | v1 | v1 | | v1 | | | v1 | v1 | | v1 | v1 |
| [DSIHOST](#dsihost) | | | | | | | v1 | v1 | | | | | v1 | | | | | v1 | | v2 | | | | u5 | | | | | |
| [DTS](#dts) | | | | | | | | | | | v1 | v1 | v1 | v1 | | | | | | v1 | ❌ | | | | | | | | |
| [ETH](#eth) | | v2b | | v1a | v1b | | v1b | v1c | | | | v2, v2b | v2 | | | | | | | | v2a | | | | | | | | |
| [EXTI](#exti) | c0 | h50 | v1 | v1 | v1 | v1 | v1 | v1 | g0 | v1 | u5 | h5, h50 | h7, h7rm0399 | h7 | v1 | v1 | v1 | v1 | u5 | mp1 | h5 | u0 | u3 | u5 | w | | u3 | w, wle | |
| [FDCAN](#fdcan) | | | | | | | | | | | | | | ❌ | | | | | | | | | | | | | | | |
| [FDCANRAM](#fdcanram) | v1 | v1 | | | | | | | v1 | v1 | v1 | v1 | v1, v2 | v1 | | | | | v1 | v1 | v2 | | v1 | v1 | | | | | |
| [FLASH](#flash) | v4_c0 | v5_c5 | v1_f0 | v1_f1, v1_f1xl | v2_f2 | v1_f3 | v2_f4 | v2_f7 | v4_g0x0, v4_g0x1 | v4_g4c2, v4_g4c3, v4_g4c4 | v5_g5 | v5_h5, v5_h50, v5_h5_ef | v5_h7, v5_h7ab, v5_h7rs | v5_h7p | v3_l0 | v3_l1 | v4_l4 | v4_l4p | v4_l5 | | | v4_u0 | v4_u3 | v4_u5 | v4_wb | wb0 | v4_wba | v4_wl | wl3 |
| [FMAC](#fmac) | | | | | | | | | | v1 | v1 | v1 | v1 | ❌ | | | | | | | | | | v1 | | | | | |
| [FMC](#fmc) | | | | | | | v1x3, v2x1 | v2x1 | | | | v4 | v3x1 | v3x1 | | | | | | mp1 | n6 | | | | | | | | |
| [FMPI2C](#fmpi2c) | | | | | | | v2 | | | | | | | | | | | | | | | | | | | | | | |
| [FSMC](#fsmc) | | | | v1x0, v1x3 | v1x3 | v2x3 | v1x3, v3x0 | | | v4x1 | | | | | | v1x0 | v3x1 | v3x2, v4x1 | v4x1 | | | | | v5x1 | | | | | |
| [GFXMMU](#gfxmmu) | | | | | | | | | | | | | n6, v2 | | | | | v1 | | | n6 | | | v2 | | | | | |
| [GFXTIM](#gfxtim) | | | | | | | | | | | | v1 | v1 | | | | | | | | v1 | | | v1 | | | | | |
| [GPDMA](#gpdma) | | | | | | | | | | | v1 | v1 | v1 | v1 | | | | | | | v1 | | v1 | v1 | | | v1 | | |
| [GPIO](#gpio) | v2 | v2 | v2 | v1 | v2 | v2 | v2 | v2 | v2 | v2 | v2 | v2 | v2 | v2 | v2 | v2 | v2, v2_l478 | v2 | v2 | v2 | v2 | v2 | v2 | v2 | v2 | v2 | v2 | v2 | v2 |
| [GPU](#gpu) | | | | | | | | | | | | | | | | | | | | ❌ | | | | | | | | | |
| [GPU2D](#gpu2d) | | | | | | | | | | | | | v1 | | | | | | | | v1 | | | v1 | | | | | |
| [GTZC](#gtzc) | | | | | | | | | | | v1 | h503, v1 | | | | | | | l5 | | | | u3 | u5 | | | wba | ❌ | |
| [HASH](#hash) | | v3, v4 | | | v1 | | v1, v2 | v2 | | | v3 | v3, v4 | v2, v3 | v3 | | | v2 | v2 | v2 | ❌ | v3 | | v3 | v4 | | | v4 | | |
| [HDP](#hdp) | | | | | | | | | | | | | | | | | | | | ❌ | | | | | | | | | |
| [HRTIM](#hrtim) | | | | | | v1 | | | | v2 | g5 | | v1 | g5 | | | | | | | | | | | | | | | |
| [HSEM](#hsem) | | | | | | | | | | | | | v1, v2, v4 | | | | | | | ❌ | | | | | v1 | | wba | v3, v4 | |
| [HSP](#hsp) | | | | | | | | | | | | | | ❌ | | | | | | | | | v1 | | | | | | |
| [HSPI](#hspi) | | | | | | | | | | | | | | | | | | | | | | | | v1 | | | | | |
| [I](#i) | | | | ❌ | ❌ | | | ❌ | | | | | | | | | | | | | | | | | | | | | |
| [I2C](#i2c) | v2 | v3 | v2 | v1 | v1 | v2 | v1 | v2 | v2 | v2 | v3 | v3 | v2, v3 | v3 | v2 | v1 | v2 | v2 | v2 | ❌ | v3 | v3 | v3 | v3 | v2 | v2 | v3 | v2 | v2 |
| [I3C](#i3c) | | v1 | | | | | | | | | v1 | v1 | v1 | ❌ | | | | | | | v1 | | v1 | | | | | | |
| [ICACHE](#icache) | | v1_4crr, v1_4crr_nomstsel | | | | | | | | | v1_4crr | v1_0crr, v1_4crr | | | | | | | v1_4crr | | v1_0crr | | v1_4crr | v1_4crr | | | v1_4crr | | |
| [IPCC](#ipcc) | | | | | | | | | | | | | | | | | | | | ❌ | | | | | v1 | | | v1 | |
| [IWDG](#iwdg) | v2 | c5 | v2 | v1 | v1 | v2 | v1 | v2 | v2 | v2 | c5 | v3 | v2, v3 | v3 | v2 | v1 | v2 | v2 | v2 | v3 | c5 | v3 | v3 | v3 | v2 | v2 | v3, wba2 | v2 | v2 |
| [JPEG](#jpeg) | | | | | | | | v1 | | | | v1 | v1 | | | | | | | | v1 | | | v1 | | | | | |
| [LCD](#lcd) | | | | | | | | | | | | | | | v1 | v1 | v2 | | | | | v2 | v2 | | v2 | | | | ❌ |
| [LCSC](#lcsc) | | | | | | | | | | | | | | | | | | | | | | | | | | | | | ❌ |
| [LPAWUR](#lpawur) | | | | | | | | | | | | | | | | | | | | | | | | | | | | | ❌ |
| [LPDMA](#lpdma) | | v1 | | | | | | | | | | | | | | | | | | | | | | v1 | | | v1 | | |
| [LPGPIO](#lpgpio) | | | | | | | | | | | | | | | | | | | | | | | | v1 | | | | | |
| [LPTIM](#lptim) | | v2a | | | | | v1a | v1a | v1b | v1b_g4 | v2a | v2a | v1b_h7, v2a | v2a | v1 | | v1a, v1c | v1b, v1c | v1c | ❌ | v2a | v2b | v2a | v2a | v1b | | v2a | v1c | |
| [LPUART](#lpuart) | | | | | | | | | | | | | | ❌ | | | | | | | | | | | | | | | |
| [LTDC](#ltdc) | | | | | | | v1 | v1 | | | | v1 | v1 | | | | | v1 | | ❌ | v1_3 | | | v1 | | | | | |
| [MCE](#mce) | | | | | | | | | | | | | ❌ | | | | | | | | n6 | | | | | | | | |
| [MDF](#mdf) | | | | | | | | | | | | u5 | | | | | | | | | u5 | | | u5 | | | | | |
| [MDIOS](#mdios) | | | | | | | | v1 | | | | | v1 | | | | | | | | v1 | | | | | | | | |
| [MDMA](#mdma) | | | | | | | | | | | | | v1 | | | | | | | ❌ | | | | | | | | | |
| [NPU](#npu) | | | | | | | | | | | | | | ❌ | | | | | | | v1 | | | | | | | | |
| [OCTOSPI](#octospi) | | v2 | | | | | | | | | v2 | v2 | v1 | | | | | v1 | v2 | | | | v2 | v1 | | | v2 | | |
| [OCTOSPIM](#octospim) | | | | | | | | | | | | v2 | v1 | | | | | v1 | | | | | | v1 | | | | | |
| [OPAMP](#opamp) | | c5 | | | | v2 | | | | v5 | c5 | v4 | v4 | | | ❌ | v3 | v3 | v3 | | | v3 | v3 | v3 | | | | | |
| [OTFDEC](#otfdec) | | | | | | | | | | | v1 | v1 | h7 | | | | | | v1 | | | | | v1 | | | v1 | | |
| [OTG](#otg) | | | | v1 | v1 | | v1 | v1 | | | | v1 | v1 | | | | v1 | v1 | | | v1 | | | v1 | | | v1 | | |
| [PKA](#pka) | | c5 | | | | | | | | | c5 | c5, v1a | v1a | | | | | v1c | v1c | | v1a | | c5, v1b | v1b | v1c | wb07, wb09 | v1a | v1c | |
| [PLAY](#play) | | | | | | | | | | | v1 | v1 | | | | | | | | | | | | | | | | | |
| [POSENC](#posenc) | | | | | | | | | | | v1 | | | | | | | | | | | | | | | | | | |
| [PSSI](#pssi) | | | | | | | | | | | | v1 | v1, v2 | | | | | v1 | | | v2 | | | v1 | | | | | |
| [PWR](#pwr) | c0 | c5 | f0, f0x0 | f1 | f2 | f3 | f4, f405 | f7 | g0 | g4 | g5 | h5, h50, h5_23, h5_ef | h7rm0399, h7rm0433, h7rm0455, h7rm0468, h7rs | h7p | l0 | l1 | l4 | l4 | l5 | ❌ | n6 | u0 | u3 | u5 | wb, wb55 | wb07, wb09 | wba | wl5 | ❌ |
| [QUADSPI](#quadspi) | | | | | | | v1 | v1 | | v1 | | | v1 | | | | v1 | | | v1 | | | | | v1 | | | | |
| [RADIO](#radio) | | | | | | | | | | | | | | | | | | | | | | | | | | v1 | | | |
| [RAMCFG](#ramcfg) | | c5, ❌ | | | | | | | | | g5, ❌ | h5, h5_ef | | | | | | | | | n6 | | u3 | u5 | | | wba | | |
| [RAMECC](#ramecc) | | | | | | | | | | | | | ❌ | ❌ | | | | | | | | | | | | | | | |
| [RCC](#rcc) | c0, c0v2 | c5 | f0v1, f0v2, f0v3, f0v4, f0v4_f04, f0v4_f07 | f1, f100, f1cl | f2 | f37, f3v1, f3v2, f3v3 | f410, f4_f407, f4_f413, f4_f429, f4_f446 | f7 | g0x0, g0x1 | g4 | g5 | h5, h50, h54, h5_ef | h7, h7ab, h7rm0433, h7rm0468, h7rs | h7p | l0, l0_v2 | l1 | l4, l4rm0394 | l4plus | l5 | mp1 | n6 | u0 | u3 | u5 | wb, wb1 | wb0, wb07 | wba, wba2 | wl5, wle | wl3 |
| [RIFSC](#rifsc) | | | | | | | | | | | | | | | | | | | | | n6 | | | | | | | | |
| [RISAF](#risaf) | | | | | | | | | | | | | | | | | | | | | n6 | | | | | | | | |
| [RNG](#rng) | | v4 | | | v1 | | v1 | v1 | v1 | v1 | v4 | v3, v4 | v1, v2, v3 | v4 | v1 | | v1 | v1, v2 | v2 | v1 | v3 | v3 | v4 | v3 | v1 | wb0 | v3, v4, wba6 | v2 | wb0 |
| [RRM](#rrm) | | | | | | | | | | | | | | | | | | | | | | | | | | v1 | | | |
| [RTC](#rtc) | v3_c0 | v3_c5 | v2_f0, v2_f0_nowut, v2_f0_x0, v2_f0_x0_nowut | v1 | v2_f2 | v2_f3 | v2_f4 | v2_f7 | v3_g0 | v3_g0 | v3_u3 | v3_h5, v3_h503 | v2_h7, v3_h7ab, v3_h7rs | ❌ | v2_l0 | v2_l1, v2_l1_cat1 | v2_l4, v3_l4 | v2_l4, v3_base | v3_l5 | ❌ | v3_u5 | v3_u0 | v3_u3 | v3_u5 | v2_wb | v2_wb0 | v3_wba | v3_base | ❌ |
| [SAES](#saes) | | v1a | | | | | | | | | v1a | v1a | n6 | | | | | | | | n6 | | v1a | v1b | | | v1a | | |
| [SAI](#sai) | | | | | | | v2 | v2 | | v4_2pdm | | v4_2pdm | v4_2pdm | | | | v2 | v4_2pdm | v4_2pdm | ❌ | v4_2pdm | | v4_2pdm | v4_2pdm | v4_2pdm | | v4_2pdm | | |
| [SDADC](#sdadc) | | | | | | v1 | | | | | | | | | | | | | | | | | | | | | | | |
| [SDMMC](#sdmmc) | | | | v1 | v1 | | v1 | v1 | | | | v3_u5 | v2, v3_u5 | ❌ | | v1 | v1 | v2 | v2 | ❌ | v3 | | v3_u5 | v3_u5 | | | | | |
| [SPDIFRX](#spdifrx) | | | | | | | v1 | v1 | | | | | h7 | | | | | | | ❌ | h7 | | | | | | | | |
| [SPI](#spi) | v3_i2s | v5_i2s | v3, v3_i2s | v1, v1_i2s | v2_i2s | v3, v3_i2s | v2_i2s | v3_i2s | v3_i2s | v3_i2s | v5_i2s | v5_i2s | v4_i2s, v5_i2s | v5_i2s | v2, v2_i2s | v2, v2_i2s | v3 | v3 | v3 | ❌ | v5_i2s | v3 | v6 | v6 | v3 | v3_i2s | v6 | v3_i2s | v3_i2s |
| [SWPMI](#swpmi) | | | | | | | | | | | | | ❌ | | | | ❌ | | | | | | | | | | | | |
| [SYSCFG](#syscfg) | c0 | c5 | f0 | | f2 | f3 | f4 | f7 | g0 | g4 | g5 | h5, h50, h5_ef | h7, h7od, h7rs | h7p | l0 | l1 | l4 | l4 | l5 | ❌ | n6 | u0 | u3 | u5 | wb | wb0 | wba | wl5, wle | ❌ |
| [TAMP](#tamp) | | c5 | | | | | | | g0 | g4 | g5 | h5 | ❌ | ❌ | | | | | l5 | ❌ | n6 | ❌ | u3 | u5 | | | wba | wl | |
| [TIM](#tim) | | | | | | | | | | | | | | | | | | | | ❌ | | | | | | | | | |
| [TIMER](#timer) | v3 | v2 | v1 | v1 | v1 | v1 | v1 | v1 | v3 | v2 | v2 | v2 | v2, v3 | v2 | v1 | v1 | v1 | v1 | v1 | | v2 | v3 | v2 | v2 | v3 | v3 | v2 | v3 | v3 |
| [TRNG](#trng) | | | | | | | | | | | | | | | | | | | | | | | | | | v1 | | | |
| [TSC](#tsc) | | | v3 | | | v1, v3 | | | | | | | | | v3 | | v2, v3 | v3 | v3 | | | v1, v2 | v2, v3 | v3 | v2 | | v1, v3 | | |
| [TSCAL](#tscal) | v1 | v1 | v1 | | | v1 | v1 | v1 | v1 | v1 | v1 | v1 | v1 | | v1 | v1 | v1 | v1 | v1 | | | v1 | v1 | v1 | v1 | | v1 | v1 | |
| [UCPD](#ucpd) | | | | | | | | | v1 | v1 | h5 | h5 | h5 | h5 | | | | | v1 | | v1 | | | h5 | | | | | |
| [UID](#uid) | v1 | v1 | v1 | v1 | v1 | v1 | v1 | v1 | v1 | v1 | v1 | v1 | v1 | v1 | l0 | l0 | v1 | v1 | v1 | v1 | v1 | v1 | v1 | v1 | v1 | | v1 | v1 | |
| [USART](#usart) | v4 | v4 | v3 | v1, v2 | v2 | v3 | v2 | v3 | v4 | v4 | v4 | v4 | v4 | ❌ | v3 | v2 | v3 | v4 | v4 | ❌ | v4 | v4 | v4 | v4 | v4 | v4 | v4 | v4 | v4 |
| [USB](#usb) | v4 | v4 | v3 | v1 | | v1, v2 | | | v4 | v3 | v4 | v4 | | | v3 | v1 | v3 | | v3 | ❌ | | v4 | v4 | v4 | v3 | | v4 | | |
| [USBPHYC](#usbphyc) | | | | | | | | | | | | | | | | | | | | | n6 | | | | | | | | |
| [USBRAM](#usbram) | 32_2048 | 32_2048 | 16x2_1024 | 16x1_512 | | 16x1_512, 16x2_1024 | | | 32_2048 | 16x2_1024 | 32_2048 | 32_2048 | | | 16x2_1024 | 16x1_512 | 16x2_1024 | | 16x2_1024 | | | 32_1024 | 32_2048 | 32_2048 | 16x2_1024 | | 32_2048 | | |
| [VENC](#venc) | | | | | | | | | | | | | | | | | | | | | v1 | | | | | | | | |
| [VREFBUF](#vrefbuf) | | | | | | | | | v1 | v2b | v2a2 | v2a2 | v2a2, v2a3 | v2a1 | | | v1 | v1 | v1 | v2a3 | v2a4 | v1 | v2a1 | v2a1 | v1 | | v2a1 | v1 | |
| [VREFINTCAL](#vrefintcal) | v1 | v1 | v1 | | | v1 | v1 | v1 | v1 | v1 | v1 | v1 | v1 | | v1 | v1 | v1 | v1 | v1 | | v1 | v1 | v1 | v1 | v1 | | v1 | v1 | |
| [WWDG](#wwdg) | v2 | v2 | v1 | v1 | v1 | v1 | v1 | v1 | v2 | v2 | v2 | v2 | v2 | v2 | v1 | v1 | v1 | v1 | v2 | v2 | v2 | v2 | v2 | v2 | v2 | | v2 | v2 | |
| [XSPI](#xspi) | | | | | | | | | | | | | v1 | ❌ | | | | | | | v1 | | | | | | | | |
| [XSPIM](#xspim) | | | | | | | | | | | | | v1 | | | | | | | | v1 | | | | | | | | |

## Detailed peripheral information

### ADC

**Versions by family:**

- **v1_f1**: STM32F1, STM32F3
- **v1_f4**: STM32F2, STM32F4, STM32F7
- **v1_l1**: STM32L1
- **v2_f0**: STM32F0
- **v2_g0**: STM32C0, STM32G0, STM32U0, STM32WL
- **v2_l0**: STM32L0
- **v2_wb1**: STM32WB
- **v2_wba**: STM32WBA
- **v3_c5**: STM32C5
- **v3_f3**: STM32F3
- **v3_g4**: STM32G4, STM32H5, STM32H7
- **v3_g5**: STM32G5
- **v3_h7**: STM32H7
- **v3_l4**: STM32L4, STM32L4+, STM32L5, STM32WB
- **v3_n6**: STM32N6
- **v3_u3**: STM32U3
- **v3_u5**: STM32U5
- **wb0**: STM32WB0
- **wb07**: STM32WB0
- **❌ Unsupported**: STM32C0, STM32F0, STM32F1, STM32F3, STM32G0, STM32H7P, STM32L0, STM32L1, STM32MP1, STM32U0, STM32U5, STM32WB, STM32WBA, STM32WL, STM32WL3

### ADCCOMMON

**Versions by family:**

- **v2**: STM32F2, STM32F4, STM32F7
- **v3**: STM32F3, STM32G4, STM32H5, STM32H7, STM32L4, STM32L4+, STM32L5, STM32WB
- **v4**: STM32C5, STM32G5, STM32H7, STM32H7P, STM32N6, STM32U3, STM32U5

### ADF

**Versions by family:**

- **v1**: STM32H5, STM32H7, STM32N6, STM32U3, STM32U5
- **❌ Unsupported**: STM32H7P

### AES

**Versions by family:**

- **f7**: STM32F4, STM32F7, STM32L4
- **v1**: STM32L0, STM32L1
- **v2**: STM32G0, STM32G4, STM32L4+, STM32L5, STM32U0, STM32WB, STM32WL
- **v3a**: STM32U5
- **v3b**: STM32C5, STM32G5, STM32H5, STM32U3, STM32WBA
- **❌ Unsupported**: STM32WL3

### AFIO

**Versions by family:**

- **f1**: STM32F1

### BDMA

**Versions by family:**

- **v1**: STM32C0, STM32F0, STM32F1, STM32F3, STM32G0, STM32G4, STM32H7, STM32L1, STM32L4+, STM32L5, STM32U0, STM32WB, STM32WB0, STM32WL, STM32WL3
- **v2**: STM32F0, STM32L0, STM32L4

### BKP

**Versions by family:**

- **v1**: STM32F1

### BSEC

**Versions by family:**

- **v2**: STM32N6
- **❌ Unsupported**: STM32MP1

### CACHEAXI

**Versions by family:**

- **n6**: STM32N6

### CAN

**Versions by family:**

- **bxcan**: STM32F0, STM32F1, STM32F2, STM32F3, STM32F4, STM32F7, STM32L4, STM32L4+
- **fdcan_v1**: STM32C0, STM32C5, STM32G0, STM32G4, STM32G5, STM32H5, STM32H7, STM32L5, STM32U3, STM32U5
- **fdcan_v2**: STM32H7, STM32MP1, STM32N6

### CCB

**Versions by family:**

- **v1**: STM32C5, STM32G5, STM32H5, STM32U3

### CEC

**Versions by family:**

- **v1**: STM32F1
- **v2**: STM32F0, STM32F3, STM32F4, STM32F7, STM32G0, STM32H5, STM32H7, STM32MP1

### COMP

**Versions by family:**

- **c5**: STM32C5, STM32H5
- **f3_v1**: STM32F0, STM32F3
- **f3_v2**: STM32F3
- **g5**: STM32G5
- **h5**: STM32H5
- **h7_a**: STM32H7
- **h7_b**: STM32H7
- **l0**: STM32L0
- **l1**: STM32L1
- **u0**: STM32U0
- **u3**: STM32U3
- **u5**: STM32U5, STM32WBA
- **v1**: STM32G0
- **v2**: STM32G4
- **v3**: STM32L4, STM32L4+, STM32L5, STM32WB, STM32WL, STM32WL3
- **❌ Unsupported**: STM32H7P

### CORDIC

**Versions by family:**

- **v1**: STM32C5, STM32G4, STM32G5, STM32H5, STM32H7, STM32H7P, STM32U5

### CRC

**Versions by family:**

- **v1**: STM32F1, STM32F2, STM32F4, STM32L1
- **v2**: STM32F0
- **v3**: STM32C0, STM32F0, STM32F3, STM32F7, STM32G0, STM32G4, STM32H5, STM32H7, STM32L0, STM32L4, STM32L4+, STM32L5, STM32U5, STM32WB, STM32WB0, STM32WBA, STM32WL, STM32WL3
- **v3_h5_ef**: STM32C5, STM32G5, STM32H5, STM32H7P, STM32N6, STM32U0, STM32U3, STM32WBA
- **❌ Unsupported**: STM32MP1

### CRS

**Versions by family:**

- **v1**: STM32C0, STM32C5, STM32F0, STM32G0, STM32G4, STM32G5, STM32H5, STM32H7, STM32H7P, STM32L0, STM32L4, STM32L4+, STM32L5, STM32U0, STM32U3, STM32U5, STM32WB

### CRYP

**Versions by family:**

- **v1**: STM32F2, STM32F4
- **v2**: STM32F4, STM32F7
- **v3**: STM32H7, STM32MP1
- **v4**: STM32H7, STM32N6

### CSI

**Versions by family:**

- **v1**: STM32N6

### DAC

**Versions by family:**

- **g5**: STM32G5
- **v1**: STM32F1
- **v2**: STM32F0, STM32F1, STM32F2, STM32F3, STM32F4, STM32F7, STM32L0, STM32L1
- **v2_f334**: STM32F3
- **v3**: STM32L4
- **v4**: STM32G0, STM32H7, STM32U0, STM32WL
- **v5**: STM32L4+, STM32L5
- **v6**: STM32H5, STM32U3, STM32U5
- **v7**: STM32G4
- **v8**: STM32C5
- **❌ Unsupported**: STM32H7P, STM32MP1, STM32WL3

### DBGMCU

**Versions by family:**

- **c5**: STM32C5
- **f0**: STM32F0
- **f1**: STM32F1
- **f3**: STM32F3
- **f4**: STM32F2, STM32F4
- **f7**: STM32F7
- **g0**: STM32C0, STM32G0
- **g4**: STM32G4
- **g5**: STM32G5
- **h5**: STM32H5
- **h7**: STM32H7
- **h7rm0399**: STM32H7
- **h7rs**: STM32H7, STM32H7P
- **l0**: STM32L0
- **l1**: STM32L1
- **l4**: STM32L4, STM32L4+
- **l5**: STM32L5
- **n6**: STM32N6
- **u0**: STM32U0
- **u3**: STM32U3
- **u5**: STM32U5
- **wb**: STM32WB, STM32WL
- **wba**: STM32WBA
- **wba2**: STM32WBA
- **wl3**: STM32WL3
- **❌ Unsupported**: STM32MP1

### DCACHE

**Versions by family:**

- **v1**: STM32G5, STM32H5, STM32U5

### DCMI

**Versions by family:**

- **v1**: STM32F2, STM32F4
- **v2**: STM32F4, STM32F7, STM32H5, STM32H7, STM32L4, STM32L4+, STM32MP1, STM32N6, STM32U5

### DCMIPP

**Versions by family:**

- **v2**: STM32N6
- **❌ Unsupported**: STM32H7

### DESIG

**Versions by family:**

- **wba**: STM32WBA

### DFSDM

**Versions by family:**

- **v1**: STM32F4, STM32F7, STM32H7, STM32L4, STM32L4+, STM32L5, STM32MP1

### DLYB

**Versions by family:**

- **v1**: STM32H5, STM32H7, STM32U3, STM32U5

### DLYBSD

**Versions by family:**

- **v1**: STM32N6

### DMA

**Versions by family:**

- **v1**: STM32H7, STM32MP1
- **v2**: STM32F2, STM32F4, STM32F7

### DMA2D

**Versions by family:**

- **v1**: STM32F4, STM32F7, STM32L4
- **v2**: STM32H7, STM32L4+, STM32N6, STM32U5
- **v3**: STM32H5

### DMAMUX

**Versions by family:**

- **v1**: STM32C0, STM32G0, STM32G4, STM32H7, STM32L4+, STM32L5, STM32MP1, STM32U0, STM32WB, STM32WB0, STM32WL, STM32WL3

### DSIHOST

**Versions by family:**

- **u5**: STM32U5
- **v1**: STM32F4, STM32F7, STM32H7, STM32L4+
- **v2**: STM32MP1

### DTS

**Versions by family:**

- **v1**: STM32G5, STM32H5, STM32H7, STM32H7P, STM32MP1
- **❌ Unsupported**: STM32N6

### ETH

**Versions by family:**

- **v1a**: STM32F1
- **v1b**: STM32F2, STM32F4
- **v1c**: STM32F7
- **v2**: STM32H5, STM32H7
- **v2a**: STM32N6
- **v2b**: STM32C5, STM32H5

### EXTI

**Versions by family:**

- **c0**: STM32C0
- **g0**: STM32G0
- **h5**: STM32H5, STM32N6
- **h50**: STM32C5, STM32H5
- **h7**: STM32H7, STM32H7P
- **h7rm0399**: STM32H7
- **mp1**: STM32MP1
- **u0**: STM32U0
- **u3**: STM32U3, STM32WBA
- **u5**: STM32G5, STM32L5, STM32U5
- **v1**: STM32F0, STM32F1, STM32F2, STM32F3, STM32F4, STM32F7, STM32G4, STM32L0, STM32L1, STM32L4, STM32L4+
- **w**: STM32WB, STM32WL
- **wle**: STM32WL

### FDCAN

**Versions by family:**

- **❌ Unsupported**: STM32H7P

### FDCANRAM

**Versions by family:**

- **v1**: STM32C0, STM32C5, STM32G0, STM32G4, STM32G5, STM32H5, STM32H7, STM32H7P, STM32L5, STM32MP1, STM32U3, STM32U5
- **v2**: STM32H7, STM32N6

### FLASH

**Versions by family:**

- **v1_f0**: STM32F0
- **v1_f1**: STM32F1
- **v1_f1xl**: STM32F1
- **v1_f3**: STM32F3
- **v2_f2**: STM32F2
- **v2_f4**: STM32F4
- **v2_f7**: STM32F7
- **v3_l0**: STM32L0
- **v3_l1**: STM32L1
- **v4_c0**: STM32C0
- **v4_g0x0**: STM32G0
- **v4_g0x1**: STM32G0
- **v4_g4c2**: STM32G4
- **v4_g4c3**: STM32G4
- **v4_g4c4**: STM32G4
- **v4_l4**: STM32L4
- **v4_l4p**: STM32L4+
- **v4_l5**: STM32L5
- **v4_u0**: STM32U0
- **v4_u3**: STM32U3
- **v4_u5**: STM32U5
- **v4_wb**: STM32WB
- **v4_wba**: STM32WBA
- **v4_wl**: STM32WL
- **v5_c5**: STM32C5
- **v5_g5**: STM32G5
- **v5_h5**: STM32H5
- **v5_h50**: STM32H5
- **v5_h5_ef**: STM32H5
- **v5_h7**: STM32H7
- **v5_h7ab**: STM32H7
- **v5_h7p**: STM32H7P
- **v5_h7rs**: STM32H7
- **wb0**: STM32WB0
- **wl3**: STM32WL3

### FMAC

**Versions by family:**

- **v1**: STM32G4, STM32G5, STM32H5, STM32H7, STM32U5
- **❌ Unsupported**: STM32H7P

### FMC

**Versions by family:**

- **mp1**: STM32MP1
- **n6**: STM32N6
- **v1x3**: STM32F4
- **v2x1**: STM32F4, STM32F7
- **v3x1**: STM32H7, STM32H7P
- **v4**: STM32H5

### FMPI2C

**Versions by family:**

- **v2**: STM32F4

### FSMC

**Versions by family:**

- **v1x0**: STM32F1, STM32L1
- **v1x3**: STM32F1, STM32F2, STM32F4
- **v2x3**: STM32F3
- **v3x0**: STM32F4
- **v3x1**: STM32L4
- **v3x2**: STM32L4+
- **v4x1**: STM32G4, STM32L4+, STM32L5
- **v5x1**: STM32U5

### GFXMMU

**Versions by family:**

- **n6**: STM32H7, STM32N6
- **v1**: STM32L4+
- **v2**: STM32H7, STM32U5

### GFXTIM

**Versions by family:**

- **v1**: STM32H5, STM32H7, STM32N6, STM32U5

### GPDMA

**Versions by family:**

- **v1**: STM32G5, STM32H5, STM32H7, STM32H7P, STM32N6, STM32U3, STM32U5, STM32WBA

### GPIO

**Versions by family:**

- **v1**: STM32F1
- **v2**: STM32C0, STM32C5, STM32F0, STM32F2, STM32F3, STM32F4, STM32F7, STM32G0, STM32G4, STM32G5, STM32H5, STM32H7, STM32H7P, STM32L0, STM32L1, STM32L4, STM32L4+, STM32L5, STM32MP1, STM32N6, STM32U0, STM32U3, STM32U5, STM32WB, STM32WB0, STM32WBA, STM32WL, STM32WL3
- **v2_l478**: STM32L4

### GPU

**Versions by family:**

- **❌ Unsupported**: STM32MP1

### GPU2D

**Versions by family:**

- **v1**: STM32H7, STM32N6, STM32U5

### GTZC

**Versions by family:**

- **h503**: STM32H5
- **l5**: STM32L5
- **u3**: STM32U3
- **u5**: STM32U5
- **v1**: STM32G5, STM32H5
- **wba**: STM32WBA
- **❌ Unsupported**: STM32WL

### HASH

**Versions by family:**

- **v1**: STM32F2, STM32F4
- **v2**: STM32F4, STM32F7, STM32H7, STM32L4, STM32L4+, STM32L5
- **v3**: STM32C5, STM32G5, STM32H5, STM32H7, STM32H7P, STM32N6, STM32U3
- **v4**: STM32C5, STM32H5, STM32U5, STM32WBA
- **❌ Unsupported**: STM32MP1

### HDP

**Versions by family:**

- **❌ Unsupported**: STM32MP1

### HRTIM

**Versions by family:**

- **g5**: STM32G5, STM32H7P
- **v1**: STM32F3, STM32H7
- **v2**: STM32G4

### HSEM

**Versions by family:**

- **v1**: STM32H7, STM32WB
- **v2**: STM32H7
- **v3**: STM32WL
- **v4**: STM32H7, STM32WL
- **wba**: STM32WBA
- **❌ Unsupported**: STM32MP1

### HSP

**Versions by family:**

- **v1**: STM32U3
- **❌ Unsupported**: STM32H7P

### HSPI

**Versions by family:**

- **v1**: STM32U5

### I

**Versions by family:**

- **❌ Unsupported**: STM32F1, STM32F2, STM32F7

### I2C

**Versions by family:**

- **v1**: STM32F1, STM32F2, STM32F4, STM32L1
- **v2**: STM32C0, STM32F0, STM32F3, STM32F7, STM32G0, STM32G4, STM32H7, STM32L0, STM32L4, STM32L4+, STM32L5, STM32WB, STM32WB0, STM32WL, STM32WL3
- **v3**: STM32C5, STM32G5, STM32H5, STM32H7, STM32H7P, STM32N6, STM32U0, STM32U3, STM32U5, STM32WBA
- **❌ Unsupported**: STM32MP1

### I3C

**Versions by family:**

- **v1**: STM32C5, STM32G5, STM32H5, STM32H7, STM32N6, STM32U3
- **❌ Unsupported**: STM32H7P

### ICACHE

**Versions by family:**

- **v1_0crr**: STM32H5, STM32N6
- **v1_4crr**: STM32C5, STM32G5, STM32H5, STM32L5, STM32U3, STM32U5, STM32WBA
- **v1_4crr_nomstsel**: STM32C5

### IPCC

**Versions by family:**

- **v1**: STM32WB, STM32WL
- **❌ Unsupported**: STM32MP1

### IWDG

**Versions by family:**

- **c5**: STM32C5, STM32G5, STM32N6
- **v1**: STM32F1, STM32F2, STM32F4, STM32L1
- **v2**: STM32C0, STM32F0, STM32F3, STM32F7, STM32G0, STM32G4, STM32H7, STM32L0, STM32L4, STM32L4+, STM32L5, STM32WB, STM32WB0, STM32WL, STM32WL3
- **v3**: STM32H5, STM32H7, STM32H7P, STM32MP1, STM32U0, STM32U3, STM32U5, STM32WBA
- **wba2**: STM32WBA

### JPEG

**Versions by family:**

- **v1**: STM32F7, STM32H5, STM32H7, STM32N6, STM32U5

### LCD

**Versions by family:**

- **v1**: STM32L0, STM32L1
- **v2**: STM32L4, STM32U0, STM32U3, STM32WB
- **❌ Unsupported**: STM32WL3

### LCSC

**Versions by family:**

- **❌ Unsupported**: STM32WL3

### LPAWUR

**Versions by family:**

- **❌ Unsupported**: STM32WL3

### LPDMA

**Versions by family:**

- **v1**: STM32C5, STM32U5, STM32WBA

### LPGPIO

**Versions by family:**

- **v1**: STM32U5

### LPTIM

**Versions by family:**

- **v1**: STM32L0
- **v1a**: STM32F4, STM32F7, STM32L4
- **v1b**: STM32G0, STM32L4+, STM32WB
- **v1b_g4**: STM32G4
- **v1b_h7**: STM32H7
- **v1c**: STM32L4, STM32L4+, STM32L5, STM32WL
- **v2a**: STM32C5, STM32G5, STM32H5, STM32H7, STM32H7P, STM32N6, STM32U3, STM32U5, STM32WBA
- **v2b**: STM32U0
- **❌ Unsupported**: STM32MP1

### LPUART

**Versions by family:**

- **❌ Unsupported**: STM32H7P

### LTDC

**Versions by family:**

- **v1**: STM32F4, STM32F7, STM32H5, STM32H7, STM32L4+, STM32U5
- **v1_3**: STM32N6
- **❌ Unsupported**: STM32MP1

### MCE

**Versions by family:**

- **n6**: STM32N6
- **❌ Unsupported**: STM32H7

### MDF

**Versions by family:**

- **u5**: STM32H5, STM32N6, STM32U5

### MDIOS

**Versions by family:**

- **v1**: STM32F7, STM32H7, STM32N6

### MDMA

**Versions by family:**

- **v1**: STM32H7
- **❌ Unsupported**: STM32MP1

### NPU

**Versions by family:**

- **v1**: STM32N6
- **❌ Unsupported**: STM32H7P

### OCTOSPI

**Versions by family:**

- **v1**: STM32H7, STM32L4+, STM32U5
- **v2**: STM32C5, STM32G5, STM32H5, STM32L5, STM32U3, STM32WBA

### OCTOSPIM

**Versions by family:**

- **v1**: STM32H7, STM32L4+, STM32U5
- **v2**: STM32H5

### OPAMP

**Versions by family:**

- **c5**: STM32C5, STM32G5
- **v2**: STM32F3
- **v3**: STM32L4, STM32L4+, STM32L5, STM32U0, STM32U3, STM32U5
- **v4**: STM32H5, STM32H7
- **v5**: STM32G4
- **❌ Unsupported**: STM32L1

### OTFDEC

**Versions by family:**

- **h7**: STM32H7
- **v1**: STM32G5, STM32H5, STM32L5, STM32U5, STM32WBA

### OTG

**Versions by family:**

- **v1**: STM32F1, STM32F2, STM32F4, STM32F7, STM32H5, STM32H7, STM32L4, STM32L4+, STM32N6, STM32U5, STM32WBA

### PKA

**Versions by family:**

- **c5**: STM32C5, STM32G5, STM32H5, STM32U3
- **v1a**: STM32H5, STM32H7, STM32N6, STM32WBA
- **v1b**: STM32U3, STM32U5
- **v1c**: STM32L4+, STM32L5, STM32WB, STM32WL
- **wb07**: STM32WB0
- **wb09**: STM32WB0

### PLAY

**Versions by family:**

- **v1**: STM32G5, STM32H5

### POSENC

**Versions by family:**

- **v1**: STM32G5

### PSSI

**Versions by family:**

- **v1**: STM32H5, STM32H7, STM32L4+, STM32U5
- **v2**: STM32H7, STM32N6

### PWR

**Versions by family:**

- **c0**: STM32C0
- **c5**: STM32C5
- **f0**: STM32F0
- **f0x0**: STM32F0
- **f1**: STM32F1
- **f2**: STM32F2
- **f3**: STM32F3
- **f4**: STM32F4
- **f405**: STM32F4
- **f7**: STM32F7
- **g0**: STM32G0
- **g4**: STM32G4
- **g5**: STM32G5
- **h5**: STM32H5
- **h50**: STM32H5
- **h5_23**: STM32H5
- **h5_ef**: STM32H5
- **h7p**: STM32H7P
- **h7rm0399**: STM32H7
- **h7rm0433**: STM32H7
- **h7rm0455**: STM32H7
- **h7rm0468**: STM32H7
- **h7rs**: STM32H7
- **l0**: STM32L0
- **l1**: STM32L1
- **l4**: STM32L4, STM32L4+
- **l5**: STM32L5
- **n6**: STM32N6
- **u0**: STM32U0
- **u3**: STM32U3
- **u5**: STM32U5
- **wb**: STM32WB
- **wb07**: STM32WB0
- **wb09**: STM32WB0
- **wb55**: STM32WB
- **wba**: STM32WBA
- **wl5**: STM32WL
- **❌ Unsupported**: STM32MP1, STM32WL3

### QUADSPI

**Versions by family:**

- **v1**: STM32F4, STM32F7, STM32G4, STM32H7, STM32L4, STM32MP1, STM32WB

### RADIO

**Versions by family:**

- **v1**: STM32WB0

### RAMCFG

**Versions by family:**

- **c5**: STM32C5
- **g5**: STM32G5
- **h5**: STM32H5
- **h5_ef**: STM32H5
- **n6**: STM32N6
- **u3**: STM32U3
- **u5**: STM32U5
- **wba**: STM32WBA
- **❌ Unsupported**: STM32C5, STM32G5

### RAMECC

**Versions by family:**

- **❌ Unsupported**: STM32H7, STM32H7P

### RCC

**Versions by family:**

- **c0**: STM32C0
- **c0v2**: STM32C0
- **c5**: STM32C5
- **f0v1**: STM32F0
- **f0v2**: STM32F0
- **f0v3**: STM32F0
- **f0v4**: STM32F0
- **f0v4_f04**: STM32F0
- **f0v4_f07**: STM32F0
- **f1**: STM32F1
- **f100**: STM32F1
- **f1cl**: STM32F1
- **f2**: STM32F2
- **f37**: STM32F3
- **f3v1**: STM32F3
- **f3v2**: STM32F3
- **f3v3**: STM32F3
- **f410**: STM32F4
- **f4_f407**: STM32F4
- **f4_f413**: STM32F4
- **f4_f429**: STM32F4
- **f4_f446**: STM32F4
- **f7**: STM32F7
- **g0x0**: STM32G0
- **g0x1**: STM32G0
- **g4**: STM32G4
- **g5**: STM32G5
- **h5**: STM32H5
- **h50**: STM32H5
- **h54**: STM32H5
- **h5_ef**: STM32H5
- **h7**: STM32H7
- **h7ab**: STM32H7
- **h7p**: STM32H7P
- **h7rm0433**: STM32H7
- **h7rm0468**: STM32H7
- **h7rs**: STM32H7
- **l0**: STM32L0
- **l0_v2**: STM32L0
- **l1**: STM32L1
- **l4**: STM32L4
- **l4plus**: STM32L4+
- **l4rm0394**: STM32L4
- **l5**: STM32L5
- **mp1**: STM32MP1
- **n6**: STM32N6
- **u0**: STM32U0
- **u3**: STM32U3
- **u5**: STM32U5
- **wb**: STM32WB
- **wb0**: STM32WB0
- **wb07**: STM32WB0
- **wb1**: STM32WB
- **wba**: STM32WBA
- **wba2**: STM32WBA
- **wl3**: STM32WL3
- **wl5**: STM32WL
- **wle**: STM32WL

### RIFSC

**Versions by family:**

- **n6**: STM32N6

### RISAF

**Versions by family:**

- **n6**: STM32N6

### RNG

**Versions by family:**

- **v1**: STM32F2, STM32F4, STM32F7, STM32G0, STM32G4, STM32H7, STM32L0, STM32L4, STM32L4+, STM32MP1, STM32WB
- **v2**: STM32H7, STM32L4+, STM32L5, STM32WL
- **v3**: STM32H5, STM32H7, STM32N6, STM32U0, STM32U5, STM32WBA
- **v4**: STM32C5, STM32G5, STM32H5, STM32H7P, STM32U3, STM32WBA
- **wb0**: STM32WB0, STM32WL3
- **wba6**: STM32WBA

### RRM

**Versions by family:**

- **v1**: STM32WB0

### RTC

**Versions by family:**

- **v1**: STM32F1
- **v2_f0**: STM32F0
- **v2_f0_nowut**: STM32F0
- **v2_f0_x0**: STM32F0
- **v2_f0_x0_nowut**: STM32F0
- **v2_f2**: STM32F2
- **v2_f3**: STM32F3
- **v2_f4**: STM32F4
- **v2_f7**: STM32F7
- **v2_h7**: STM32H7
- **v2_l0**: STM32L0
- **v2_l1**: STM32L1
- **v2_l1_cat1**: STM32L1
- **v2_l4**: STM32L4, STM32L4+
- **v2_wb**: STM32WB
- **v2_wb0**: STM32WB0
- **v3_base**: STM32L4+, STM32WL
- **v3_c0**: STM32C0
- **v3_c5**: STM32C5
- **v3_g0**: STM32G0, STM32G4
- **v3_h5**: STM32H5
- **v3_h503**: STM32H5
- **v3_h7ab**: STM32H7
- **v3_h7rs**: STM32H7
- **v3_l4**: STM32L4
- **v3_l5**: STM32L5
- **v3_u0**: STM32U0
- **v3_u3**: STM32G5, STM32U3
- **v3_u5**: STM32N6, STM32U5
- **v3_wba**: STM32WBA
- **❌ Unsupported**: STM32H7P, STM32MP1, STM32WL3

### SAES

**Versions by family:**

- **n6**: STM32H7, STM32N6
- **v1a**: STM32C5, STM32G5, STM32H5, STM32U3, STM32WBA
- **v1b**: STM32U5

### SAI

**Versions by family:**

- **v2**: STM32F4, STM32F7, STM32L4
- **v4_2pdm**: STM32G4, STM32H5, STM32H7, STM32L4+, STM32L5, STM32N6, STM32U3, STM32U5, STM32WB, STM32WBA
- **❌ Unsupported**: STM32MP1

### SDADC

**Versions by family:**

- **v1**: STM32F3

### SDMMC

**Versions by family:**

- **v1**: STM32F1, STM32F2, STM32F4, STM32F7, STM32L1, STM32L4
- **v2**: STM32H7, STM32L4+, STM32L5
- **v3**: STM32N6
- **v3_u5**: STM32H5, STM32H7, STM32U3, STM32U5
- **❌ Unsupported**: STM32H7P, STM32MP1

### SPDIFRX

**Versions by family:**

- **h7**: STM32H7, STM32N6
- **v1**: STM32F4, STM32F7
- **❌ Unsupported**: STM32MP1

### SPI

**Versions by family:**

- **v1**: STM32F1
- **v1_i2s**: STM32F1
- **v2**: STM32L0, STM32L1
- **v2_i2s**: STM32F2, STM32F4, STM32L0, STM32L1
- **v3**: STM32F0, STM32F3, STM32L4, STM32L4+, STM32L5, STM32U0, STM32WB
- **v3_i2s**: STM32C0, STM32F0, STM32F3, STM32F7, STM32G0, STM32G4, STM32WB0, STM32WL, STM32WL3
- **v4_i2s**: STM32H7
- **v5_i2s**: STM32C5, STM32G5, STM32H5, STM32H7, STM32H7P, STM32N6
- **v6**: STM32U3, STM32U5, STM32WBA
- **❌ Unsupported**: STM32MP1

### SWPMI

**Versions by family:**

- **❌ Unsupported**: STM32H7, STM32L4

### SYSCFG

**Versions by family:**

- **c0**: STM32C0
- **c5**: STM32C5
- **f0**: STM32F0
- **f2**: STM32F2
- **f3**: STM32F3
- **f4**: STM32F4
- **f7**: STM32F7
- **g0**: STM32G0
- **g4**: STM32G4
- **g5**: STM32G5
- **h5**: STM32H5
- **h50**: STM32H5
- **h5_ef**: STM32H5
- **h7**: STM32H7
- **h7od**: STM32H7
- **h7p**: STM32H7P
- **h7rs**: STM32H7
- **l0**: STM32L0
- **l1**: STM32L1
- **l4**: STM32L4, STM32L4+
- **l5**: STM32L5
- **n6**: STM32N6
- **u0**: STM32U0
- **u3**: STM32U3
- **u5**: STM32U5
- **wb**: STM32WB
- **wb0**: STM32WB0
- **wba**: STM32WBA
- **wl5**: STM32WL
- **wle**: STM32WL
- **❌ Unsupported**: STM32MP1, STM32WL3

### TAMP

**Versions by family:**

- **c5**: STM32C5
- **g0**: STM32G0
- **g4**: STM32G4
- **g5**: STM32G5
- **h5**: STM32H5
- **l5**: STM32L5
- **n6**: STM32N6
- **u3**: STM32U3
- **u5**: STM32U5
- **wba**: STM32WBA
- **wl**: STM32WL
- **❌ Unsupported**: STM32H7, STM32H7P, STM32MP1, STM32U0

### TIM

**Versions by family:**

- **❌ Unsupported**: STM32MP1

### TIMER

**Versions by family:**

- **v1**: STM32F0, STM32F1, STM32F2, STM32F3, STM32F4, STM32F7, STM32L0, STM32L1, STM32L4, STM32L4+, STM32L5
- **v2**: STM32C5, STM32G4, STM32G5, STM32H5, STM32H7, STM32H7P, STM32N6, STM32U3, STM32U5, STM32WBA
- **v3**: STM32C0, STM32G0, STM32H7, STM32U0, STM32WB, STM32WB0, STM32WL, STM32WL3

### TRNG

**Versions by family:**

- **v1**: STM32WB0

### TSC

**Versions by family:**

- **v1**: STM32F3, STM32U0, STM32WBA
- **v2**: STM32L4, STM32U0, STM32U3, STM32WB
- **v3**: STM32F0, STM32F3, STM32L0, STM32L4, STM32L4+, STM32L5, STM32U3, STM32U5, STM32WBA

### TSCAL

**Versions by family:**

- **v1**: STM32C0, STM32C5, STM32F0, STM32F3, STM32F4, STM32F7, STM32G0, STM32G4, STM32G5, STM32H5, STM32H7, STM32L0, STM32L1, STM32L4, STM32L4+, STM32L5, STM32U0, STM32U3, STM32U5, STM32WB, STM32WBA, STM32WL

### UCPD

**Versions by family:**

- **h5**: STM32G5, STM32H5, STM32H7, STM32H7P, STM32U5
- **v1**: STM32G0, STM32G4, STM32L5, STM32N6

### UID

**Versions by family:**

- **l0**: STM32L0, STM32L1
- **v1**: STM32C0, STM32C5, STM32F0, STM32F1, STM32F2, STM32F3, STM32F4, STM32F7, STM32G0, STM32G4, STM32G5, STM32H5, STM32H7, STM32H7P, STM32L4, STM32L4+, STM32L5, STM32MP1, STM32N6, STM32U0, STM32U3, STM32U5, STM32WB, STM32WBA, STM32WL

### USART

**Versions by family:**

- **v1**: STM32F1
- **v2**: STM32F1, STM32F2, STM32F4, STM32L1
- **v3**: STM32F0, STM32F3, STM32F7, STM32L0, STM32L4
- **v4**: STM32C0, STM32C5, STM32G0, STM32G4, STM32G5, STM32H5, STM32H7, STM32L4+, STM32L5, STM32N6, STM32U0, STM32U3, STM32U5, STM32WB, STM32WB0, STM32WBA, STM32WL, STM32WL3
- **❌ Unsupported**: STM32H7P, STM32MP1

### USB

**Versions by family:**

- **v1**: STM32F1, STM32F3, STM32L1
- **v2**: STM32F3
- **v3**: STM32F0, STM32G4, STM32L0, STM32L4, STM32L5, STM32WB
- **v4**: STM32C0, STM32C5, STM32G0, STM32G5, STM32H5, STM32U0, STM32U3, STM32U5, STM32WBA
- **❌ Unsupported**: STM32MP1

### USBPHYC

**Versions by family:**

- **n6**: STM32N6

### USBRAM

**Versions by family:**

- **16x1_512**: STM32F1, STM32F3, STM32L1
- **16x2_1024**: STM32F0, STM32F3, STM32G4, STM32L0, STM32L4, STM32L5, STM32WB
- **32_1024**: STM32U0
- **32_2048**: STM32C0, STM32C5, STM32G0, STM32G5, STM32H5, STM32U3, STM32U5, STM32WBA

### VENC

**Versions by family:**

- **v1**: STM32N6

### VREFBUF

**Versions by family:**

- **v1**: STM32G0, STM32L4, STM32L4+, STM32L5, STM32U0, STM32WB, STM32WL
- **v2a1**: STM32H7P, STM32U3, STM32U5, STM32WBA
- **v2a2**: STM32G5, STM32H5, STM32H7
- **v2a3**: STM32H7, STM32MP1
- **v2a4**: STM32N6
- **v2b**: STM32G4

### VREFINTCAL

**Versions by family:**

- **v1**: STM32C0, STM32C5, STM32F0, STM32F3, STM32F4, STM32F7, STM32G0, STM32G4, STM32G5, STM32H5, STM32H7, STM32L0, STM32L1, STM32L4, STM32L4+, STM32L5, STM32N6, STM32U0, STM32U3, STM32U5, STM32WB, STM32WBA, STM32WL

### WWDG

**Versions by family:**

- **v1**: STM32F0, STM32F1, STM32F2, STM32F3, STM32F4, STM32F7, STM32L0, STM32L1, STM32L4, STM32L4+
- **v2**: STM32C0, STM32C5, STM32G0, STM32G4, STM32G5, STM32H5, STM32H7, STM32H7P, STM32L5, STM32MP1, STM32N6, STM32U0, STM32U3, STM32U5, STM32WB, STM32WBA, STM32WL

### XSPI

**Versions by family:**

- **v1**: STM32H7, STM32N6
- **❌ Unsupported**: STM32H7P

### XSPIM

**Versions by family:**

- **v1**: STM32H7, STM32N6

