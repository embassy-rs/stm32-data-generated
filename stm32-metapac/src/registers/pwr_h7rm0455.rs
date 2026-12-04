
use crate::metadata::ir::*;
pub(crate) static REGISTERS: IR = IR {
    blocks: &[Block {
        name: "Pwr",
        extends: None,
        description: Some("PWR"),
        items: &[
            BlockItem {
                name: "cr1",
                description: Some("PWR control register 1"),
                array: None,
                byte_offset: 0x0,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cr1"),
                }),
            },
            BlockItem {
                name: "csr1",
                description: Some("PWR control status register 1"),
                array: None,
                byte_offset: 0x4,
                inner: BlockItemInner::Register(Register {
                    access: Access::Read,
                    bit_size: 32,
                    fieldset: Some("Csr1"),
                }),
            },
            BlockItem {
                name: "cr2",
                description: Some(
                    "This register is not reset by wakeup from Standby mode, RESET signal and VDD POR. It is only reset by VSW POR and VSWRST reset. This register shall not be accessed when VSWRST bit in RCC_BDCR register resets the VSW domain.After reset, PWR_CR2 register is write-protected. Prior to modifying its content, the DBP bit in PWR_CR1 register must be set to disable the write protection.",
                ),
                array: None,
                byte_offset: 0x8,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cr2"),
                }),
            },
            BlockItem {
                name: "cr3",
                description: Some(
                    "Reset only by POR only, not reset by wakeup from Standby mode and RESET pad. The lower byte of this register is written once after POR and shall be written before changing VOS level or ck_sys clock frequency. No limitation applies to the upper bytes.Programming data corresponding to an invalid combination of SMPSLEVEL (SDLEVEL), SMPSEXTHP (SDEXTHP), SMPSEN (SDEN), LDOEN and BYPASS bits will be ignored: data will not be written, the written-once mechanism will lock the register and any further write access will be ignored. The default supply configuration will be kept and the ACTVOSRDY bit in PWR control status register 1 (PWR_CSR1) will go on indicating invalid voltage levels. The system shall be power cycled before writing a new value.",
                ),
                array: None,
                byte_offset: 0xc,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cr3"),
                }),
            },
            BlockItem {
                name: "cpucr",
                description: Some("This register allows controlling CPU domain power."),
                array: None,
                byte_offset: 0x10,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cpucr"),
                }),
            },
            BlockItem {
                name: "d3cr",
                description: Some(
                    "PWR SmartRun domain control register (PWR_SRDCR). Following reset, VOSRDY is read 1 by software.",
                ),
                array: None,
                byte_offset: 0x18,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("D3cr"),
                }),
            },
            BlockItem {
                name: "wkupcr",
                description: Some(
                    "reset only by system reset, not reset by wakeup from Standby mode5 wait states are required when writing this register (when clearing a WKUPF bit in PWR_WKUPFR, the AHB write access will complete after the WKUPF has been cleared).",
                ),
                array: None,
                byte_offset: 0x20,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Wkupcr"),
                }),
            },
            BlockItem {
                name: "wkupfr",
                description: Some("reset only by system reset, not reset by wakeup from Standby mode"),
                array: None,
                byte_offset: 0x24,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Wkupfr"),
                }),
            },
            BlockItem {
                name: "wkupepr",
                description: Some("Reset only by system reset, not reset by wakeup from Standby mode"),
                array: None,
                byte_offset: 0x28,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Wkupepr"),
                }),
            },
        ],
    }],
    fieldsets: &[
        FieldSet {
            name: "Cpucr",
            extends: None,
            description: Some("This register allows controlling CPU domain power."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "retds_cd",
                    description: Some(
                        "CPU domain power down DeepSleep selection. 0 = go to DStop mode, 1 = go to DStop2 mode (retention mode) when the CPU domain enters DeepSleep.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pdds_d3",
                    description: Some(
                        "System SmartRun domain power down DeepSleep (PDDS_SRD in the reference manual). 0 = keep Stop mode, 1 = allow Standby mode when the CPU domain enters DeepSleep.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "stopf",
                    description: Some(
                        "STOP flag This bit is set by hardware and cleared only by any reset or by setting the CSSF bit.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sbf",
                    description: Some(
                        "System Standby flag This bit is set by hardware and cleared only by a POR or by setting the CSSF bit.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 6 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "cssf",
                    description: Some(
                        "Clear Standby and Stop flags (always read as 0) This bit is cleared to 0 by hardware.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "run_d3",
                    description: Some(
                        "Prevent the SmartRun domain (SRD) from entering Stop mode (RUN_SRD in the reference manual). 0 = SmartRun domain follows CPU subsystem modes, 1 = SmartRun domain remains in Run mode regardless of CPU subsystem modes.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 11 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Cr1",
            extends: None,
            description: Some("PWR control register 1"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "lpds",
                    description: Some(
                        "Low-power Deepsleep with SVOS3 (SVOS4 and SVOS5 always use low-power, regardless of the setting of this bit)",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pvde",
                    description: Some("Programmable voltage detector enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pls",
                    description: Some(
                        "Programmable voltage detector level selection These bits select the voltage threshold detected by the PVD. Note: Refer to Section Electrical characteristics of the product datasheet for more details.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                    bit_size: 3,
                    array: None,
                    enumm: Some("Pls"),
                },
                Field {
                    name: "dbp",
                    description: Some(
                        "Disable backup domain write protection In reset state, the RCC_BDCR register, the RTC registers (including the backup registers), BREN and MONEN bits in PWR_CR2 register, are protected against parasitic write access. This bit must be set to enable write access to these registers.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "flps",
                    description: Some(
                        "Flash memory low-power mode in DStop or DStop2 mode When it is set, the flash memory enters Low-power mode when the CPU domain is in DStop/DStop2 mode. The power consumption is improved with a slightly longer wake-up time. It is mandatory to set FLPS before entering DStop2 mode.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "booste",
                    description: Some(
                        "Analog switch VBoost control This bit enables the booster to guarantee the analog switch AC performance when the VDD supply voltage is below 2.7 V. The booster is enabled only if AVD_READY = 1.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 12 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "avd_ready",
                    description: Some(
                        "Analog voltage ready This bit is only used when the analog switch boost needs to be enabled (see BOOSTE bit). It must be set by software when the expected VDDA analog supply level is available. The correct analog supply level is indicated by the AVDO bit (PWR_CSR1 register) after setting the AVDEN bit and selecting the supply level to be monitored (ALS bits).",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 13 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "svos",
                    description: Some(
                        "System Stop mode voltage scaling selection These bits control the VCORE voltage level in system Stop mode, to obtain the best trade-off between power consumption and performance.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 14 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Svos"),
                },
                Field {
                    name: "avden",
                    description: Some("Peripheral voltage monitor on VDDA enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "als",
                    description: Some(
                        "Analog voltage detector level selection These bits select the voltage threshold detected by the AVD.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 17 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Als"),
                },
                Field {
                    name: "axiram1so",
                    description: Some("AXI SRAM1 shut-off in DStop/DStop2 mode."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 19 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Pds"),
                },
                Field {
                    name: "axiram2so",
                    description: Some("AXI SRAM2 shut-off in DStop/DStop2 mode."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 20 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Pds"),
                },
                Field {
                    name: "axiram3so",
                    description: Some("AXI SRAM3 shut-off in DStop/DStop2 mode."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 21 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Pds"),
                },
                Field {
                    name: "ahbram1so",
                    description: Some("AHB SRAM1 shut-off in DStop/DStop2 mode."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 22 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Pds"),
                },
                Field {
                    name: "ahbram2so",
                    description: Some("AHB SRAM2 shut-off in DStop/DStop2 mode."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 23 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Pds"),
                },
                Field {
                    name: "itcmso",
                    description: Some("Instruction TCM and ETM memory shut-off in DStop/DStop2 mode."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 24 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Pds"),
                },
                Field {
                    name: "gfxso",
                    description: Some("GFXMMU and JPEG memory shut-off in DStop/DStop2 mode."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 25 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Pds"),
                },
                Field {
                    name: "hsitfso",
                    description: Some("High-speed interfaces USB and FDCAN memory shut-off in DStop/DStop2 mode."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 26 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Pds"),
                },
                Field {
                    name: "srdramso",
                    description: Some("SmartRun domain AHB memory shut-off in DStop/DStop2 mode."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 27 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Pds"),
                },
            ],
        },
        FieldSet {
            name: "Cr2",
            extends: None,
            description: Some(
                "This register is not reset by wakeup from Standby mode, RESET signal and VDD POR. It is only reset by VSW POR and VSWRST reset. This register shall not be accessed when VSWRST bit in RCC_BDCR register resets the VSW domain.After reset, PWR_CR2 register is write-protected. Prior to modifying its content, the DBP bit in PWR_CR1 register must be set to disable the write protection.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "bren",
                    description: Some(
                        "Backup regulator enable When set, the Backup regulator (used to maintain the backup RAM content in Standby and VBAT modes) is enabled. If BREN is reset, the backup regulator is switched off. The backup RAM can still be used in Run and Stop modes. However, its content will be lost in Standby and VBAT modes. If BREN is set, the application must wait till the Backup Regulator Ready flag (BRRDY) is set to indicate that the data written into the SRAM will be maintained in Standby and VBAT modes.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Retention"),
                },
                Field {
                    name: "monen",
                    description: Some(
                        "VBAT and temperature monitoring enable When set, the VBAT supply and temperature monitoring is enabled.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "brrdy",
                    description: Some(
                        "Backup regulator ready This bit is set by hardware to indicate that the Backup regulator is ready.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "templ",
                    description: Some("Temperature level monitoring versus low threshold"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 22 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "temph",
                    description: Some("Temperature level monitoring versus high threshold"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 23 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Cr3",
            extends: None,
            description: Some(
                "Reset only by POR only, not reset by wakeup from Standby mode and RESET pad. The lower byte of this register is written once after POR and shall be written before changing VOS level or ck_sys clock frequency. No limitation applies to the upper bytes.Programming data corresponding to an invalid combination of SMPSLEVEL (SDLEVEL), SMPSEXTHP (SDEXTHP), SMPSEN (SDEN), LDOEN and BYPASS bits will be ignored: data will not be written, the written-once mechanism will lock the register and any further write access will be ignored. The default supply configuration will be kept and the ACTVOSRDY bit in PWR control status register 1 (PWR_CSR1) will go on indicating invalid voltage levels. The system shall be power cycled before writing a new value.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "bypass",
                    description: Some("Power management unit bypass"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "ldoen",
                    description: Some("Low drop-out regulator enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sden",
                    description: Some("SMPS step-down converter enable (SMPSEN in the reference manual)."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sdexthp",
                    description: Some(
                        "SMPS step-down converter external power delivery selection (SMPSEXTHP in the reference manual).",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sdlevel",
                    description: Some(
                        "SMPS step-down converter voltage output level selection (SMPSLEVEL in the reference manual).",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Sdlevel"),
                },
                Field {
                    name: "vbe",
                    description: Some("VBAT charging enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "vbrs",
                    description: Some("VBAT charging resistor selection"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                    bit_size: 1,
                    array: None,
                    enumm: Some("Vbrs"),
                },
                Field {
                    name: "sdextrdy",
                    description: Some(
                        "SMPS step-down converter external supply ready (SMPSEXTRDY in the reference manual).",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "usb33den",
                    description: Some("VDD33USB voltage level detector enable."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 24 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "usbregen",
                    description: Some("USB regulator enable."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 25 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "usb33rdy",
                    description: Some("USB supply ready."),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 26 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Csr1",
            extends: None,
            description: Some("PWR control status register 1"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "pvdo",
                    description: Some(
                        "Programmable voltage detect output This bit is set and cleared by hardware. It is valid only if the PVD has been enabled by the PVDE bit. Note: since the PVD is disabled in Standby mode, this bit is equal to 0 after Standby or reset until the PVDE bit is set.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "actvosrdy",
                    description: Some(
                        "Voltage levels ready bit for currently used VOS This bit is set to 1 by hardware when the voltage regulator and the SMPS step-down converter are both disabled and Bypass mode is selected in PWR control register 3 (PWR_CR3).",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 13 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "actvos",
                    description: Some(
                        "VOS currently applied for VCORE voltage scaling selection. These bits reflect the last VOS value applied to the PMU.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 14 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Vos"),
                },
                Field {
                    name: "avdo",
                    description: Some(
                        "Analog voltage detector output on VDDA This bit is set and cleared by hardware. It is valid only if AVD on VDDA is enabled by the AVDEN bit. Note: Since the AVD is disabled in Standby mode, this bit is equal to 0 after Standby or reset until the AVDEN bit is set.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "mmcvdo",
                    description: Some(
                        "Voltage detector output on VDDMMC This bit is set and cleared by hardware. 0 = VDDMMC is below 1.2 V, 1 = VDDMMC is above or equal to 1.2 V.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 17 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "D3cr",
            extends: None,
            description: Some(
                "PWR SmartRun domain control register (PWR_SRDCR). Following reset, VOSRDY is read 1 by software.",
            ),
            bit_size: 32,
            fields: &[
                Field {
                    name: "vosrdy",
                    description: Some(
                        "VOS Ready bit for VCORE voltage scaling output selection. This bit is set to 1 by hardware when Bypass mode is selected in PWR control register 3 (PWR_CR3).",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 13 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "vos",
                    description: Some(
                        "Voltage scaling selection according to performance These bits control the VCORE voltage level and allow to obtains the best trade-off between power consumption and performance: When increasing the performance, the voltage scaling shall be changed before increasing the system frequency. When decreasing performance, the system frequency shall first be decreased before changing the voltage scaling.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 14 }),
                    bit_size: 2,
                    array: None,
                    enumm: Some("Vos"),
                },
            ],
        },
        FieldSet {
            name: "Wkupcr",
            extends: None,
            description: Some(
                "reset only by system reset, not reset by wakeup from Standby mode5 wait states are required when writing this register (when clearing a WKUPF bit in PWR_WKUPFR, the AHB write access will complete after the WKUPF has been cleared).",
            ),
            bit_size: 32,
            fields: &[Field {
                name: "wkupc",
                description: Some("Clear Wakeup pin flag for WKUPn. These bits are always read as 0."),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 6, stride: 1 })),
                enumm: None,
            }],
        },
        FieldSet {
            name: "Wkupepr",
            extends: None,
            description: Some("Reset only by system reset, not reset by wakeup from Standby mode"),
            bit_size: 32,
            fields: &[
                Field {
                    name: "wkupen",
                    description: Some(
                        "Enable Wakeup Pin WKUPn Each bit is set and cleared by software. Note: An additional wakeup event is detected if WKUPn pin is enabled (by setting the WKUPENn bit) when WKUPn pin level is already high when WKUPPn selects rising edge, or low when WKUPPn selects falling edge.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 6, stride: 1 })),
                    enumm: None,
                },
                Field {
                    name: "wkupp",
                    description: Some(
                        "Wakeup pin polarity bit for WKUPn These bits define the polarity used for event detection on WKUPn external wakeup pin.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: Some(Array::Regular(RegularArray { len: 6, stride: 1 })),
                    enumm: Some("Wkupp"),
                },
                Field {
                    name: "wkuppupd",
                    description: Some("Wakeup pin pull configuration"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 16 }),
                    bit_size: 2,
                    array: Some(Array::Regular(RegularArray { len: 6, stride: 2 })),
                    enumm: Some("Wkuppupd"),
                },
            ],
        },
        FieldSet {
            name: "Wkupfr",
            extends: None,
            description: Some("reset only by system reset, not reset by wakeup from Standby mode"),
            bit_size: 32,
            fields: &[Field {
                name: "wkupf",
                description: Some(
                    "Wakeup pin WKUPn flag. This bit is set by hardware and cleared only by a Reset pin or by setting the WKUPCn bit in the PWR wakeup clear register (PWR_WKUPCR).",
                ),
                bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                bit_size: 1,
                array: Some(Array::Regular(RegularArray { len: 6, stride: 1 })),
                enumm: None,
            }],
        },
    ],
    enums: &[
        Enum {
            name: "Als",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Level0",
                    description: Some("AVD level 0 (1.7 V)."),
                    value: 0,
                },
                EnumVariant {
                    name: "Level1",
                    description: Some("AVD level 1 (2.1 V)."),
                    value: 1,
                },
                EnumVariant {
                    name: "Level2",
                    description: Some("AVD level 2 (2.5 V)."),
                    value: 2,
                },
                EnumVariant {
                    name: "Level3",
                    description: Some("AVD level 3 (2.8 V)."),
                    value: 3,
                },
            ],
        },
        Enum {
            name: "Pds",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "Lost",
                    description: Some("Content is lost in DStop/DStop2 mode."),
                    value: 1,
                },
                EnumVariant {
                    name: "Retained",
                    description: Some("Content is retained in DStop/DStop2 mode."),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Pls",
            description: None,
            bit_size: 3,
            variants: &[
                EnumVariant {
                    name: "External",
                    description: Some("External voltage level on PVD_IN pin, compared to internal VREFINT level."),
                    value: 7,
                },
                EnumVariant {
                    name: "Level0",
                    description: Some("PVD level 0 (1.95 V)."),
                    value: 0,
                },
                EnumVariant {
                    name: "Level1",
                    description: Some("PVD level 1 (2.1 V)."),
                    value: 1,
                },
                EnumVariant {
                    name: "Level2",
                    description: Some("PVD level 2 (2.25 V)."),
                    value: 2,
                },
                EnumVariant {
                    name: "Level3",
                    description: Some("PVD level 3 (2.4 V)."),
                    value: 3,
                },
                EnumVariant {
                    name: "Level4",
                    description: Some("PVD level 4 (2.55 V)."),
                    value: 4,
                },
                EnumVariant {
                    name: "Level5",
                    description: Some("PVD level 5 (2.7 V)."),
                    value: 5,
                },
                EnumVariant {
                    name: "Level6",
                    description: Some("PVD level 6 (2.85 V)."),
                    value: 6,
                },
            ],
        },
        Enum {
            name: "Retention",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "Lost",
                    description: Some("Content is lost."),
                    value: 0,
                },
                EnumVariant {
                    name: "Preserved",
                    description: Some("Content is preserved."),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "Sdlevel",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Reset",
                    description: None,
                    value: 0,
                },
                EnumVariant {
                    name: "V1_8",
                    description: None,
                    value: 1,
                },
                EnumVariant {
                    name: "V2_5",
                    description: None,
                    value: 2,
                },
                EnumVariant {
                    name: "V2_5Alt",
                    description: None,
                    value: 3,
                },
            ],
        },
        Enum {
            name: "Svos",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Scale3",
                    description: Some("SVOS3 scale 3 (default)."),
                    value: 3,
                },
                EnumVariant {
                    name: "Scale4",
                    description: Some("SVOS4 scale 4."),
                    value: 2,
                },
                EnumVariant {
                    name: "Scale5",
                    description: Some("SVOS5 scale 5."),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "Vbrs",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "R1_5kOhm",
                    description: Some("Charge VBAT through a 1.5 kOhm resistor."),
                    value: 1,
                },
                EnumVariant {
                    name: "R5kOhm",
                    description: Some("Charge VBAT through a 5 kOhm resistor."),
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Vos",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "Scale0",
                    description: None,
                    value: 3,
                },
                EnumVariant {
                    name: "Scale1",
                    description: None,
                    value: 2,
                },
                EnumVariant {
                    name: "Scale2",
                    description: None,
                    value: 1,
                },
                EnumVariant {
                    name: "Scale3",
                    description: None,
                    value: 0,
                },
            ],
        },
        Enum {
            name: "Wkupp",
            description: None,
            bit_size: 1,
            variants: &[
                EnumVariant {
                    name: "High",
                    description: Some("Detection on high level (rising edge)."),
                    value: 0,
                },
                EnumVariant {
                    name: "Low",
                    description: Some("Detection on low level (falling edge)."),
                    value: 1,
                },
            ],
        },
        Enum {
            name: "Wkuppupd",
            description: None,
            bit_size: 2,
            variants: &[
                EnumVariant {
                    name: "NoPull",
                    description: Some("No pull-up."),
                    value: 0,
                },
                EnumVariant {
                    name: "PullDown",
                    description: Some("Pull-down."),
                    value: 2,
                },
                EnumVariant {
                    name: "PullUp",
                    description: Some("Pull-up."),
                    value: 1,
                },
            ],
        },
    ],
};
