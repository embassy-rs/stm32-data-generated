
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
                    "Reset only by POR only, not reset by wakeup from Standby mode and RESET pad. The lower byte of this register is written once after POR and shall be written before changing VOS level or ck_sys clock frequency. No limitation applies to the upper bytes.Programming data corresponding to an invalid combination of SDLEVEL, SDEXTHP, SDEN, LDOEN and BYPASS bits (see Table9) will be ignored: data will not be written, the written-once mechanism will lock the register and any further write access will be ignored. The default supply configuration will be kept and the ACTVOSRDY bit in PWR control status register 1 (PWR_CSR1) will go on indicating invalid voltage levels. The system shall be power cycled before writing a new value.",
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
                description: Some("This register allows controlling CPU1 power (PWR_CPU1CR)."),
                array: None,
                byte_offset: 0x10,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cpucr"),
                }),
            },
            BlockItem {
                name: "cpu2cr",
                description: Some("This register allows controlling CPU2 power."),
                array: None,
                byte_offset: 0x14,
                inner: BlockItemInner::Register(Register {
                    access: Access::ReadWrite,
                    bit_size: 32,
                    fieldset: Some("Cpu2cr"),
                }),
            },
            BlockItem {
                name: "d3cr",
                description: Some(
                    "This register allows controlling D3 domain power.Following reset VOSRDY will be read 1 by software",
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
            name: "Cpu2cr",
            extends: None,
            description: Some("This register allows controlling CPU2 power."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "pdds_d1",
                    description: Some(
                        "D1 domain Power Down Deepsleep selection. This bit allows CPU2 to define the Deepsleep mode for D1 domain.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pdds_d2",
                    description: Some(
                        "D2 domain Power Down Deepsleep. This bit allows CPU2 to define the Deepsleep mode for D2 domain.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pdds_d3",
                    description: Some(
                        "System D3 domain Power Down Deepsleep. This bit allows CPU2 to define the Deepsleep mode for System D3 domain.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "hold1f",
                    description: Some(
                        "CPU1 in hold wakeup flag. This flag also generates a CPU2 interrupt. CPU2 has been woken up from a CPU1 wakeup source with CPU1 on hold. This flag is set by hardware and cleared only by a system reset or by setting the CPU2 CSSF bit.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "stopf",
                    description: Some(
                        "STOP flag This bit is set by hardware and cleared only by any reset or by setting the CPU2 CSSF bit.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sbf",
                    description: Some(
                        "System Standby flag This bit is set by hardware and cleared only by a POR (Power-on Reset) or by setting the CPU2 CSSF bit.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 6 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sbf_d1",
                    description: Some(
                        "D1 domain DStandby flag This bit is set by hardware and cleared by any system reset or by setting the CPU2 CSSF bit. Once set, this bit can be cleared only when the D1 domain is no longer in DStandby mode.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 7 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sbf_d2",
                    description: Some(
                        "D2 domain DStandby flag This bit is set by hardware and cleared by any system reset or by setting the CPU2 CSSF bit. Once set, this bit can be cleared only when the D2 domain is no longer in DStandby mode.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "cssf",
                    description: Some(
                        "Clear D2 domain CPU2 Standby, Stop and HOLD flags (always read as 0) This bit is cleared to 0 by hardware.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "hold1",
                    description: Some(
                        "Hold the CPU1 and allocated peripherals when exiting from Stop mode. Writing this bit to 0 releases the CPU1 and allocated peripherals.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 10 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "run_d3",
                    description: Some("Keep system D3 domain in Run mode regardless of the CPU sub-systems modes"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 11 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
            ],
        },
        FieldSet {
            name: "Cpucr",
            extends: None,
            description: Some("This register allows controlling CPU1 power."),
            bit_size: 32,
            fields: &[
                Field {
                    name: "pdds_d1",
                    description: Some(
                        "D1 domain Power Down Deepsleep selection. This bit allows CPU1 to define the Deepsleep mode for D1 domain.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 0 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pdds_d2",
                    description: Some(
                        "D2 domain Power Down Deepsleep. This bit allows CPU1 to define the Deepsleep mode for D2 domain.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 1 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "pdds_d3",
                    description: Some(
                        "System D3 domain Power Down Deepsleep. This bit allows CPU1 to define the Deepsleep mode for System D3 domain.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "hold2f",
                    description: Some(
                        "CPU2 on hold wakeup flag. This flag also generates a CPU1 interrupt. CPU1 has been woken up from a CPU2 wakeup source with CPU2 on hold. This flag is set by hardware and cleared only by a system reset or by setting the CPU1 CSSF bit.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 4 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "stopf",
                    description: Some(
                        "STOP flag This bit is set by hardware and cleared only by any reset or by setting the CPU1 CSSF bit.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 5 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sbf",
                    description: Some(
                        "System Standby flag This bit is set by hardware and cleared only by a POR (Power-on Reset) or by setting the CPU1 CSSF bit",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 6 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sbf_d1",
                    description: Some(
                        "D1 domain DStandby flag This bit is set by hardware and cleared by any system reset or by setting the CPU1 CSSF bit. Once set, this bit can be cleared only when the D1 domain is no longer in DStandby mode.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 7 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sbf_d2",
                    description: Some(
                        "D2 domain DStandby flag This bit is set by hardware and cleared by any system reset or by setting the CPU1 CSSF bit. Once set, this bit can be cleared only when the D2 domain is no longer in DStandby mode.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 8 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "cssf",
                    description: Some(
                        "Clear D1 domain CPU1 Standby, Stop and HOLD flags (always read as 0) This bit is cleared to 0 by hardware.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "hold2",
                    description: Some(
                        "Hold the CPU2 and allocated peripherals when exiting from Stop mode. Writing this bit to 0 releases the CPU2 and allocated peripherals.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 10 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "run_d3",
                    description: Some("Keep system D3 domain in Run mode regardless of the CPU sub-systems modes"),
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
                        "Flash low-power mode in DStop mode This bit allows to obtain the best trade-off between low-power consumption and restart time when exiting from DStop mode. When it is set, the Flash memory enters low-power mode when D1 domain is in DStop mode.",
                    ),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 9 }),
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
                    name: "vbatl",
                    description: Some("VBAT level monitoring versus low threshold"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 20 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "vbath",
                    description: Some("VBAT level monitoring versus high threshold"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 21 }),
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
                "Reset only by POR only, not reset by wakeup from Standby mode and RESET pad. The lower byte of this register is written once after POR and shall be written before changing VOS level or ck_sys clock frequency. No limitation applies to the upper bytes.Programming data corresponding to an invalid combination of SDLEVEL, SDEXTHP, SDEN, LDOEN and BYPASS bits (see Table9) will be ignored: data will not be written, the written-once mechanism will lock the register and any further write access will be ignored. The default supply configuration will be kept and the ACTVOSRDY bit in PWR control status register 1 (PWR_CSR1) will go on indicating invalid voltage levels. The system shall be power cycled before writing a new value.",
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
                    description: Some("SD converter Enable"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 2 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sdexthp",
                    description: Some("Step-down converter forced ON and in High Power MR mode"),
                    bit_offset: BitOffset::Regular(RegularBitOffset { offset: 3 }),
                    bit_size: 1,
                    array: None,
                    enumm: None,
                },
                Field {
                    name: "sdlevel",
                    description: Some("Step-down converter voltage output level selection"),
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
                    description: Some("SMPS step-down converter external supply ready"),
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
                        "Voltage levels ready bit for currently used VOS and SDLEVEL This bit is set to 1 by hardware when the voltage regulator and the SD converter are both disabled and Bypass mode is selected in PWR control register 3 (PWR_CR3).",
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
            ],
        },
        FieldSet {
            name: "D3cr",
            extends: None,
            description: Some(
                "This register allows controlling D3 domain power.Following reset VOSRDY will be read 1 by software",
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
                    name: "Scale1",
                    description: None,
                    value: 3,
                },
                EnumVariant {
                    name: "Scale2",
                    description: None,
                    value: 2,
                },
                EnumVariant {
                    name: "Scale3",
                    description: None,
                    value: 1,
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
