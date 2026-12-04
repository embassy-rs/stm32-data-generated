#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pwr {
    ptr: *mut u8,
}
unsafe impl Send for Pwr {}
unsafe impl Sync for Pwr {}
impl Pwr {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "CR1 register."]
    #[inline(always)]
    pub const fn cr1(self) -> crate::common::Reg<regs::Cr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "CR2 register."]
    #[inline(always)]
    pub const fn cr2(self) -> crate::common::Reg<regs::Cr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "CR3 register."]
    #[inline(always)]
    pub const fn cr3(self) -> crate::common::Reg<regs::Cr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "CR4 register."]
    #[inline(always)]
    pub const fn cr4(self) -> crate::common::Reg<regs::Cr4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "SR1 register."]
    #[inline(always)]
    pub const fn sr1(self) -> crate::common::Reg<regs::Sr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "SR2 register."]
    #[inline(always)]
    pub const fn sr2(self) -> crate::common::Reg<regs::Sr2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "CR5 register."]
    #[inline(always)]
    pub const fn cr5(self) -> crate::common::Reg<regs::Cr5, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "I/O port x pull-up control register (ports A, B). Applied when PWRC_CR1.APC is set."]
    #[inline(always)]
    pub const fn pucr(self, n: usize) -> crate::common::Reg<regs::Pcr, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize + n * 8usize) as _) }
    }
    #[doc = "I/O port x pull-down control register (ports A, B). Applied when PWRC_CR1.APC is set."]
    #[inline(always)]
    pub const fn pdcr(self, n: usize) -> crate::common::Reg<regs::Pcr, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize + n * 8usize) as _) }
    }
    #[doc = "CR6 register."]
    #[inline(always)]
    pub const fn cr6(self) -> crate::common::Reg<regs::Cr6, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "CR7 register."]
    #[inline(always)]
    pub const fn cr7(self) -> crate::common::Reg<regs::Cr7, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "SR3 register."]
    #[inline(always)]
    pub const fn sr3(self) -> crate::common::Reg<regs::Sr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Shutdown I/O wakeup enable register (STM32WB09 only)."]
    #[inline(always)]
    pub const fn sdwn_wuen(self) -> crate::common::Reg<regs::SdwnWuen, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "Shutdown I/O wakeup polarity register (STM32WB09 only)."]
    #[inline(always)]
    pub const fn sdwn_wupol(self) -> crate::common::Reg<regs::SdwnWupol, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "Shutdown I/O wakeup flag register (STM32WB09 only)."]
    #[inline(always)]
    pub const fn sdwn_wuf(self) -> crate::common::Reg<regs::SdwnWuf, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "DBGR register."]
    #[inline(always)]
    pub const fn dbgr(self) -> crate::common::Reg<regs::Dbgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
    #[doc = "EXTSRR register."]
    #[inline(always)]
    pub const fn extsrr(self) -> crate::common::Reg<regs::Extsrr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x88usize) as _) }
    }
    #[doc = "Trimming values register (STM32WB09 only)."]
    #[inline(always)]
    pub const fn trimr(self) -> crate::common::Reg<regs::Trimr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x90usize) as _) }
    }
    #[doc = "Software trimming values register (STM32WB09 only)."]
    #[inline(always)]
    pub const fn engtrim(self) -> crate::common::Reg<regs::Engtrim, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x94usize) as _) }
    }
}
pub mod regs {
    #[doc = "CR1 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr1(pub u32);
    impl Cr1 {
        #[doc = "LPMS Low Power Mode Selection Selection of the low power mode entered when CPU enters DEEP SLEEP mode and BLE is rdy2sleep."]
        #[must_use]
        #[inline(always)]
        pub const fn lpms(&self) -> super::vals::Lpms {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Lpms::from_bits(val as u8)
        }
        #[doc = "LPMS Low Power Mode Selection Selection of the low power mode entered when CPU enters DEEP SLEEP mode and BLE is rdy2sleep."]
        #[inline(always)]
        pub const fn set_lpms(&mut self, val: super::vals::Lpms) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "Enable BOR reset supervising during Shutdown mode. 0: no BOR is monitored during Shutdown mode, 1: BOR is monitored during Shutdown mode."]
        #[must_use]
        #[inline(always)]
        pub const fn ensdnbor(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Enable BOR reset supervising during Shutdown mode. 0: no BOR is monitored during Shutdown mode, 1: BOR is monitored during Shutdown mode."]
        #[inline(always)]
        pub const fn set_ensdnbor(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "IBIAS_RUN_AUTO: Enable automatic IBIAS control during RUN/DEEPSTOP mode. 0: IBIAS control is manual (and controlled by IBIAS_RUN_STATE register) 1: IBIAS control is automatic (default)."]
        #[must_use]
        #[inline(always)]
        pub const fn ibias_run_auto(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "IBIAS_RUN_AUTO: Enable automatic IBIAS control during RUN/DEEPSTOP mode. 0: IBIAS control is manual (and controlled by IBIAS_RUN_STATE register) 1: IBIAS control is automatic (default)."]
        #[inline(always)]
        pub const fn set_ibias_run_auto(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "IBIAS_RUN_STATE: Enable/Disable IBIAS during RUN mode when automatic mode is disabled. 0: IBIAS control is disabled (default). 1: IBIAS control is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn ibias_run_state(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "IBIAS_RUN_STATE: Enable/Disable IBIAS during RUN mode when automatic mode is disabled. 0: IBIAS control is disabled (default). 1: IBIAS control is enabled."]
        #[inline(always)]
        pub const fn set_ibias_run_state(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "APC Apply Pull-up and pull-down configuration from CPU."]
        #[must_use]
        #[inline(always)]
        pub const fn apc(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "APC Apply Pull-up and pull-down configuration from CPU."]
        #[inline(always)]
        pub const fn set_apc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ENBORH: enable BORH configuration. Undocumented in the reference manuals (bits 31:5 reserved there), from the SVD."]
        #[must_use]
        #[inline(always)]
        pub const fn enborh(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ENBORH: enable BORH configuration. Undocumented in the reference manuals (bits 31:5 reserved there), from the SVD."]
        #[inline(always)]
        pub const fn set_enborh(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "SELBORH\\[1:0\\]: BORH selection of Vbor threshold. Undocumented in the reference manuals (bits 31:5 reserved there), from the SVD."]
        #[must_use]
        #[inline(always)]
        pub const fn selborh(&self) -> super::vals::Selborh {
            let val = (self.0 >> 6usize) & 0x03;
            super::vals::Selborh::from_bits(val as u8)
        }
        #[doc = "SELBORH\\[1:0\\]: BORH selection of Vbor threshold. Undocumented in the reference manuals (bits 31:5 reserved there), from the SVD."]
        #[inline(always)]
        pub const fn set_selborh(&mut self, val: super::vals::Selborh) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
        }
        #[doc = "ENBORL: Enable BORL reset supervising during RUN mode. 0: No BORL is monitored during RUN mode. 1: BORL is monitored during RUN mode (a POR reset will happen if VDDIO goes below 1.6V during RUN mode) (default). Note: Enabling this feature prevents blocking the device if VDDIO goes below supported voltages during RUN. Undocumented in the reference manuals (bits 31:5 reserved there), from the SVD."]
        #[must_use]
        #[inline(always)]
        pub const fn enborl(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "ENBORL: Enable BORL reset supervising during RUN mode. 0: No BORL is monitored during RUN mode. 1: BORL is monitored during RUN mode (a POR reset will happen if VDDIO goes below 1.6V during RUN mode) (default). Note: Enabling this feature prevents blocking the device if VDDIO goes below supported voltages during RUN. Undocumented in the reference manuals (bits 31:5 reserved there), from the SVD."]
        #[inline(always)]
        pub const fn set_enborl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for Cr1 {
        #[inline(always)]
        fn default() -> Cr1 {
            Cr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr1")
                .field("lpms", &self.lpms())
                .field("ensdnbor", &self.ensdnbor())
                .field("ibias_run_auto", &self.ibias_run_auto())
                .field("ibias_run_state", &self.ibias_run_state())
                .field("apc", &self.apc())
                .field("enborh", &self.enborh())
                .field("selborh", &self.selborh())
                .field("enborl", &self.enborl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr1 {{ lpms: {:?}, ensdnbor: {=bool:?}, ibias_run_auto: {=bool:?}, ibias_run_state: {=bool:?}, apc: {=bool:?}, enborh: {=bool:?}, selborh: {:?}, enborl: {=bool:?} }}",
                self.lpms(),
                self.ensdnbor(),
                self.ibias_run_auto(),
                self.ibias_run_state(),
                self.apc(),
                self.enborh(),
                self.selborh(),
                self.enborl()
            )
        }
    }
    #[doc = "CR2 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr2(pub u32);
    impl Cr2 {
        #[doc = "PVDE Programmable Voltage Detector Enable When this bit is set the Power Voltage Detector is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn pvde(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "PVDE Programmable Voltage Detector Enable When this bit is set the Power Voltage Detector is enabled."]
        #[inline(always)]
        pub const fn set_pvde(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Programmable voltage detector level selection."]
        #[must_use]
        #[inline(always)]
        pub const fn pvdls(&self) -> super::vals::Pvdls {
            let val = (self.0 >> 1usize) & 0x07;
            super::vals::Pvdls::from_bits(val as u8)
        }
        #[doc = "Programmable voltage detector level selection."]
        #[inline(always)]
        pub const fn set_pvdls(&mut self, val: super::vals::Pvdls) {
            self.0 = (self.0 & !(0x07 << 1usize)) | (((val.to_bits() as u32) & 0x07) << 1usize);
        }
        #[doc = "DBGRET: PA2 and PA3 retention enable after DEEPSTOP 0: PA2, PA3 don't retain their status exiting from DEEPSTOP. (default) 1: PA2, PA3 retain their status exiting from DEEPSTOP."]
        #[must_use]
        #[inline(always)]
        pub const fn dbgret(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "DBGRET: PA2 and PA3 retention enable after DEEPSTOP 0: PA2, PA3 don't retain their status exiting from DEEPSTOP. (default) 1: PA2, PA3 retain their status exiting from DEEPSTOP."]
        #[inline(always)]
        pub const fn set_dbgret(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Enables the RAM1 bank retention in Deepstop mode."]
        #[must_use]
        #[inline(always)]
        pub const fn ramret1(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Enables the RAM1 bank retention in Deepstop mode."]
        #[inline(always)]
        pub const fn set_ramret1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Enables the RAM2 bank retention in Deepstop mode (STM32WB09 only)."]
        #[must_use]
        #[inline(always)]
        pub const fn ramret2(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Enables the RAM2 bank retention in Deepstop mode (STM32WB09 only)."]
        #[inline(always)]
        pub const fn set_ramret2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Enables the RAM3 bank retention in Deepstop mode (STM32WB09 only)."]
        #[must_use]
        #[inline(always)]
        pub const fn ramret3(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Enables the RAM3 bank retention in Deepstop mode (STM32WB09 only)."]
        #[inline(always)]
        pub const fn set_ramret3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "GPIORET: GPIO retention enable. 0: GPIO don't retain their status during DEEPSTOP and exiting from DEEPSTOP (default) 1: GPIO retain their status during DEEPSTOP and exiting from DEEPSTOP. Note: it's mandatory to ensure this bit is set before entering DEEPSTOP unless DBRG.DEEPSTOP2 bit is set."]
        #[must_use]
        #[inline(always)]
        pub const fn gpioret(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "GPIORET: GPIO retention enable. 0: GPIO don't retain their status during DEEPSTOP and exiting from DEEPSTOP (default) 1: GPIO retain their status during DEEPSTOP and exiting from DEEPSTOP. Note: it's mandatory to ensure this bit is set before entering DEEPSTOP unless DBRG.DEEPSTOP2 bit is set."]
        #[inline(always)]
        pub const fn set_gpioret(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for Cr2 {
        #[inline(always)]
        fn default() -> Cr2 {
            Cr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr2")
                .field("pvde", &self.pvde())
                .field("pvdls", &self.pvdls())
                .field("dbgret", &self.dbgret())
                .field("ramret1", &self.ramret1())
                .field("ramret2", &self.ramret2())
                .field("ramret3", &self.ramret3())
                .field("gpioret", &self.gpioret())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr2 {{ pvde: {=bool:?}, pvdls: {:?}, dbgret: {=bool:?}, ramret1: {=bool:?}, ramret2: {=bool:?}, ramret3: {=bool:?}, gpioret: {=bool:?} }}",
                self.pvde(),
                self.pvdls(),
                self.dbgret(),
                self.ramret1(),
                self.ramret2(),
                self.ramret3(),
                self.gpioret()
            )
        }
    }
    #[doc = "CR3 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr3(pub u32);
    impl Cr3 {
        #[doc = "EWU0 Enable WakeUp line 0 (PB0) When this bit is set the wakeup line 0 is enabled and a rising or falling edge on wakeup line 0 will trigger a CPU wakeup event depending on CR4.WP0 bit."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "EWU0 Enable WakeUp line 0 (PB0) When this bit is set the wakeup line 0 is enabled and a rising or falling edge on wakeup line 0 will trigger a CPU wakeup event depending on CR4.WP0 bit."]
        #[inline(always)]
        pub const fn set_ewu0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "EWU1 Enable WakeUp line 1 (PB1) When this bit is set the wakeup line 1 is enabled and a rising or falling edge on wakeup line 1 will trigger a CPU wakeup event depending on CR4.WP1 bit."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "EWU1 Enable WakeUp line 1 (PB1) When this bit is set the wakeup line 1 is enabled and a rising or falling edge on wakeup line 1 will trigger a CPU wakeup event depending on CR4.WP1 bit."]
        #[inline(always)]
        pub const fn set_ewu1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "EWU2 Enable WakeUp line 2 (PB2) When this bit is set the wakeup line 2 is enabled and a rising or falling edge on wakeup line 2 will trigger a CPU wakeup event depending on CR4.WP2 bit."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu2(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "EWU2 Enable WakeUp line 2 (PB2) When this bit is set the wakeup line 2 is enabled and a rising or falling edge on wakeup line 2 will trigger a CPU wakeup event depending on CR4.WP2 bit."]
        #[inline(always)]
        pub const fn set_ewu2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "EWU3 Enable WakeUp line 3 (PB3) When this bit is set the wakeup line 3 is enabled and a rising or falling edge on wakeup line 3 will trigger a CPU wakeup event depending on CR4.WP3 bit."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu3(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "EWU3 Enable WakeUp line 3 (PB3) When this bit is set the wakeup line 3 is enabled and a rising or falling edge on wakeup line 3 will trigger a CPU wakeup event depending on CR4.WP3 bit."]
        #[inline(always)]
        pub const fn set_ewu3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "EWU4 Enable WakeUp line 4 (PB4) When this bit is set the wakeup line 4 is enabled and a rising or falling edge on wakeup line 4 will trigger a CPU wakeup event depending on CR4.WP4 bit."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu4(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "EWU4 Enable WakeUp line 4 (PB4) When this bit is set the wakeup line 4 is enabled and a rising or falling edge on wakeup line 4 will trigger a CPU wakeup event depending on CR4.WP4 bit."]
        #[inline(always)]
        pub const fn set_ewu4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "EWU5 Enable WakeUp line 5 (PB5) When this bit is set the wakeup line 5 is enabled and a rising or falling edge on wakeup line 5 will trigger a CPU wakeup event depending on CR4.WP5 bit."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu5(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "EWU5 Enable WakeUp line 5 (PB5) When this bit is set the wakeup line 5 is enabled and a rising or falling edge on wakeup line 5 will trigger a CPU wakeup event depending on CR4.WP5 bit."]
        #[inline(always)]
        pub const fn set_ewu5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "EWU6 Enable WakeUp line 6 (PB6) When this bit is set the wakeup line 6 is enabled and a rising or falling edge on wakeup line 6 will trigger a CPU wakeup event depending on CR4.WP6 bit."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu6(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "EWU6 Enable WakeUp line 6 (PB6) When this bit is set the wakeup line 6 is enabled and a rising or falling edge on wakeup line 6 will trigger a CPU wakeup event depending on CR4.WP6 bit."]
        #[inline(always)]
        pub const fn set_ewu6(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "EWU7 Enable WakeUp line 7 (PB7) When this bit is set the wakeup line 7 is enabled and a rising or falling edge on wakeup line 7 will trigger a CPU wakeup event depending on CR4.WP7 bit."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu7(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "EWU7 Enable WakeUp line 7 (PB7) When this bit is set the wakeup line 7 is enabled and a rising or falling edge on wakeup line 7 will trigger a CPU wakeup event depending on CR4.WP7 bit."]
        #[inline(always)]
        pub const fn set_ewu7(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "EWU8 Enable WakeUp line 8 (PA8) When this bit is set the wakeup line 8 is enabled and a rising or falling edge on wakeup line 8 will trigger a CPU wakeup event depending on CR4.WP8 bit."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu8(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "EWU8 Enable WakeUp line 8 (PA8) When this bit is set the wakeup line 8 is enabled and a rising or falling edge on wakeup line 8 will trigger a CPU wakeup event depending on CR4.WP8 bit."]
        #[inline(always)]
        pub const fn set_ewu8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "EWU9 Enable WakeUp line 9 (PA9) When this bit is set the wakeup line 9 is enabled and a rising or falling edge on wakeup line 9 will trigger a CPU wakeup event depending on CR4.WP9 bit."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu9(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "EWU9 Enable WakeUp line 9 (PA9) When this bit is set the wakeup line 9 is enabled and a rising or falling edge on wakeup line 9 will trigger a CPU wakeup event depending on CR4.WP9 bit."]
        #[inline(always)]
        pub const fn set_ewu9(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "EWU10 Enable WakeUp line 10 (PA10) When this bit is set the wakeup line 10 is enabled and a rising or falling edge on wakeup line 10 will trigger a CPU wakeup event depending on CR4.WP10 bit."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu10(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "EWU10 Enable WakeUp line 10 (PA10) When this bit is set the wakeup line 10 is enabled and a rising or falling edge on wakeup line 10 will trigger a CPU wakeup event depending on CR4.WP10 bit."]
        #[inline(always)]
        pub const fn set_ewu10(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "EWU11 Enable WakeUp line 11 (PA11) When this bit is set the wakeup line 11 is enabled and a rising or falling edge on wakeup line 11 will trigger a CPU wakeup event depending on CR4.WP11 bit."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu11(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "EWU11 Enable WakeUp line 11 (PA11) When this bit is set the wakeup line 11 is enabled and a rising or falling edge on wakeup line 11 will trigger a CPU wakeup event depending on CR4.WP11 bit."]
        #[inline(always)]
        pub const fn set_ewu11(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "EWBLE: Enable wakeup on BLE event. 0: Wakeup on BLE line is disabled (default). 1: Wakeup on BLE line is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn ewble(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "EWBLE: Enable wakeup on BLE event. 0: Wakeup on BLE line is disabled (default). 1: Wakeup on BLE line is enabled."]
        #[inline(always)]
        pub const fn set_ewble(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "EWBLEHCPU: Enable wakeup on BLE Host CPU event. 0: Wakeup on BLE Host CPU line is disabled (default). 1: Wakeup on BLE Host CPU line is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn ewblehcpu(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "EWBLEHCPU: Enable wakeup on BLE Host CPU event. 0: Wakeup on BLE Host CPU line is disabled (default). 1: Wakeup on BLE Host CPU line is enabled."]
        #[inline(always)]
        pub const fn set_ewblehcpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "EIWL2: Enable wakeup on Internal event (LPUART). 0: Wakeup on internal line is disabled (default). 1: Wakeup on internal line is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn eiwl2(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "EIWL2: Enable wakeup on Internal event (LPUART). 0: Wakeup on internal line is disabled (default). 1: Wakeup on internal line is enabled."]
        #[inline(always)]
        pub const fn set_eiwl2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "EIWL: Enable wakeup on Internal event (RTC). 0: Wakeup on internal line is disabled (default). 1: Wakeup on internal line is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn eiwl(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "EIWL: Enable wakeup on Internal event (RTC). 0: Wakeup on internal line is disabled (default). 1: Wakeup on internal line is enabled."]
        #[inline(always)]
        pub const fn set_eiwl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Cr3 {
        #[inline(always)]
        fn default() -> Cr3 {
            Cr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr3")
                .field("ewu0", &self.ewu0())
                .field("ewu1", &self.ewu1())
                .field("ewu2", &self.ewu2())
                .field("ewu3", &self.ewu3())
                .field("ewu4", &self.ewu4())
                .field("ewu5", &self.ewu5())
                .field("ewu6", &self.ewu6())
                .field("ewu7", &self.ewu7())
                .field("ewu8", &self.ewu8())
                .field("ewu9", &self.ewu9())
                .field("ewu10", &self.ewu10())
                .field("ewu11", &self.ewu11())
                .field("ewble", &self.ewble())
                .field("ewblehcpu", &self.ewblehcpu())
                .field("eiwl2", &self.eiwl2())
                .field("eiwl", &self.eiwl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr3 {{ ewu0: {=bool:?}, ewu1: {=bool:?}, ewu2: {=bool:?}, ewu3: {=bool:?}, ewu4: {=bool:?}, ewu5: {=bool:?}, ewu6: {=bool:?}, ewu7: {=bool:?}, ewu8: {=bool:?}, ewu9: {=bool:?}, ewu10: {=bool:?}, ewu11: {=bool:?}, ewble: {=bool:?}, ewblehcpu: {=bool:?}, eiwl2: {=bool:?}, eiwl: {=bool:?} }}",
                self.ewu0(),
                self.ewu1(),
                self.ewu2(),
                self.ewu3(),
                self.ewu4(),
                self.ewu5(),
                self.ewu6(),
                self.ewu7(),
                self.ewu8(),
                self.ewu9(),
                self.ewu10(),
                self.ewu11(),
                self.ewble(),
                self.ewblehcpu(),
                self.eiwl2(),
                self.eiwl()
            )
        }
    }
    #[doc = "CR4 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr4(pub u32);
    impl Cr4 {
        #[doc = "WUP0 Wake-up Line Polarity 0 (PB0) This bit defines the polarity used for event detection on external wake-up line 0."]
        #[must_use]
        #[inline(always)]
        pub const fn wup0(&self) -> super::vals::Wup {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "WUP0 Wake-up Line Polarity 0 (PB0) This bit defines the polarity used for event detection on external wake-up line 0."]
        #[inline(always)]
        pub const fn set_wup0(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "WUP1 Wake-up Line Polarity 1 (PB1) This bit defines the polarity used for event detection on external wake-up line 1."]
        #[must_use]
        #[inline(always)]
        pub const fn wup1(&self) -> super::vals::Wup {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "WUP1 Wake-up Line Polarity 1 (PB1) This bit defines the polarity used for event detection on external wake-up line 1."]
        #[inline(always)]
        pub const fn set_wup1(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
        #[doc = "WUP2 Wake-up Line Polarity 2 (PB2) This bit defines the polarity used for event detection on external wake-up line 2."]
        #[must_use]
        #[inline(always)]
        pub const fn wup2(&self) -> super::vals::Wup {
            let val = (self.0 >> 2usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "WUP2 Wake-up Line Polarity 2 (PB2) This bit defines the polarity used for event detection on external wake-up line 2."]
        #[inline(always)]
        pub const fn set_wup2(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
        }
        #[doc = "WUP3 Wake-up Line Polarity 3 (PB3) This bit defines the polarity used for event detection on external wake-up line 3."]
        #[must_use]
        #[inline(always)]
        pub const fn wup3(&self) -> super::vals::Wup {
            let val = (self.0 >> 3usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "WUP3 Wake-up Line Polarity 3 (PB3) This bit defines the polarity used for event detection on external wake-up line 3."]
        #[inline(always)]
        pub const fn set_wup3(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
        }
        #[doc = "WUP4 Wake-up Line Polarity 4 (PB4) This bit defines the polarity used for event detection on external wake-up line 4."]
        #[must_use]
        #[inline(always)]
        pub const fn wup4(&self) -> super::vals::Wup {
            let val = (self.0 >> 4usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "WUP4 Wake-up Line Polarity 4 (PB4) This bit defines the polarity used for event detection on external wake-up line 4."]
        #[inline(always)]
        pub const fn set_wup4(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val.to_bits() as u32) & 0x01) << 4usize);
        }
        #[doc = "WUP5 Wake-up Line Polarity 5 (PB5) This bit defines the polarity used for event detection on external wake-up line 5."]
        #[must_use]
        #[inline(always)]
        pub const fn wup5(&self) -> super::vals::Wup {
            let val = (self.0 >> 5usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "WUP5 Wake-up Line Polarity 5 (PB5) This bit defines the polarity used for event detection on external wake-up line 5."]
        #[inline(always)]
        pub const fn set_wup5(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
        }
        #[doc = "WUP6 Wake-up Line Polarity 6 (PB6) This bit defines the polarity used for event detection on external wake-up line 6."]
        #[must_use]
        #[inline(always)]
        pub const fn wup6(&self) -> super::vals::Wup {
            let val = (self.0 >> 6usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "WUP6 Wake-up Line Polarity 6 (PB6) This bit defines the polarity used for event detection on external wake-up line 6."]
        #[inline(always)]
        pub const fn set_wup6(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
        }
        #[doc = "WUP7 Wake-up Line Polarity 7 (PB7) This bit defines the polarity used for event detection on external wake-up line 7."]
        #[must_use]
        #[inline(always)]
        pub const fn wup7(&self) -> super::vals::Wup {
            let val = (self.0 >> 7usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "WUP7 Wake-up Line Polarity 7 (PB7) This bit defines the polarity used for event detection on external wake-up line 7."]
        #[inline(always)]
        pub const fn set_wup7(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
        }
        #[doc = "WUP8 Wake-up Line Polarity 8 (PA8) This bit defines the polarity used for event detection on external wake-up line 8."]
        #[must_use]
        #[inline(always)]
        pub const fn wup8(&self) -> super::vals::Wup {
            let val = (self.0 >> 8usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "WUP8 Wake-up Line Polarity 8 (PA8) This bit defines the polarity used for event detection on external wake-up line 8."]
        #[inline(always)]
        pub const fn set_wup8(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
        }
        #[doc = "WUP9 Wake-up Line Polarity 9 (PA9) This bit defines the polarity used for event detection on external wake-up line 9."]
        #[must_use]
        #[inline(always)]
        pub const fn wup9(&self) -> super::vals::Wup {
            let val = (self.0 >> 9usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "WUP9 Wake-up Line Polarity 9 (PA9) This bit defines the polarity used for event detection on external wake-up line 9."]
        #[inline(always)]
        pub const fn set_wup9(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
        }
        #[doc = "WUP10 Wake-up Line Polarity 10 (PA10) This bit defines the polarity used for event detection on external wake-up line 10."]
        #[must_use]
        #[inline(always)]
        pub const fn wup10(&self) -> super::vals::Wup {
            let val = (self.0 >> 10usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "WUP10 Wake-up Line Polarity 10 (PA10) This bit defines the polarity used for event detection on external wake-up line 10."]
        #[inline(always)]
        pub const fn set_wup10(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
        }
        #[doc = "WUP11 Wake-up Line Polarity 11 (PA11) This bit defines the polarity used for event detection on external wake-up line 11."]
        #[must_use]
        #[inline(always)]
        pub const fn wup11(&self) -> super::vals::Wup {
            let val = (self.0 >> 11usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "WUP11 Wake-up Line Polarity 11 (PA11) This bit defines the polarity used for event detection on external wake-up line 11."]
        #[inline(always)]
        pub const fn set_wup11(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Cr4 {
        #[inline(always)]
        fn default() -> Cr4 {
            Cr4(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr4 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr4")
                .field("wup0", &self.wup0())
                .field("wup1", &self.wup1())
                .field("wup2", &self.wup2())
                .field("wup3", &self.wup3())
                .field("wup4", &self.wup4())
                .field("wup5", &self.wup5())
                .field("wup6", &self.wup6())
                .field("wup7", &self.wup7())
                .field("wup8", &self.wup8())
                .field("wup9", &self.wup9())
                .field("wup10", &self.wup10())
                .field("wup11", &self.wup11())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr4 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr4 {{ wup0: {:?}, wup1: {:?}, wup2: {:?}, wup3: {:?}, wup4: {:?}, wup5: {:?}, wup6: {:?}, wup7: {:?}, wup8: {:?}, wup9: {:?}, wup10: {:?}, wup11: {:?} }}",
                self.wup0(),
                self.wup1(),
                self.wup2(),
                self.wup3(),
                self.wup4(),
                self.wup5(),
                self.wup6(),
                self.wup7(),
                self.wup8(),
                self.wup9(),
                self.wup10(),
                self.wup11()
            )
        }
    }
    #[doc = "CR5 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr5(pub u32);
    impl Cr5 {
        #[doc = "SMPSLVL\\[3:0\\]
SMPS Output Level Voltage Selection Select the SMPS output voltage with a granularity of 50mV. Default = '0100' (1.4V) Vout = 1.2 + 0.05*SMPSOUT (V)."]
        #[must_use]
        #[inline(always)]
        pub const fn smpslvl(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "SMPSLVL\\[3:0\\]
SMPS Output Level Voltage Selection Select the SMPS output voltage with a granularity of 50mV. Default = '0100' (1.4V) Vout = 1.2 + 0.05*SMPSOUT (V)."]
        #[inline(always)]
        pub const fn set_smpslvl(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "SMPSBOMSEL: SMPS BOM Selection:."]
        #[must_use]
        #[inline(always)]
        pub const fn smpsbomsel(&self) -> super::vals::Smpsbomsel {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Smpsbomsel::from_bits(val as u8)
        }
        #[doc = "SMPSBOMSEL: SMPS BOM Selection:."]
        #[inline(always)]
        pub const fn set_smpsbomsel(&mut self, val: super::vals::Smpsbomsel) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "SMPSFB Force ready check When this bit is set, the SMPS FSM will consider the SMPS ready. Undocumented in the reference manuals (bits 7:6 reserved there), from the SVD."]
        #[must_use]
        #[inline(always)]
        pub const fn smpsfrdy(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "SMPSFB Force ready check When this bit is set, the SMPS FSM will consider the SMPS ready. Undocumented in the reference manuals (bits 7:6 reserved there), from the SVD."]
        #[inline(always)]
        pub const fn set_smpsfrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "SMPSLPOPEN: In Low Power mode SMPS is in OPEN mode (instead of PRECHARGE mode). When this bit is set, when the chip is in Low power mode the SMPS regulator will be disabled (HZ) Documentation needed."]
        #[must_use]
        #[inline(always)]
        pub const fn smpslpopen(&self) -> super::vals::Smpslpopen {
            let val = (self.0 >> 8usize) & 0x01;
            super::vals::Smpslpopen::from_bits(val as u8)
        }
        #[doc = "SMPSLPOPEN: In Low Power mode SMPS is in OPEN mode (instead of PRECHARGE mode). When this bit is set, when the chip is in Low power mode the SMPS regulator will be disabled (HZ) Documentation needed."]
        #[inline(always)]
        pub const fn set_smpslpopen(&mut self, val: super::vals::Smpslpopen) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
        }
        #[doc = "SMPSFB Force SMPS Regulator in bypass mode When this bit is set, the SMPS regulator will be forced to operate in precharge mode. the actual state of SMPS can be observed thanks to the replica SR2.SMPSBYPR."]
        #[must_use]
        #[inline(always)]
        pub const fn smpsfbyp(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "SMPSFB Force SMPS Regulator in bypass mode When this bit is set, the SMPS regulator will be forced to operate in precharge mode. the actual state of SMPS can be observed thanks to the replica SR2.SMPSBYPR."]
        #[inline(always)]
        pub const fn set_smpsfbyp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "NOSMPS: No SMPS Mode When this bit is set, the SMPS regulator will be disabled. Note that this configuration should be used only when SMPS_FB pad is directly connected to VBATT or Vext, without L/C BOM."]
        #[must_use]
        #[inline(always)]
        pub const fn nosmps(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "NOSMPS: No SMPS Mode When this bit is set, the SMPS regulator will be disabled. Note that this configuration should be used only when SMPS_FB pad is directly connected to VBATT or Vext, without L/C BOM."]
        #[inline(always)]
        pub const fn set_nosmps(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "SMPS_ENA_DCM: enable discontinuous conduction mode."]
        #[must_use]
        #[inline(always)]
        pub const fn smps_ena_dcm(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "SMPS_ENA_DCM: enable discontinuous conduction mode."]
        #[inline(always)]
        pub const fn set_smps_ena_dcm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "CLKDETR_DISABLE: disable SMPS clock detection The SMPS clock detection enables an automatic SMPS bypass switching in case of unwanted loss of SMPS clock."]
        #[must_use]
        #[inline(always)]
        pub const fn clkdetr_disable(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "CLKDETR_DISABLE: disable SMPS clock detection The SMPS clock detection enables an automatic SMPS bypass switching in case of unwanted loss of SMPS clock."]
        #[inline(always)]
        pub const fn set_clkdetr_disable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "SMPS_PRECH_CUR_SEL\\[1:0\\]
Selection for SMPS PRECHARGE limit current."]
        #[must_use]
        #[inline(always)]
        pub const fn smps_prech_cur_sel(&self) -> super::vals::SmpsPrechCurSel {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::SmpsPrechCurSel::from_bits(val as u8)
        }
        #[doc = "SMPS_PRECH_CUR_SEL\\[1:0\\]
Selection for SMPS PRECHARGE limit current."]
        #[inline(always)]
        pub const fn set_smps_prech_cur_sel(&mut self, val: super::vals::SmpsPrechCurSel) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
    }
    impl Default for Cr5 {
        #[inline(always)]
        fn default() -> Cr5 {
            Cr5(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr5 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr5")
                .field("smpslvl", &self.smpslvl())
                .field("smpsbomsel", &self.smpsbomsel())
                .field("smpsfrdy", &self.smpsfrdy())
                .field("smpslpopen", &self.smpslpopen())
                .field("smpsfbyp", &self.smpsfbyp())
                .field("nosmps", &self.nosmps())
                .field("smps_ena_dcm", &self.smps_ena_dcm())
                .field("clkdetr_disable", &self.clkdetr_disable())
                .field("smps_prech_cur_sel", &self.smps_prech_cur_sel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr5 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr5 {{ smpslvl: {=u8:?}, smpsbomsel: {:?}, smpsfrdy: {=bool:?}, smpslpopen: {:?}, smpsfbyp: {=bool:?}, nosmps: {=bool:?}, smps_ena_dcm: {=bool:?}, clkdetr_disable: {=bool:?}, smps_prech_cur_sel: {:?} }}",
                self.smpslvl(),
                self.smpsbomsel(),
                self.smpsfrdy(),
                self.smpslpopen(),
                self.smpsfbyp(),
                self.nosmps(),
                self.smps_ena_dcm(),
                self.clkdetr_disable(),
                self.smps_prech_cur_sel()
            )
        }
    }
    #[doc = "CR6 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr6(pub u32);
    impl Cr6 {
        #[doc = "Enable wakeup on PA0 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu12(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable wakeup on PA0 I/O event."]
        #[inline(always)]
        pub const fn set_ewu12(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Enable wakeup on PA1 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu13(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Enable wakeup on PA1 I/O event."]
        #[inline(always)]
        pub const fn set_ewu13(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Enable wakeup on PA2 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu14(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Enable wakeup on PA2 I/O event."]
        #[inline(always)]
        pub const fn set_ewu14(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Enable wakeup on PA3 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu15(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Enable wakeup on PA3 I/O event."]
        #[inline(always)]
        pub const fn set_ewu15(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Enable wakeup on PB12 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu16(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Enable wakeup on PB12 I/O event."]
        #[inline(always)]
        pub const fn set_ewu16(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Enable wakeup on PB13 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu17(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Enable wakeup on PB13 I/O event."]
        #[inline(always)]
        pub const fn set_ewu17(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Enable wakeup on PB14 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu18(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Enable wakeup on PB14 I/O event."]
        #[inline(always)]
        pub const fn set_ewu18(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Enable wakeup on PB15 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn ewu19(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Enable wakeup on PB15 I/O event."]
        #[inline(always)]
        pub const fn set_ewu19(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for Cr6 {
        #[inline(always)]
        fn default() -> Cr6 {
            Cr6(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr6 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr6")
                .field("ewu12", &self.ewu12())
                .field("ewu13", &self.ewu13())
                .field("ewu14", &self.ewu14())
                .field("ewu15", &self.ewu15())
                .field("ewu16", &self.ewu16())
                .field("ewu17", &self.ewu17())
                .field("ewu18", &self.ewu18())
                .field("ewu19", &self.ewu19())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr6 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr6 {{ ewu12: {=bool:?}, ewu13: {=bool:?}, ewu14: {=bool:?}, ewu15: {=bool:?}, ewu16: {=bool:?}, ewu17: {=bool:?}, ewu18: {=bool:?}, ewu19: {=bool:?} }}",
                self.ewu12(),
                self.ewu13(),
                self.ewu14(),
                self.ewu15(),
                self.ewu16(),
                self.ewu17(),
                self.ewu18(),
                self.ewu19()
            )
        }
    }
    #[doc = "CR7 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr7(pub u32);
    impl Cr7 {
        #[doc = "Wakeup polarity for PA0 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn wup12(&self) -> super::vals::Wup {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "Wakeup polarity for PA0 I/O event."]
        #[inline(always)]
        pub const fn set_wup12(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "Wakeup polarity for PA1 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn wup13(&self) -> super::vals::Wup {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "Wakeup polarity for PA1 I/O event."]
        #[inline(always)]
        pub const fn set_wup13(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
        #[doc = "Wakeup polarity for PA2 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn wup14(&self) -> super::vals::Wup {
            let val = (self.0 >> 2usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "Wakeup polarity for PA2 I/O event."]
        #[inline(always)]
        pub const fn set_wup14(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
        }
        #[doc = "Wakeup polarity for PA3 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn wup15(&self) -> super::vals::Wup {
            let val = (self.0 >> 3usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "Wakeup polarity for PA3 I/O event."]
        #[inline(always)]
        pub const fn set_wup15(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
        }
        #[doc = "Wakeup polarity for PB12 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn wup16(&self) -> super::vals::Wup {
            let val = (self.0 >> 4usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "Wakeup polarity for PB12 I/O event."]
        #[inline(always)]
        pub const fn set_wup16(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val.to_bits() as u32) & 0x01) << 4usize);
        }
        #[doc = "Wakeup polarity for PB13 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn wup17(&self) -> super::vals::Wup {
            let val = (self.0 >> 5usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "Wakeup polarity for PB13 I/O event."]
        #[inline(always)]
        pub const fn set_wup17(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val.to_bits() as u32) & 0x01) << 5usize);
        }
        #[doc = "Wakeup polarity for PB14 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn wup18(&self) -> super::vals::Wup {
            let val = (self.0 >> 6usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "Wakeup polarity for PB14 I/O event."]
        #[inline(always)]
        pub const fn set_wup18(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
        }
        #[doc = "Wakeup polarity for PB15 I/O event."]
        #[must_use]
        #[inline(always)]
        pub const fn wup19(&self) -> super::vals::Wup {
            let val = (self.0 >> 7usize) & 0x01;
            super::vals::Wup::from_bits(val as u8)
        }
        #[doc = "Wakeup polarity for PB15 I/O event."]
        #[inline(always)]
        pub const fn set_wup19(&mut self, val: super::vals::Wup) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
        }
    }
    impl Default for Cr7 {
        #[inline(always)]
        fn default() -> Cr7 {
            Cr7(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr7 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr7")
                .field("wup12", &self.wup12())
                .field("wup13", &self.wup13())
                .field("wup14", &self.wup14())
                .field("wup15", &self.wup15())
                .field("wup16", &self.wup16())
                .field("wup17", &self.wup17())
                .field("wup18", &self.wup18())
                .field("wup19", &self.wup19())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr7 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr7 {{ wup12: {:?}, wup13: {:?}, wup14: {:?}, wup15: {:?}, wup16: {:?}, wup17: {:?}, wup18: {:?}, wup19: {:?} }}",
                self.wup12(),
                self.wup13(),
                self.wup14(),
                self.wup15(),
                self.wup16(),
                self.wup17(),
                self.wup18(),
                self.wup19()
            )
        }
    }
    #[doc = "DBGR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dbgr(pub u32);
    impl Dbgr {
        #[doc = "DEEPSTOP2: DEEPSTOP2 low power saving emulation enable. 0: normal DEEPSTOP will be applied 1: DEEPSTOP2 (debugger features not lost) will be applied instead of DEEPSTOP."]
        #[must_use]
        #[inline(always)]
        pub const fn deepstop2(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DEEPSTOP2: DEEPSTOP2 low power saving emulation enable. 0: normal DEEPSTOP will be applied 1: DEEPSTOP2 (debugger features not lost) will be applied instead of DEEPSTOP."]
        #[inline(always)]
        pub const fn set_deepstop2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Disable SMPS PRECHARGE during Deepstop (debug only)."]
        #[must_use]
        #[inline(always)]
        pub const fn dis_prech(&self) -> super::vals::DisPrech {
            let val = (self.0 >> 13usize) & 0x07;
            super::vals::DisPrech::from_bits(val as u8)
        }
        #[doc = "Disable SMPS PRECHARGE during Deepstop (debug only)."]
        #[inline(always)]
        pub const fn set_dis_prech(&mut self, val: super::vals::DisPrech) {
            self.0 = (self.0 & !(0x07 << 13usize)) | (((val.to_bits() as u32) & 0x07) << 13usize);
        }
    }
    impl Default for Dbgr {
        #[inline(always)]
        fn default() -> Dbgr {
            Dbgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dbgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dbgr")
                .field("deepstop2", &self.deepstop2())
                .field("dis_prech", &self.dis_prech())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dbgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dbgr {{ deepstop2: {=bool:?}, dis_prech: {:?} }}",
                self.deepstop2(),
                self.dis_prech()
            )
        }
    }
    #[doc = "Software trimming values register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Engtrim(pub u32);
    impl Engtrim {
        #[doc = "RFD_REG_TRIM software overwrite enable."]
        #[must_use]
        #[inline(always)]
        pub const fn trimrfdregen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "RFD_REG_TRIM software overwrite enable."]
        #[inline(always)]
        pub const fn set_trimrfdregen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "RF LDO trimming chosen by the software."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_reg_trim(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x0f;
            val as u8
        }
        #[doc = "RF LDO trimming chosen by the software."]
        #[inline(always)]
        pub const fn set_rfd_reg_trim(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 1usize)) | (((val as u32) & 0x0f) << 1usize);
        }
        #[doc = "TRIM_MR software overwrite enable."]
        #[must_use]
        #[inline(always)]
        pub const fn trimmren(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "TRIM_MR software overwrite enable."]
        #[inline(always)]
        pub const fn set_trimmren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Main regulator voltage trimming chosen by the software."]
        #[must_use]
        #[inline(always)]
        pub const fn trim_mr(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x0f;
            val as u8
        }
        #[doc = "Main regulator voltage trimming chosen by the software."]
        #[inline(always)]
        pub const fn set_trim_mr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 6usize)) | (((val as u32) & 0x0f) << 6usize);
        }
        #[doc = "SMPS_TRIM software overwrite enable."]
        #[must_use]
        #[inline(always)]
        pub const fn smpstrimen(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "SMPS_TRIM software overwrite enable."]
        #[inline(always)]
        pub const fn set_smpstrimen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "SMPS output voltage trimming chosen by the software."]
        #[must_use]
        #[inline(always)]
        pub const fn smps_trim(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x07;
            val as u8
        }
        #[doc = "SMPS output voltage trimming chosen by the software."]
        #[inline(always)]
        pub const fn set_smps_trim(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 11usize)) | (((val as u32) & 0x07) << 11usize);
        }
    }
    impl Default for Engtrim {
        #[inline(always)]
        fn default() -> Engtrim {
            Engtrim(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Engtrim {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Engtrim")
                .field("trimrfdregen", &self.trimrfdregen())
                .field("rfd_reg_trim", &self.rfd_reg_trim())
                .field("trimmren", &self.trimmren())
                .field("trim_mr", &self.trim_mr())
                .field("smpstrimen", &self.smpstrimen())
                .field("smps_trim", &self.smps_trim())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Engtrim {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Engtrim {{ trimrfdregen: {=bool:?}, rfd_reg_trim: {=u8:?}, trimmren: {=bool:?}, trim_mr: {=u8:?}, smpstrimen: {=bool:?}, smps_trim: {=u8:?} }}",
                self.trimrfdregen(),
                self.rfd_reg_trim(),
                self.trimmren(),
                self.trim_mr(),
                self.smpstrimen(),
                self.smps_trim()
            )
        }
    }
    #[doc = "EXTSRR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Extsrr(pub u32);
    impl Extsrr {
        #[doc = "DEEPSTOPF System DeepStop Flag This bit is set by hardware and cleared only by a POR reset or by writing '1' in this bit field."]
        #[must_use]
        #[inline(always)]
        pub const fn deepstopf(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "DEEPSTOPF System DeepStop Flag This bit is set by hardware and cleared only by a POR reset or by writing '1' in this bit field."]
        #[inline(always)]
        pub const fn set_deepstopf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "RFPHASEF RFPHASE Flag This bit is set by hardware after a Radio wake-up event (BLE activation); it is cleared either by software, writing '1' in this bit field, or by hardware when Ready2Sleep signal is asserted by the Radio IP."]
        #[must_use]
        #[inline(always)]
        pub const fn rfphasef(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "RFPHASEF RFPHASE Flag This bit is set by hardware after a Radio wake-up event (BLE activation); it is cleared either by software, writing '1' in this bit field, or by hardware when Ready2Sleep signal is asserted by the Radio IP."]
        #[inline(always)]
        pub const fn set_rfphasef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Extsrr {
        #[inline(always)]
        fn default() -> Extsrr {
            Extsrr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Extsrr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Extsrr")
                .field("deepstopf", &self.deepstopf())
                .field("rfphasef", &self.rfphasef())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Extsrr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Extsrr {{ deepstopf: {=bool:?}, rfphasef: {=bool:?} }}",
                self.deepstopf(),
                self.rfphasef()
            )
        }
    }
    #[doc = "I/O port pull control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pcr(pub u32);
    impl Pcr {
        #[doc = "Pull enable for Pxy I/O (y=0..15). If both pull-up and pull-down are enabled for an I/O, pull-down is applied."]
        #[must_use]
        #[inline(always)]
        pub const fn p(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Pull enable for Pxy I/O (y=0..15). If both pull-up and pull-down are enabled for an I/O, pull-down is applied."]
        #[inline(always)]
        pub const fn set_p(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Pcr {
        #[inline(always)]
        fn default() -> Pcr {
            Pcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pcr")
                .field("p[0]", &self.p(0usize))
                .field("p[1]", &self.p(1usize))
                .field("p[2]", &self.p(2usize))
                .field("p[3]", &self.p(3usize))
                .field("p[4]", &self.p(4usize))
                .field("p[5]", &self.p(5usize))
                .field("p[6]", &self.p(6usize))
                .field("p[7]", &self.p(7usize))
                .field("p[8]", &self.p(8usize))
                .field("p[9]", &self.p(9usize))
                .field("p[10]", &self.p(10usize))
                .field("p[11]", &self.p(11usize))
                .field("p[12]", &self.p(12usize))
                .field("p[13]", &self.p(13usize))
                .field("p[14]", &self.p(14usize))
                .field("p[15]", &self.p(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pcr {{ p[0]: {=bool:?}, p[1]: {=bool:?}, p[2]: {=bool:?}, p[3]: {=bool:?}, p[4]: {=bool:?}, p[5]: {=bool:?}, p[6]: {=bool:?}, p[7]: {=bool:?}, p[8]: {=bool:?}, p[9]: {=bool:?}, p[10]: {=bool:?}, p[11]: {=bool:?}, p[12]: {=bool:?}, p[13]: {=bool:?}, p[14]: {=bool:?}, p[15]: {=bool:?} }}",
                self.p(0usize),
                self.p(1usize),
                self.p(2usize),
                self.p(3usize),
                self.p(4usize),
                self.p(5usize),
                self.p(6usize),
                self.p(7usize),
                self.p(8usize),
                self.p(9usize),
                self.p(10usize),
                self.p(11usize),
                self.p(12usize),
                self.p(13usize),
                self.p(14usize),
                self.p(15usize)
            )
        }
    }
    #[doc = "Shutdown I/O wakeup enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SdwnWuen(pub u32);
    impl SdwnWuen {
        #[doc = "PB0 I/O wakeup from Shutdown enable."]
        #[must_use]
        #[inline(always)]
        pub const fn wuen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "PB0 I/O wakeup from Shutdown enable."]
        #[inline(always)]
        pub const fn set_wuen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for SdwnWuen {
        #[inline(always)]
        fn default() -> SdwnWuen {
            SdwnWuen(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SdwnWuen {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SdwnWuen").field("wuen", &self.wuen()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SdwnWuen {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "SdwnWuen {{ wuen: {=bool:?} }}", self.wuen())
        }
    }
    #[doc = "Shutdown I/O wakeup flag register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SdwnWuf(pub u32);
    impl SdwnWuf {
        #[doc = "PB0 I/O wakeup from Shutdown flag. Cleared by writing 0."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "PB0 I/O wakeup from Shutdown flag. Cleared by writing 0."]
        #[inline(always)]
        pub const fn set_wuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for SdwnWuf {
        #[inline(always)]
        fn default() -> SdwnWuf {
            SdwnWuf(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SdwnWuf {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SdwnWuf").field("wuf", &self.wuf()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SdwnWuf {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "SdwnWuf {{ wuf: {=bool:?} }}", self.wuf())
        }
    }
    #[doc = "Shutdown I/O wakeup polarity register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SdwnWupol(pub u32);
    impl SdwnWupol {
        #[doc = "PB0 I/O wakeup from Shutdown polarity. 0: high pulse or high level detection, 1: low pulse or low level detection."]
        #[must_use]
        #[inline(always)]
        pub const fn wupol(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "PB0 I/O wakeup from Shutdown polarity. 0: high pulse or high level detection, 1: low pulse or low level detection."]
        #[inline(always)]
        pub const fn set_wupol(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for SdwnWupol {
        #[inline(always)]
        fn default() -> SdwnWupol {
            SdwnWupol(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SdwnWupol {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SdwnWupol").field("wupol", &self.wupol()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SdwnWupol {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "SdwnWupol {{ wupol: {=bool:?} }}", self.wupol())
        }
    }
    #[doc = "SR1 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr1(pub u32);
    impl Sr1 {
        #[doc = "WUF0 WakeUp Flag 0 (PB0) This bit is set when a wakeup is detected on wakeup line 0. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "WUF0 WakeUp Flag 0 (PB0) This bit is set when a wakeup is detected on wakeup line 0. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[inline(always)]
        pub const fn set_wuf0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "WUF1 WakeUp Flag 1 (PB1) This bit is set when a wakeup is detected on wakeup line 1. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "WUF1 WakeUp Flag 1 (PB1) This bit is set when a wakeup is detected on wakeup line 1. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[inline(always)]
        pub const fn set_wuf1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "WUF2 WakeUp Flag 2 (PB2) This bit is set when a wakeup is detected on wakeup line 2. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf2(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "WUF2 WakeUp Flag 2 (PB2) This bit is set when a wakeup is detected on wakeup line 2. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[inline(always)]
        pub const fn set_wuf2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "WUF3 WakeUp Flag 3 (PB3) This bit is set when a wakeup is detected on wakeup line 3. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf3(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "WUF3 WakeUp Flag 3 (PB3) This bit is set when a wakeup is detected on wakeup line 3. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[inline(always)]
        pub const fn set_wuf3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "WUF4 WakeUp Flag 4 (PB4) This bit is set when a wakeup is detected on wakeup line 4. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf4(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "WUF4 WakeUp Flag 4 (PB4) This bit is set when a wakeup is detected on wakeup line 4. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[inline(always)]
        pub const fn set_wuf4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "WUF5 WakeUp Flag 5 (PB5) This bit is set when a wakeup is detected on wakeup line 5. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf5(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "WUF5 WakeUp Flag 5 (PB5) This bit is set when a wakeup is detected on wakeup line 5. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[inline(always)]
        pub const fn set_wuf5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "WUF6 WakeUp Flag 6 (PB6) This bit is set when a wakeup is detected on wakeup line 6. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf6(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "WUF6 WakeUp Flag 6 (PB6) This bit is set when a wakeup is detected on wakeup line 6. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[inline(always)]
        pub const fn set_wuf6(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "WUF7 WakeUp Flag 7 (PB7) This bit is set when a wakeup is detected on wakeup line 7. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf7(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "WUF7 WakeUp Flag 7 (PB7) This bit is set when a wakeup is detected on wakeup line 7. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[inline(always)]
        pub const fn set_wuf7(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "WUF8 WakeUp Flag 8 (PA8) This bit is set when a wakeup is detected on wakeup line 8. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf8(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "WUF8 WakeUp Flag 8 (PA8) This bit is set when a wakeup is detected on wakeup line 8. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[inline(always)]
        pub const fn set_wuf8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "WUF9 WakeUp Flag 9 (PA9) This bit is set when a wakeup is detected on wakeup line 9. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf9(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "WUF9 WakeUp Flag 9 (PA9) This bit is set when a wakeup is detected on wakeup line 9. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[inline(always)]
        pub const fn set_wuf9(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "WUF10 WakeUp Flag 10 (PA10) This bit is set when a wakeup is detected on wakeup line 10. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf10(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "WUF10 WakeUp Flag 10 (PA10) This bit is set when a wakeup is detected on wakeup line 10. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[inline(always)]
        pub const fn set_wuf10(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "WUF11 WakeUp Flag 11 (PA11) This bit is set when a wakeup is detected on wakeup line 11. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf11(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "WUF11 WakeUp Flag 11 (PA11) This bit is set when a wakeup is detected on wakeup line 11. It is cleared by a reset pad or by writing 1 in this bit field. writting this bit, clears the interrupt:."]
        #[inline(always)]
        pub const fn set_wuf11(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "WBLEF: BLE wakeup flag. 0: no wakeup from BLE occurred since last clear. 1: a wakeup from BLE occurred since last clear. Cleared by writing 1 in this bit."]
        #[must_use]
        #[inline(always)]
        pub const fn wblef(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "WBLEF: BLE wakeup flag. 0: no wakeup from BLE occurred since last clear. 1: a wakeup from BLE occurred since last clear. Cleared by writing 1 in this bit."]
        #[inline(always)]
        pub const fn set_wblef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "WBLEHCPUF: BLE Host CPU wakeup flag. 0: no wakeup from BLE Host CPU occurred since last clear. 1: a wakeup from BLE Host CPU occurred since last clear. Cleared by writing 1 in this bit."]
        #[must_use]
        #[inline(always)]
        pub const fn wblehcpuf(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "WBLEHCPUF: BLE Host CPU wakeup flag. 0: no wakeup from BLE Host CPU occurred since last clear. 1: a wakeup from BLE Host CPU occurred since last clear. Cleared by writing 1 in this bit."]
        #[inline(always)]
        pub const fn set_wblehcpuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "IWUF2: Internal wakeup 2 flag (LPUART). 0: no wakeup from LPUART occurred since last clear. 1: a wakeup from LPUART occurred since last clear. Note: The user must clear the LPUART wakeup flag inside the LPUART IP to clear this bit (mirror of the LPUART wakeup line on the PWRC block)."]
        #[must_use]
        #[inline(always)]
        pub const fn iwuf2(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "IWUF2: Internal wakeup 2 flag (LPUART). 0: no wakeup from LPUART occurred since last clear. 1: a wakeup from LPUART occurred since last clear. Note: The user must clear the LPUART wakeup flag inside the LPUART IP to clear this bit (mirror of the LPUART wakeup line on the PWRC block)."]
        #[inline(always)]
        pub const fn set_iwuf2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "IWUF: Internal wakeup flag (RTC). 0: no wakeup from RTC occurred since last clear. 1: a wakeup from RTC occurred since last clear. Note: The user must clear the RTC wakeup flag inside the RTC IP to clear this bit (mirror of the RTC wakeup line on the PWRC block)."]
        #[must_use]
        #[inline(always)]
        pub const fn iwuf(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "IWUF: Internal wakeup flag (RTC). 0: no wakeup from RTC occurred since last clear. 1: a wakeup from RTC occurred since last clear. Note: The user must clear the RTC wakeup flag inside the RTC IP to clear this bit (mirror of the RTC wakeup line on the PWRC block)."]
        #[inline(always)]
        pub const fn set_iwuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Sr1 {
        #[inline(always)]
        fn default() -> Sr1 {
            Sr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sr1")
                .field("wuf0", &self.wuf0())
                .field("wuf1", &self.wuf1())
                .field("wuf2", &self.wuf2())
                .field("wuf3", &self.wuf3())
                .field("wuf4", &self.wuf4())
                .field("wuf5", &self.wuf5())
                .field("wuf6", &self.wuf6())
                .field("wuf7", &self.wuf7())
                .field("wuf8", &self.wuf8())
                .field("wuf9", &self.wuf9())
                .field("wuf10", &self.wuf10())
                .field("wuf11", &self.wuf11())
                .field("wblef", &self.wblef())
                .field("wblehcpuf", &self.wblehcpuf())
                .field("iwuf2", &self.iwuf2())
                .field("iwuf", &self.iwuf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr1 {{ wuf0: {=bool:?}, wuf1: {=bool:?}, wuf2: {=bool:?}, wuf3: {=bool:?}, wuf4: {=bool:?}, wuf5: {=bool:?}, wuf6: {=bool:?}, wuf7: {=bool:?}, wuf8: {=bool:?}, wuf9: {=bool:?}, wuf10: {=bool:?}, wuf11: {=bool:?}, wblef: {=bool:?}, wblehcpuf: {=bool:?}, iwuf2: {=bool:?}, iwuf: {=bool:?} }}",
                self.wuf0(),
                self.wuf1(),
                self.wuf2(),
                self.wuf3(),
                self.wuf4(),
                self.wuf5(),
                self.wuf6(),
                self.wuf7(),
                self.wuf8(),
                self.wuf9(),
                self.wuf10(),
                self.wuf11(),
                self.wblef(),
                self.wblehcpuf(),
                self.iwuf2(),
                self.iwuf()
            )
        }
    }
    #[doc = "SR2 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr2(pub u32);
    impl Sr2 {
        #[doc = "SMPSBYPR: SMPS Force Bypass Control Replica This bit mirrors the actual BYPASS_3V3 control signal driven to the SMPS regulator, dependant on the real working state."]
        #[must_use]
        #[inline(always)]
        pub const fn smpsbypr(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "SMPSBYPR: SMPS Force Bypass Control Replica This bit mirrors the actual BYPASS_3V3 control signal driven to the SMPS regulator, dependant on the real working state."]
        #[inline(always)]
        pub const fn set_smpsbypr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "SMPSENR: SMPS Enable Control Replica This bit mirrors the actual ENABLE_3V3 control signal driven to the SMPS regulator, dependant on the real working state."]
        #[must_use]
        #[inline(always)]
        pub const fn smpsenr(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "SMPSENR: SMPS Enable Control Replica This bit mirrors the actual ENABLE_3V3 control signal driven to the SMPS regulator, dependant on the real working state."]
        #[inline(always)]
        pub const fn set_smpsenr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "SMPSRDY: SMPS Ready Status This bit provides the information whether SMPS is ready."]
        #[must_use]
        #[inline(always)]
        pub const fn smpsrdy(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "SMPSRDY: SMPS Ready Status This bit provides the information whether SMPS is ready."]
        #[inline(always)]
        pub const fn set_smpsrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Bit3: PB15 input value on VDD33 latched at POR Bit2: PB14 input value on VDD33 latched at POR Bit1: PB13 input value on VDD33 latched at POR Bit0: PB12 input value on VDD33 latched at POR."]
        #[must_use]
        #[inline(always)]
        pub const fn iobootval2(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Bit3: PB15 input value on VDD33 latched at POR Bit2: PB14 input value on VDD33 latched at POR Bit1: PB13 input value on VDD33 latched at POR Bit0: PB12 input value on VDD33 latched at POR."]
        #[inline(always)]
        pub const fn set_iobootval2(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "REGLPS: Regulator Low Power Started This bit provides the information whether low power regulator is ready."]
        #[must_use]
        #[inline(always)]
        pub const fn reglps(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "REGLPS: Regulator Low Power Started This bit provides the information whether low power regulator is ready."]
        #[inline(always)]
        pub const fn set_reglps(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "PVDO: Power Voltage Detector Output When the Power Voltage Detector is enabled (CR2.PVDE) this bit is set when the system supply (VDDIO) is lower than the selected PVD threshold (CR2.PVDLS)."]
        #[must_use]
        #[inline(always)]
        pub const fn pvdo(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "PVDO: Power Voltage Detector Output When the Power Voltage Detector is enabled (CR2.PVDE) this bit is set when the system supply (VDDIO) is lower than the selected PVD threshold (CR2.PVDLS)."]
        #[inline(always)]
        pub const fn set_pvdo(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Bit3: PA11 input value on VDD33 latched at POR Bit2: PA10 input value on VDD33 latched at POR Bit1: PA9 input value on VDD33 latched at POR Bit0: PA8 input value on VDD33 latched at POR."]
        #[must_use]
        #[inline(always)]
        pub const fn iobootval(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x0f;
            val as u8
        }
        #[doc = "Bit3: PA11 input value on VDD33 latched at POR Bit2: PA10 input value on VDD33 latched at POR Bit1: PA9 input value on VDD33 latched at POR Bit0: PA8 input value on VDD33 latched at POR."]
        #[inline(always)]
        pub const fn set_iobootval(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
        }
    }
    impl Default for Sr2 {
        #[inline(always)]
        fn default() -> Sr2 {
            Sr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sr2")
                .field("smpsbypr", &self.smpsbypr())
                .field("smpsenr", &self.smpsenr())
                .field("smpsrdy", &self.smpsrdy())
                .field("iobootval2", &self.iobootval2())
                .field("reglps", &self.reglps())
                .field("pvdo", &self.pvdo())
                .field("iobootval", &self.iobootval())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr2 {{ smpsbypr: {=bool:?}, smpsenr: {=bool:?}, smpsrdy: {=bool:?}, iobootval2: {=u8:?}, reglps: {=bool:?}, pvdo: {=bool:?}, iobootval: {=u8:?} }}",
                self.smpsbypr(),
                self.smpsenr(),
                self.smpsrdy(),
                self.iobootval2(),
                self.reglps(),
                self.pvdo(),
                self.iobootval()
            )
        }
    }
    #[doc = "SR3 register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr3(pub u32);
    impl Sr3 {
        #[doc = "PA0 I/O wakeup flag. Cleared by writing 1."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf12(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "PA0 I/O wakeup flag. Cleared by writing 1."]
        #[inline(always)]
        pub const fn set_wuf12(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "PA1 I/O wakeup flag. Cleared by writing 1."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf13(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "PA1 I/O wakeup flag. Cleared by writing 1."]
        #[inline(always)]
        pub const fn set_wuf13(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "PA2 I/O wakeup flag. Cleared by writing 1."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf14(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "PA2 I/O wakeup flag. Cleared by writing 1."]
        #[inline(always)]
        pub const fn set_wuf14(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "PA3 I/O wakeup flag. Cleared by writing 1."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf15(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "PA3 I/O wakeup flag. Cleared by writing 1."]
        #[inline(always)]
        pub const fn set_wuf15(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "PB12 I/O wakeup flag. Cleared by writing 1."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf16(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "PB12 I/O wakeup flag. Cleared by writing 1."]
        #[inline(always)]
        pub const fn set_wuf16(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "PB13 I/O wakeup flag. Cleared by writing 1."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf17(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "PB13 I/O wakeup flag. Cleared by writing 1."]
        #[inline(always)]
        pub const fn set_wuf17(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "PB14 I/O wakeup flag. Cleared by writing 1."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf18(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "PB14 I/O wakeup flag. Cleared by writing 1."]
        #[inline(always)]
        pub const fn set_wuf18(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "PB15 I/O wakeup flag. Cleared by writing 1."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf19(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "PB15 I/O wakeup flag. Cleared by writing 1."]
        #[inline(always)]
        pub const fn set_wuf19(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for Sr3 {
        #[inline(always)]
        fn default() -> Sr3 {
            Sr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sr3")
                .field("wuf12", &self.wuf12())
                .field("wuf13", &self.wuf13())
                .field("wuf14", &self.wuf14())
                .field("wuf15", &self.wuf15())
                .field("wuf16", &self.wuf16())
                .field("wuf17", &self.wuf17())
                .field("wuf18", &self.wuf18())
                .field("wuf19", &self.wuf19())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr3 {{ wuf12: {=bool:?}, wuf13: {=bool:?}, wuf14: {=bool:?}, wuf15: {=bool:?}, wuf16: {=bool:?}, wuf17: {=bool:?}, wuf18: {=bool:?}, wuf19: {=bool:?} }}",
                self.wuf12(),
                self.wuf13(),
                self.wuf14(),
                self.wuf15(),
                self.wuf16(),
                self.wuf17(),
                self.wuf18(),
                self.wuf19()
            )
        }
    }
    #[doc = "Trimming values register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Trimr(pub u32);
    impl Trimr {
        #[doc = "RF LDO trimming."]
        #[must_use]
        #[inline(always)]
        pub const fn rfd_reg_trim(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "RF LDO trimming."]
        #[inline(always)]
        pub const fn set_rfd_reg_trim(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Main regulator voltage trimming."]
        #[must_use]
        #[inline(always)]
        pub const fn trim_mr(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Main regulator voltage trimming."]
        #[inline(always)]
        pub const fn set_trim_mr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "SMPS output voltage trimming."]
        #[must_use]
        #[inline(always)]
        pub const fn smps_trim(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x07;
            val as u8
        }
        #[doc = "SMPS output voltage trimming."]
        #[inline(always)]
        pub const fn set_smps_trim(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val as u32) & 0x07) << 8usize);
        }
    }
    impl Default for Trimr {
        #[inline(always)]
        fn default() -> Trimr {
            Trimr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Trimr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Trimr")
                .field("rfd_reg_trim", &self.rfd_reg_trim())
                .field("trim_mr", &self.trim_mr())
                .field("smps_trim", &self.smps_trim())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Trimr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Trimr {{ rfd_reg_trim: {=u8:?}, trim_mr: {=u8:?}, smps_trim: {=u8:?} }}",
                self.rfd_reg_trim(),
                self.trim_mr(),
                self.smps_trim()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum DisPrech {
        #[doc = "Deepstop PRECHARGE enabled (any value other than 0b101 and 0b111)"]
        Enabled = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        #[doc = "PRECHARGE enabled only at Deepstop exit (PWRC_CR5.SMPSLPOPEN must be set)"]
        ExitOnly = 0x05,
        _RESERVED_6 = 0x06,
        #[doc = "PRECHARGE and SMPS monitoring disabled"]
        Disabled = 0x07,
    }
    impl DisPrech {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> DisPrech {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for DisPrech {
        #[inline(always)]
        fn from(val: u8) -> DisPrech {
            DisPrech::from_bits(val)
        }
    }
    impl From<DisPrech> for u8 {
        #[inline(always)]
        fn from(val: DisPrech) -> u8 {
            DisPrech::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lpms {
        #[doc = "Deep Stop mode (default)."]
        DeepStop = 0x0,
        #[doc = "Shutdown mode."]
        Shutdown = 0x01,
    }
    impl Lpms {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lpms {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lpms {
        #[inline(always)]
        fn from(val: u8) -> Lpms {
            Lpms::from_bits(val)
        }
    }
    impl From<Lpms> for u8 {
        #[inline(always)]
        fn from(val: Lpms) -> u8 {
            Lpms::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pvdls {
        #[doc = "2.04 V - lowest level"]
        V2_04 = 0x0,
        #[doc = "2.22 V"]
        V2_22 = 0x01,
        #[doc = "2.36 V"]
        V2_36 = 0x02,
        #[doc = "2.53 V"]
        V2_53 = 0x03,
        #[doc = "2.66 V"]
        V2_66 = 0x04,
        #[doc = "2.81 V"]
        V2_81 = 0x05,
        #[doc = "2.94 V - highest level"]
        V2_94 = 0x06,
        #[doc = "External input analog voltage (compared internally to VBGP). STM32WB05 only, reserved on STM32WB09."]
        External = 0x07,
    }
    impl Pvdls {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pvdls {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pvdls {
        #[inline(always)]
        fn from(val: u8) -> Pvdls {
            Pvdls::from_bits(val)
        }
    }
    impl From<Pvdls> for u8 {
        #[inline(always)]
        fn from(val: Pvdls) -> u8 {
            Pvdls::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Selborh {
        #[doc = "BORH Level 1 (VBOR1): threshold level for above 2.0V voltage operation."]
        Level1 = 0x0,
        #[doc = "BORH Level 2 (VBOR2): threshold level for above 2.21 V voltage operation."]
        Level2 = 0x01,
        #[doc = "BORH Level 3 (VBOR3): threshold level for above 2.52 V voltage operation."]
        Level3 = 0x02,
        #[doc = "BORH Level 4(VBOR4): threshold level for above 2.81 V voltage operation."]
        Level4 = 0x03,
    }
    impl Selborh {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Selborh {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Selborh {
        #[inline(always)]
        fn from(val: u8) -> Selborh {
            Selborh::from_bits(val)
        }
    }
    impl From<Selborh> for u8 {
        #[inline(always)]
        fn from(val: Selborh) -> u8 {
            Selborh::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum SmpsPrechCurSel {
        #[doc = "2.5mA."]
        Ma2_5 = 0x0,
        #[doc = "5mA."]
        Ma5 = 0x01,
        #[doc = "10mA."]
        Ma10 = 0x02,
        #[doc = "20mA (default)."]
        Ma20 = 0x03,
    }
    impl SmpsPrechCurSel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> SmpsPrechCurSel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for SmpsPrechCurSel {
        #[inline(always)]
        fn from(val: u8) -> SmpsPrechCurSel {
            SmpsPrechCurSel::from_bits(val)
        }
    }
    impl From<SmpsPrechCurSel> for u8 {
        #[inline(always)]
        fn from(val: SmpsPrechCurSel) -> u8 {
            SmpsPrechCurSel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Smpsbomsel {
        #[doc = "BOM1."]
        Bom1 = 0x0,
        #[doc = "BOM2 (default)."]
        Bom2 = 0x01,
        #[doc = "BOM3."]
        Bom3 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Smpsbomsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Smpsbomsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Smpsbomsel {
        #[inline(always)]
        fn from(val: u8) -> Smpsbomsel {
            Smpsbomsel::from_bits(val)
        }
    }
    impl From<Smpsbomsel> for u8 {
        #[inline(always)]
        fn from(val: Smpsbomsel) -> u8 {
            Smpsbomsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Smpslpopen {
        #[doc = "in Low Power mode, SMPS is in PRECHARGE, output is connected to VDDIO."]
        Precharge = 0x0,
        #[doc = "in Low Power mode, SMPS is disabled, output is floating."]
        Open = 0x01,
    }
    impl Smpslpopen {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Smpslpopen {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Smpslpopen {
        #[inline(always)]
        fn from(val: u8) -> Smpslpopen {
            Smpslpopen::from_bits(val)
        }
    }
    impl From<Smpslpopen> for u8 {
        #[inline(always)]
        fn from(val: Smpslpopen) -> u8 {
            Smpslpopen::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Wup {
        #[doc = "Detection on high level (rising edge)."]
        High = 0x0,
        #[doc = "Detection on low level (falling edge)."]
        Low = 0x01,
    }
    impl Wup {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Wup {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Wup {
        #[inline(always)]
        fn from(val: u8) -> Wup {
            Wup::from_bits(val)
        }
    }
    impl From<Wup> for u8 {
        #[inline(always)]
        fn from(val: Wup) -> u8 {
            Wup::to_bits(val)
        }
    }
}
