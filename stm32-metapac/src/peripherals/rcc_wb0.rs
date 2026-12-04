#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Reset and clock control (STM32WB05/WB09)"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rcc {
    ptr: *mut u8,
}
unsafe impl Send for Rcc {}
unsafe impl Sync for Rcc {}
impl Rcc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Clock sources control register"]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Clock configuration register"]
    #[inline(always)]
    pub const fn cfgr(self) -> crate::common::Reg<regs::Cfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Clock sources software calibration register"]
    #[inline(always)]
    pub const fn csswcr(self) -> crate::common::Reg<regs::Csswcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Clock interrupt enable register"]
    #[inline(always)]
    pub const fn cier(self) -> crate::common::Reg<regs::Cier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Clock interrupt flag register"]
    #[inline(always)]
    pub const fn cifr(self) -> crate::common::Reg<regs::Cifr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Clock switch command register"]
    #[inline(always)]
    pub const fn cscmdr(self) -> crate::common::Reg<regs::Cscmdr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "AHB0 macrocell reset register"]
    #[inline(always)]
    pub const fn ahbrstr(self) -> crate::common::Reg<regs::Ahbrstr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "APB0 macrocell reset register"]
    #[inline(always)]
    pub const fn apb0rstr(self) -> crate::common::Reg<regs::Apb0rstr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "APB1 macrocell reset register"]
    #[inline(always)]
    pub const fn apb1rstr(self) -> crate::common::Reg<regs::Apb1rstr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "APB2 macrocell reset register"]
    #[inline(always)]
    pub const fn apb2rstr(self) -> crate::common::Reg<regs::Apb2rstr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "AHB0 macrocell clock enable register"]
    #[inline(always)]
    pub const fn ahbenr(self) -> crate::common::Reg<regs::Ahbenr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "APB0 macrocell clock enable register"]
    #[inline(always)]
    pub const fn apb0enr(self) -> crate::common::Reg<regs::Apb0enr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "APB1 macrocell clock enable register"]
    #[inline(always)]
    pub const fn apb1enr(self) -> crate::common::Reg<regs::Apb1enr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "APB2 macrocell clock enable register"]
    #[inline(always)]
    pub const fn apb2enr(self) -> crate::common::Reg<regs::Apb2enr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "Clock control and reset status register"]
    #[inline(always)]
    pub const fn csr(self) -> crate::common::Reg<regs::Csr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x94usize) as _) }
    }
    #[doc = "RF software high speed external register"]
    #[inline(always)]
    pub const fn rfswhsecr(self) -> crate::common::Reg<regs::Rfswhsecr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x98usize) as _) }
    }
    #[doc = "RF high speed external register"]
    #[inline(always)]
    pub const fn rfhsecr(self) -> crate::common::Reg<regs::Rfhsecr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x9cusize) as _) }
    }
}
pub mod regs {
    #[doc = "AHB0 macrocell clock enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ahbenr(pub u32);
    impl Ahbenr {
        #[doc = "DMA and DMAMUX enable Set and enable by software."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DMA and DMAMUX enable Set and enable by software."]
        #[inline(always)]
        pub const fn set_dmaen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "GPIOA enable. It must be enabled by default."]
        #[must_use]
        #[inline(always)]
        pub const fn gpioaen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "GPIOA enable. It must be enabled by default."]
        #[inline(always)]
        pub const fn set_gpioaen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "GPIOB enable. It must be enabled by default."]
        #[must_use]
        #[inline(always)]
        pub const fn gpioben(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "GPIOB enable. It must be enabled by default."]
        #[inline(always)]
        pub const fn set_gpioben(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "CRC enable Set and enable by software."]
        #[must_use]
        #[inline(always)]
        pub const fn crcen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "CRC enable Set and enable by software."]
        #[inline(always)]
        pub const fn set_crcen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "PKA clock enable Set and enable by software."]
        #[must_use]
        #[inline(always)]
        pub const fn pkaen(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "PKA clock enable Set and enable by software."]
        #[inline(always)]
        pub const fn set_pkaen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "RNG clock enable Set and enable by software."]
        #[must_use]
        #[inline(always)]
        pub const fn rngen(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "RNG clock enable Set and enable by software."]
        #[inline(always)]
        pub const fn set_rngen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for Ahbenr {
        #[inline(always)]
        fn default() -> Ahbenr {
            Ahbenr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ahbenr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ahbenr")
                .field("dmaen", &self.dmaen())
                .field("gpioaen", &self.gpioaen())
                .field("gpioben", &self.gpioben())
                .field("crcen", &self.crcen())
                .field("pkaen", &self.pkaen())
                .field("rngen", &self.rngen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ahbenr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ahbenr {{ dmaen: {=bool:?}, gpioaen: {=bool:?}, gpioben: {=bool:?}, crcen: {=bool:?}, pkaen: {=bool:?}, rngen: {=bool:?} }}",
                self.dmaen(),
                self.gpioaen(),
                self.gpioben(),
                self.crcen(),
                self.pkaen(),
                self.rngen()
            )
        }
    }
    #[doc = "AHB0 macrocell reset register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ahbrstr(pub u32);
    impl Ahbrstr {
        #[doc = "DMA and DMAMUX reset Set and reset by software."]
        #[must_use]
        #[inline(always)]
        pub const fn dmarst(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DMA and DMAMUX reset Set and reset by software."]
        #[inline(always)]
        pub const fn set_dmarst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "GPIOA reset Set and reset by software."]
        #[must_use]
        #[inline(always)]
        pub const fn gpioarst(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "GPIOA reset Set and reset by software."]
        #[inline(always)]
        pub const fn set_gpioarst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "GPIOB reset Set and reset by software."]
        #[must_use]
        #[inline(always)]
        pub const fn gpiobrst(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "GPIOB reset Set and reset by software."]
        #[inline(always)]
        pub const fn set_gpiobrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "CRC reset Set and reset by software."]
        #[must_use]
        #[inline(always)]
        pub const fn crcrst(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "CRC reset Set and reset by software."]
        #[inline(always)]
        pub const fn set_crcrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "PKA reset Set and reset by software."]
        #[must_use]
        #[inline(always)]
        pub const fn pkarst(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "PKA reset Set and reset by software."]
        #[inline(always)]
        pub const fn set_pkarst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "RNG reset Set and reset by software."]
        #[must_use]
        #[inline(always)]
        pub const fn rngrst(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "RNG reset Set and reset by software."]
        #[inline(always)]
        pub const fn set_rngrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for Ahbrstr {
        #[inline(always)]
        fn default() -> Ahbrstr {
            Ahbrstr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ahbrstr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ahbrstr")
                .field("dmarst", &self.dmarst())
                .field("gpioarst", &self.gpioarst())
                .field("gpiobrst", &self.gpiobrst())
                .field("crcrst", &self.crcrst())
                .field("pkarst", &self.pkarst())
                .field("rngrst", &self.rngrst())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ahbrstr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ahbrstr {{ dmarst: {=bool:?}, gpioarst: {=bool:?}, gpiobrst: {=bool:?}, crcrst: {=bool:?}, pkarst: {=bool:?}, rngrst: {=bool:?} }}",
                self.dmarst(),
                self.gpioarst(),
                self.gpiobrst(),
                self.crcrst(),
                self.pkarst(),
                self.rngrst()
            )
        }
    }
    #[doc = "APB0 macrocell clock enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb0enr(pub u32);
    impl Apb0enr {
        #[doc = "TIM2 clock enable"]
        #[must_use]
        #[inline(always)]
        pub const fn tim2en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TIM2 clock enable"]
        #[inline(always)]
        pub const fn set_tim2en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "TIM16 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn tim16en(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "TIM16 enable."]
        #[inline(always)]
        pub const fn set_tim16en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "TIM17 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn tim17en(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "TIM17 enable."]
        #[inline(always)]
        pub const fn set_tim17en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "SYSTEM CONFIG enable Set and enable by software."]
        #[must_use]
        #[inline(always)]
        pub const fn syscfgen(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SYSTEM CONFIG enable Set and enable by software."]
        #[inline(always)]
        pub const fn set_syscfgen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "RTC clock enable Set and enable by software. Reset source only for this field: PORESETn."]
        #[must_use]
        #[inline(always)]
        pub const fn rtcen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "RTC clock enable Set and enable by software. Reset source only for this field: PORESETn."]
        #[inline(always)]
        pub const fn set_rtcen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Watchdog clock enable. Set and enable by software."]
        #[must_use]
        #[inline(always)]
        pub const fn wdgen(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Watchdog clock enable. Set and enable by software."]
        #[inline(always)]
        pub const fn set_wdgen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
    }
    impl Default for Apb0enr {
        #[inline(always)]
        fn default() -> Apb0enr {
            Apb0enr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb0enr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb0enr")
                .field("tim2en", &self.tim2en())
                .field("tim16en", &self.tim16en())
                .field("tim17en", &self.tim17en())
                .field("syscfgen", &self.syscfgen())
                .field("rtcen", &self.rtcen())
                .field("wdgen", &self.wdgen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb0enr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb0enr {{ tim2en: {=bool:?}, tim16en: {=bool:?}, tim17en: {=bool:?}, syscfgen: {=bool:?}, rtcen: {=bool:?}, wdgen: {=bool:?} }}",
                self.tim2en(),
                self.tim16en(),
                self.tim17en(),
                self.syscfgen(),
                self.rtcen(),
                self.wdgen()
            )
        }
    }
    #[doc = "APB0 macrocell reset register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb0rstr(pub u32);
    impl Apb0rstr {
        #[doc = "TIM2 reset"]
        #[must_use]
        #[inline(always)]
        pub const fn tim2rst(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TIM2 reset"]
        #[inline(always)]
        pub const fn set_tim2rst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "TIM16 reset."]
        #[must_use]
        #[inline(always)]
        pub const fn tim16rst(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "TIM16 reset."]
        #[inline(always)]
        pub const fn set_tim16rst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "TIM17 reset."]
        #[must_use]
        #[inline(always)]
        pub const fn tim17rst(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "TIM17 reset."]
        #[inline(always)]
        pub const fn set_tim17rst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "SYSTEM CONFIG reset Set and reset by software."]
        #[must_use]
        #[inline(always)]
        pub const fn syscfgrst(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SYSTEM CONFIG reset Set and reset by software."]
        #[inline(always)]
        pub const fn set_syscfgrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "RTC reset Set and reset by software."]
        #[must_use]
        #[inline(always)]
        pub const fn rtcrst(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "RTC reset Set and reset by software."]
        #[inline(always)]
        pub const fn set_rtcrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "WATCHDOG reset Set and reset by software."]
        #[must_use]
        #[inline(always)]
        pub const fn wdgrst(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "WATCHDOG reset Set and reset by software."]
        #[inline(always)]
        pub const fn set_wdgrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
    }
    impl Default for Apb0rstr {
        #[inline(always)]
        fn default() -> Apb0rstr {
            Apb0rstr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb0rstr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb0rstr")
                .field("tim2rst", &self.tim2rst())
                .field("tim16rst", &self.tim16rst())
                .field("tim17rst", &self.tim17rst())
                .field("syscfgrst", &self.syscfgrst())
                .field("rtcrst", &self.rtcrst())
                .field("wdgrst", &self.wdgrst())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb0rstr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb0rstr {{ tim2rst: {=bool:?}, tim16rst: {=bool:?}, tim17rst: {=bool:?}, syscfgrst: {=bool:?}, rtcrst: {=bool:?}, wdgrst: {=bool:?} }}",
                self.tim2rst(),
                self.tim16rst(),
                self.tim17rst(),
                self.syscfgrst(),
                self.rtcrst(),
                self.wdgrst()
            )
        }
    }
    #[doc = "APB1 macrocell clock enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb1enr(pub u32);
    impl Apb1enr {
        #[doc = "AUXADC clock enable for Aux-ADC digital clock Set and enable by software."]
        #[must_use]
        #[inline(always)]
        pub const fn adcdigen(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "AUXADC clock enable for Aux-ADC digital clock Set and enable by software."]
        #[inline(always)]
        pub const fn set_adcdigen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ADC clock enable for Aux-ADC analog clock Set and enable by software."]
        #[must_use]
        #[inline(always)]
        pub const fn adcanaen(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ADC clock enable for Aux-ADC analog clock Set and enable by software."]
        #[inline(always)]
        pub const fn set_adcanaen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "LPUART clock enable Set and enable by software."]
        #[must_use]
        #[inline(always)]
        pub const fn lpuarten(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "LPUART clock enable Set and enable by software."]
        #[inline(always)]
        pub const fn set_lpuarten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "USART clock enable"]
        #[must_use]
        #[inline(always)]
        pub const fn usart1en(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "USART clock enable"]
        #[inline(always)]
        pub const fn set_usart1en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "SPI3 clock enable Set and enable by software."]
        #[must_use]
        #[inline(always)]
        pub const fn spi3en(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "SPI3 clock enable Set and enable by software."]
        #[inline(always)]
        pub const fn set_spi3en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "I2C1 clock enable Set and enable by software."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1en(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "I2C1 clock enable Set and enable by software."]
        #[inline(always)]
        pub const fn set_i2c1en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
    }
    impl Default for Apb1enr {
        #[inline(always)]
        fn default() -> Apb1enr {
            Apb1enr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb1enr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb1enr")
                .field("adcdigen", &self.adcdigen())
                .field("adcanaen", &self.adcanaen())
                .field("lpuarten", &self.lpuarten())
                .field("usart1en", &self.usart1en())
                .field("spi3en", &self.spi3en())
                .field("i2c1en", &self.i2c1en())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb1enr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb1enr {{ adcdigen: {=bool:?}, adcanaen: {=bool:?}, lpuarten: {=bool:?}, usart1en: {=bool:?}, spi3en: {=bool:?}, i2c1en: {=bool:?} }}",
                self.adcdigen(),
                self.adcanaen(),
                self.lpuarten(),
                self.usart1en(),
                self.spi3en(),
                self.i2c1en()
            )
        }
    }
    #[doc = "APB1 macrocell reset register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb1rstr(pub u32);
    impl Apb1rstr {
        #[doc = "ADC reset"]
        #[must_use]
        #[inline(always)]
        pub const fn adcrst(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "ADC reset"]
        #[inline(always)]
        pub const fn set_adcrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "LPUART reset Set and reset by software."]
        #[must_use]
        #[inline(always)]
        pub const fn lpuartrst(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "LPUART reset Set and reset by software."]
        #[inline(always)]
        pub const fn set_lpuartrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "USART reset"]
        #[must_use]
        #[inline(always)]
        pub const fn usartrst(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "USART reset"]
        #[inline(always)]
        pub const fn set_usartrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "SPI3 reset Set and reset by software."]
        #[must_use]
        #[inline(always)]
        pub const fn spi3rst(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "SPI3 reset Set and reset by software."]
        #[inline(always)]
        pub const fn set_spi3rst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "I2C1 reset Set and reset by software."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1rst(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "I2C1 reset Set and reset by software."]
        #[inline(always)]
        pub const fn set_i2c1rst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
    }
    impl Default for Apb1rstr {
        #[inline(always)]
        fn default() -> Apb1rstr {
            Apb1rstr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb1rstr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb1rstr")
                .field("adcrst", &self.adcrst())
                .field("lpuartrst", &self.lpuartrst())
                .field("usartrst", &self.usartrst())
                .field("spi3rst", &self.spi3rst())
                .field("i2c1rst", &self.i2c1rst())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb1rstr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb1rstr {{ adcrst: {=bool:?}, lpuartrst: {=bool:?}, usartrst: {=bool:?}, spi3rst: {=bool:?}, i2c1rst: {=bool:?} }}",
                self.adcrst(),
                self.lpuartrst(),
                self.usartrst(),
                self.spi3rst(),
                self.i2c1rst()
            )
        }
    }
    #[doc = "APB2 macrocell clock enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb2enr(pub u32);
    impl Apb2enr {
        #[doc = "MR_BLE enable."]
        #[must_use]
        #[inline(always)]
        pub const fn mrbleen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "MR_BLE enable."]
        #[inline(always)]
        pub const fn set_mrbleen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "MR_BLE clock frequency selection when RCC_APB2ENR.MRBLEEN=1. MR_BLE frequency must be equal or less than the system clock."]
        #[must_use]
        #[inline(always)]
        pub const fn clkblediv(&self) -> super::vals::Clkblediv {
            let val = (self.0 >> 2usize) & 0x01;
            super::vals::Clkblediv::from_bits(val as u8)
        }
        #[doc = "MR_BLE clock frequency selection when RCC_APB2ENR.MRBLEEN=1. MR_BLE frequency must be equal or less than the system clock."]
        #[inline(always)]
        pub const fn set_clkblediv(&mut self, val: super::vals::Clkblediv) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Apb2enr {
        #[inline(always)]
        fn default() -> Apb2enr {
            Apb2enr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb2enr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb2enr")
                .field("mrbleen", &self.mrbleen())
                .field("clkblediv", &self.clkblediv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb2enr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb2enr {{ mrbleen: {=bool:?}, clkblediv: {:?} }}",
                self.mrbleen(),
                self.clkblediv()
            )
        }
    }
    #[doc = "APB2 macrocell reset register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb2rstr(pub u32);
    impl Apb2rstr {
        #[doc = "MR_BLE (Bluetooth radio) reset."]
        #[must_use]
        #[inline(always)]
        pub const fn mrblerst(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "MR_BLE (Bluetooth radio) reset."]
        #[inline(always)]
        pub const fn set_mrblerst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Apb2rstr {
        #[inline(always)]
        fn default() -> Apb2rstr {
            Apb2rstr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb2rstr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb2rstr").field("mrblerst", &self.mrblerst()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb2rstr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Apb2rstr {{ mrblerst: {=bool:?} }}", self.mrblerst())
        }
    }
    #[doc = "Clock configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfgr(pub u32);
    impl Cfgr {
        #[doc = "Clock source selection request:."]
        #[must_use]
        #[inline(always)]
        pub const fn hsesel(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Clock source selection request:."]
        #[inline(always)]
        pub const fn set_hsesel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Stop HSI clock source request."]
        #[must_use]
        #[inline(always)]
        pub const fn stophsi(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Stop HSI clock source request."]
        #[inline(always)]
        pub const fn set_stophsi(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Clock source selection Status."]
        #[must_use]
        #[inline(always)]
        pub const fn hsesel_status(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Clock source selection Status."]
        #[inline(always)]
        pub const fn set_hsesel_status(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "System clock division factor from HSI_64M. If RCC_APB2ENR.MRBLEEN is set, writing a value below 16 MHz is replaced by 16 MHz by hardware. To switch between 64/32/16 MHz while MR_BLE is used, prefer RCC_CSCMDR."]
        #[must_use]
        #[inline(always)]
        pub const fn clksysdiv(&self) -> super::vals::Clksysdiv {
            let val = (self.0 >> 5usize) & 0x07;
            super::vals::Clksysdiv::from_bits(val as u8)
        }
        #[doc = "System clock division factor from HSI_64M. If RCC_APB2ENR.MRBLEEN is set, writing a value below 16 MHz is replaced by 16 MHz by hardware. To switch between 64/32/16 MHz while MR_BLE is used, prefer RCC_CSCMDR."]
        #[inline(always)]
        pub const fn set_clksysdiv(&mut self, val: super::vals::Clksysdiv) {
            self.0 = (self.0 & !(0x07 << 5usize)) | (((val.to_bits() as u32) & 0x07) << 5usize);
        }
        #[doc = "System clock frequency status. Set and cleared by hardware to indicate the actual system clock frequency."]
        #[must_use]
        #[inline(always)]
        pub const fn clksysdiv_status(&self) -> super::vals::Clksysdiv {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Clksysdiv::from_bits(val as u8)
        }
        #[doc = "System clock frequency status. Set and cleared by hardware to indicate the actual system clock frequency."]
        #[inline(always)]
        pub const fn set_clksysdiv_status(&mut self, val: super::vals::Clksysdiv) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "SMPS clock prescaling factor"]
        #[must_use]
        #[inline(always)]
        pub const fn smpsdiv(&self) -> super::vals::Smpsdiv {
            let val = (self.0 >> 12usize) & 0x01;
            super::vals::Smpsdiv::from_bits(val as u8)
        }
        #[doc = "SMPS clock prescaling factor"]
        #[inline(always)]
        pub const fn set_smpsdiv(&mut self, val: super::vals::Smpsdiv) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val.to_bits() as u32) & 0x01) << 12usize);
        }
        #[doc = "Selection of LPUART clock."]
        #[must_use]
        #[inline(always)]
        pub const fn lpuclksel(&self) -> super::vals::Lpuclksel {
            let val = (self.0 >> 13usize) & 0x01;
            super::vals::Lpuclksel::from_bits(val as u8)
        }
        #[doc = "Selection of LPUART clock."]
        #[inline(always)]
        pub const fn set_lpuclksel(&mut self, val: super::vals::Lpuclksel) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val.to_bits() as u32) & 0x01) << 13usize);
        }
        #[doc = "slow clock source selection Set by software to select the clock source. This is no glitch free mechanism Reset source only for this field: PORESETn."]
        #[must_use]
        #[inline(always)]
        pub const fn clkslowsel(&self) -> super::vals::Clkslowsel {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Clkslowsel::from_bits(val as u8)
        }
        #[doc = "slow clock source selection Set by software to select the clock source. This is no glitch free mechanism Reset source only for this field: PORESETn."]
        #[inline(always)]
        pub const fn set_clkslowsel(&mut self, val: super::vals::Clkslowsel) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "IO BOOSTER enable Set and reset by software."]
        #[must_use]
        #[inline(always)]
        pub const fn ioboosten(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "IO BOOSTER enable Set and reset by software."]
        #[inline(always)]
        pub const fn set_ioboosten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "IO BOOSTER clock enable"]
        #[must_use]
        #[inline(always)]
        pub const fn ioboostcken(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "IO BOOSTER clock enable"]
        #[inline(always)]
        pub const fn set_ioboostcken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "RCC_LCO output enable on PA10, also in Deepstop"]
        #[must_use]
        #[inline(always)]
        pub const fn lcoen(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "RCC_LCO output enable on PA10, also in Deepstop"]
        #[inline(always)]
        pub const fn set_lcoen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Selection of I2S clock for SPI3. The I2S clock frequency must be higher or equal to the system clock."]
        #[must_use]
        #[inline(always)]
        pub const fn spi3i2sclksel(&self) -> super::vals::Spi3i2sclksel {
            let val = (self.0 >> 22usize) & 0x03;
            super::vals::Spi3i2sclksel::from_bits(val as u8)
        }
        #[doc = "Selection of I2S clock for SPI3. The I2S clock frequency must be higher or equal to the system clock."]
        #[inline(always)]
        pub const fn set_spi3i2sclksel(&mut self, val: super::vals::Spi3i2sclksel) {
            self.0 = (self.0 & !(0x03 << 22usize)) | (((val.to_bits() as u32) & 0x03) << 22usize);
        }
        #[doc = "Low speed Configurable Clock Output Selection. Set and reset by software. Glitches propagation possible. Reset source only for this field: PORESETn."]
        #[must_use]
        #[inline(always)]
        pub const fn lcosel(&self) -> super::vals::Lcosel {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Lcosel::from_bits(val as u8)
        }
        #[doc = "Low speed Configurable Clock Output Selection. Set and reset by software. Glitches propagation possible. Reset source only for this field: PORESETn."]
        #[inline(always)]
        pub const fn set_lcosel(&mut self, val: super::vals::Lcosel) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Main Configurable Clock Output Selection. Set and reset by software. Glitches propagation possible."]
        #[must_use]
        #[inline(always)]
        pub const fn mcosel(&self) -> super::vals::Mcosel {
            let val = (self.0 >> 26usize) & 0x07;
            super::vals::Mcosel::from_bits(val as u8)
        }
        #[doc = "Main Configurable Clock Output Selection. Set and reset by software. Glitches propagation possible."]
        #[inline(always)]
        pub const fn set_mcosel(&mut self, val: super::vals::Mcosel) {
            self.0 = (self.0 & !(0x07 << 26usize)) | (((val.to_bits() as u32) & 0x07) << 26usize);
        }
        #[doc = "Configurable Clock Output Prescaler. Set and reset by software. Glitches propagation if CCOPRE is modified after CCO output is enabled. Others: not used."]
        #[must_use]
        #[inline(always)]
        pub const fn ccopre(&self) -> super::vals::Ccopre {
            let val = (self.0 >> 29usize) & 0x07;
            super::vals::Ccopre::from_bits(val as u8)
        }
        #[doc = "Configurable Clock Output Prescaler. Set and reset by software. Glitches propagation if CCOPRE is modified after CCO output is enabled. Others: not used."]
        #[inline(always)]
        pub const fn set_ccopre(&mut self, val: super::vals::Ccopre) {
            self.0 = (self.0 & !(0x07 << 29usize)) | (((val.to_bits() as u32) & 0x07) << 29usize);
        }
    }
    impl Default for Cfgr {
        #[inline(always)]
        fn default() -> Cfgr {
            Cfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfgr")
                .field("hsesel", &self.hsesel())
                .field("stophsi", &self.stophsi())
                .field("hsesel_status", &self.hsesel_status())
                .field("clksysdiv", &self.clksysdiv())
                .field("clksysdiv_status", &self.clksysdiv_status())
                .field("smpsdiv", &self.smpsdiv())
                .field("lpuclksel", &self.lpuclksel())
                .field("clkslowsel", &self.clkslowsel())
                .field("ioboosten", &self.ioboosten())
                .field("ioboostcken", &self.ioboostcken())
                .field("lcoen", &self.lcoen())
                .field("spi3i2sclksel", &self.spi3i2sclksel())
                .field("lcosel", &self.lcosel())
                .field("mcosel", &self.mcosel())
                .field("ccopre", &self.ccopre())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfgr {{ hsesel: {=bool:?}, stophsi: {=bool:?}, hsesel_status: {=bool:?}, clksysdiv: {:?}, clksysdiv_status: {:?}, smpsdiv: {:?}, lpuclksel: {:?}, clkslowsel: {:?}, ioboosten: {=bool:?}, ioboostcken: {=bool:?}, lcoen: {=bool:?}, spi3i2sclksel: {:?}, lcosel: {:?}, mcosel: {:?}, ccopre: {:?} }}",
                self.hsesel(),
                self.stophsi(),
                self.hsesel_status(),
                self.clksysdiv(),
                self.clksysdiv_status(),
                self.smpsdiv(),
                self.lpuclksel(),
                self.clkslowsel(),
                self.ioboosten(),
                self.ioboostcken(),
                self.lcoen(),
                self.spi3i2sclksel(),
                self.lcosel(),
                self.mcosel(),
                self.ccopre()
            )
        }
    }
    #[doc = "Clock interrupt enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cier(pub u32);
    impl Cier {
        #[doc = "LSI Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by internal RC 32 kHz oscillator stabilization."]
        #[must_use]
        #[inline(always)]
        pub const fn lsirdyie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "LSI Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by internal RC 32 kHz oscillator stabilization."]
        #[inline(always)]
        pub const fn set_lsirdyie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "LSE Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the external 32 kHz oscillator stabilization."]
        #[must_use]
        #[inline(always)]
        pub const fn lserdyie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "LSE Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the external 32 kHz oscillator stabilization."]
        #[inline(always)]
        pub const fn set_lserdyie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "HSI Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the internal RC 64MHz oscillator stabilization."]
        #[must_use]
        #[inline(always)]
        pub const fn hsirdyie(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "HSI Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the internal RC 64MHz oscillator stabilization."]
        #[inline(always)]
        pub const fn set_hsirdyie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "HSE Ready Interrupt Enable Set and reset by software to enable/disable interrupt caused by the external HSE oscillator stabilization."]
        #[must_use]
        #[inline(always)]
        pub const fn hserdyie(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "HSE Ready Interrupt Enable Set and reset by software to enable/disable interrupt caused by the external HSE oscillator stabilization."]
        #[inline(always)]
        pub const fn set_hserdyie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "HSI PLL Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the HSI 64MHz PLL locked on HSE."]
        #[must_use]
        #[inline(always)]
        pub const fn hsipllrdyie(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "HSI PLL Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the HSI 64MHz PLL locked on HSE."]
        #[inline(always)]
        pub const fn set_hsipllrdyie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "HSIPLLUNLOCKDETIE: HSI PLL unlock detection Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the HSI 64MHz PLL unlock."]
        #[must_use]
        #[inline(always)]
        pub const fn hsipllunlockdetie(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "HSIPLLUNLOCKDETIE: HSI PLL unlock detection Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the HSI 64MHz PLL unlock."]
        #[inline(always)]
        pub const fn set_hsipllunlockdetie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "RTCRSTIE: RTC reset end Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the RTC reset end."]
        #[must_use]
        #[inline(always)]
        pub const fn rtcrstie(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "RTCRSTIE: RTC reset end Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the RTC reset end."]
        #[inline(always)]
        pub const fn set_rtcrstie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "WDGRSTIE: Watchdog reset end Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the watchdog reset end."]
        #[must_use]
        #[inline(always)]
        pub const fn wdgrstie(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "WDGRSTIE: Watchdog reset end Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the watchdog reset end."]
        #[inline(always)]
        pub const fn set_wdgrstie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "LPURSTIE: LPUART reset release interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lpurstie(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "LPURSTIE: LPUART reset release interrupt enable."]
        #[inline(always)]
        pub const fn set_lpurstie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
    }
    impl Default for Cier {
        #[inline(always)]
        fn default() -> Cier {
            Cier(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cier {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cier")
                .field("lsirdyie", &self.lsirdyie())
                .field("lserdyie", &self.lserdyie())
                .field("hsirdyie", &self.hsirdyie())
                .field("hserdyie", &self.hserdyie())
                .field("hsipllrdyie", &self.hsipllrdyie())
                .field("hsipllunlockdetie", &self.hsipllunlockdetie())
                .field("rtcrstie", &self.rtcrstie())
                .field("wdgrstie", &self.wdgrstie())
                .field("lpurstie", &self.lpurstie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cier {{ lsirdyie: {=bool:?}, lserdyie: {=bool:?}, hsirdyie: {=bool:?}, hserdyie: {=bool:?}, hsipllrdyie: {=bool:?}, hsipllunlockdetie: {=bool:?}, rtcrstie: {=bool:?}, wdgrstie: {=bool:?}, lpurstie: {=bool:?} }}",
                self.lsirdyie(),
                self.lserdyie(),
                self.hsirdyie(),
                self.hserdyie(),
                self.hsipllrdyie(),
                self.hsipllunlockdetie(),
                self.rtcrstie(),
                self.wdgrstie(),
                self.lpurstie()
            )
        }
    }
    #[doc = "Clock interrupt flag register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cifr(pub u32);
    impl Cifr {
        #[doc = "LSI Ready Interrupt flag Set by hardware when LSI clock becomes stable."]
        #[must_use]
        #[inline(always)]
        pub const fn lsirdyf(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "LSI Ready Interrupt flag Set by hardware when LSI clock becomes stable."]
        #[inline(always)]
        pub const fn set_lsirdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "LSE Ready Interrupt Flag. Set by hardware when LSE clock becomes stable."]
        #[must_use]
        #[inline(always)]
        pub const fn lserdyf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "LSE Ready Interrupt Flag. Set by hardware when LSE clock becomes stable."]
        #[inline(always)]
        pub const fn set_lserdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "HSI Ready Interrupt Flag. Set by hardware when HSI becomes stable."]
        #[must_use]
        #[inline(always)]
        pub const fn hsirdyf(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "HSI Ready Interrupt Flag. Set by hardware when HSI becomes stable."]
        #[inline(always)]
        pub const fn set_hsirdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "HSE Ready Interrupt Flag. Set by hardware when HSE becomes stable."]
        #[must_use]
        #[inline(always)]
        pub const fn hserdyf(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "HSE Ready Interrupt Flag. Set by hardware when HSE becomes stable."]
        #[inline(always)]
        pub const fn set_hserdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "HSI PLL Ready Interrupt Flag. Set by hardware when HSI PLL 64MHz becomes stable."]
        #[must_use]
        #[inline(always)]
        pub const fn hsipllrdyf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "HSI PLL Ready Interrupt Flag. Set by hardware when HSI PLL 64MHz becomes stable."]
        #[inline(always)]
        pub const fn set_hsipllrdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "HSIPLLUNLOCKDETIF: HSI PLL unlock detection Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn hsipllunlockdetf(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "HSIPLLUNLOCKDETIF: HSI PLL unlock detection Interrupt Flag."]
        #[inline(always)]
        pub const fn set_hsipllunlockdetf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "RTC reset end Interrupt Flag. Raised when reset is released on 32kHz clock."]
        #[must_use]
        #[inline(always)]
        pub const fn rtcrstf(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "RTC reset end Interrupt Flag. Raised when reset is released on 32kHz clock."]
        #[inline(always)]
        pub const fn set_rtcrstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "WDG reset end Interrupt Flag. Raised when reset is released on 32kHz clock."]
        #[must_use]
        #[inline(always)]
        pub const fn wdgrstf(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "WDG reset end Interrupt Flag. Raised when reset is released on 32kHz clock."]
        #[inline(always)]
        pub const fn set_wdgrstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "LPUART reset release flag."]
        #[must_use]
        #[inline(always)]
        pub const fn lpurstf(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "LPUART reset release flag."]
        #[inline(always)]
        pub const fn set_lpurstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
    }
    impl Default for Cifr {
        #[inline(always)]
        fn default() -> Cifr {
            Cifr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cifr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cifr")
                .field("lsirdyf", &self.lsirdyf())
                .field("lserdyf", &self.lserdyf())
                .field("hsirdyf", &self.hsirdyf())
                .field("hserdyf", &self.hserdyf())
                .field("hsipllrdyf", &self.hsipllrdyf())
                .field("hsipllunlockdetf", &self.hsipllunlockdetf())
                .field("rtcrstf", &self.rtcrstf())
                .field("wdgrstf", &self.wdgrstf())
                .field("lpurstf", &self.lpurstf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cifr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cifr {{ lsirdyf: {=bool:?}, lserdyf: {=bool:?}, hsirdyf: {=bool:?}, hserdyf: {=bool:?}, hsipllrdyf: {=bool:?}, hsipllunlockdetf: {=bool:?}, rtcrstf: {=bool:?}, wdgrstf: {=bool:?}, lpurstf: {=bool:?} }}",
                self.lsirdyf(),
                self.lserdyf(),
                self.hsirdyf(),
                self.hserdyf(),
                self.hsipllrdyf(),
                self.hsipllunlockdetf(),
                self.rtcrstf(),
                self.wdgrstf(),
                self.lpurstf()
            )
        }
    }
    #[doc = "Clock sources control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Internal Low Speed oscillator enable Set and reset by software. Reset source only for this field: PORESETn."]
        #[must_use]
        #[inline(always)]
        pub const fn lsion(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Internal Low Speed oscillator enable Set and reset by software. Reset source only for this field: PORESETn."]
        #[inline(always)]
        pub const fn set_lsion(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Internal Low Speed oscillator Ready Set and reset by hardware to indicate when the Low Speed Internal RC oscillator is stable. Reset source only for this field: PORESETn."]
        #[must_use]
        #[inline(always)]
        pub const fn lsirdy(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Internal Low Speed oscillator Ready Set and reset by hardware to indicate when the Low Speed Internal RC oscillator is stable. Reset source only for this field: PORESETn."]
        #[inline(always)]
        pub const fn set_lsirdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "External Low Speed Clock enable. Set and reset by software. Reset source only for this field: PORESETn."]
        #[must_use]
        #[inline(always)]
        pub const fn lseon(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "External Low Speed Clock enable. Set and reset by software. Reset source only for this field: PORESETn."]
        #[inline(always)]
        pub const fn set_lseon(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "External Low Speed Clock ready flag. Set by hardware to indicate that LSE oscillator is stable."]
        #[must_use]
        #[inline(always)]
        pub const fn lserdy(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "External Low Speed Clock ready flag. Set by hardware to indicate that LSE oscillator is stable."]
        #[inline(always)]
        pub const fn set_lserdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "External Low Speed Clock bypass. Set and reset by software. Reset source only for this field: PORESETn."]
        #[must_use]
        #[inline(always)]
        pub const fn lsebyp(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "External Low Speed Clock bypass. Set and reset by software. Reset source only for this field: PORESETn."]
        #[inline(always)]
        pub const fn set_lsebyp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Lock detector Nstop value When start_stop signal is high; a counter is incremented every 16 MHz clock cycle. When the counter reaches (NSTOP+1) x 64 value, the lock_det signal is set high indicating that the PLL is locked. As soon as the start_stop signal is low the counter is reset to 0."]
        #[must_use]
        #[inline(always)]
        pub const fn lockdet_nstop(&self) -> u8 {
            let val = (self.0 >> 7usize) & 0x07;
            val as u8
        }
        #[doc = "Lock detector Nstop value When start_stop signal is high; a counter is incremented every 16 MHz clock cycle. When the counter reaches (NSTOP+1) x 64 value, the lock_det signal is set high indicating that the PLL is locked. As soon as the start_stop signal is low the counter is reset to 0."]
        #[inline(always)]
        pub const fn set_lockdet_nstop(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 7usize)) | (((val as u32) & 0x07) << 7usize);
        }
        #[doc = "Internal High Speed clock ready flag. Set by hardware to indicate that internal RC 64MHz oscillator is stable. This bit is activated only if the RC is enabled by HSION (it is not activated if the RC is enabled by an IP request)."]
        #[must_use]
        #[inline(always)]
        pub const fn hsirdy(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Internal High Speed clock ready flag. Set by hardware to indicate that internal RC 64MHz oscillator is stable. This bit is activated only if the RC is enabled by HSION (it is not activated if the RC is enabled by an IP request)."]
        #[inline(always)]
        pub const fn set_hsirdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "External High Speed Clock Buffer for PLL RF2G4 enable. Set and reset by software."]
        #[must_use]
        #[inline(always)]
        pub const fn hsepllbufon(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "External High Speed Clock Buffer for PLL RF2G4 enable. Set and reset by software."]
        #[inline(always)]
        pub const fn set_hsepllbufon(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Internal High Speed Clock PLL enable."]
        #[must_use]
        #[inline(always)]
        pub const fn hsipllon(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Internal High Speed Clock PLL enable."]
        #[inline(always)]
        pub const fn set_hsipllon(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Internal High Speed Clock PLL ready flag."]
        #[must_use]
        #[inline(always)]
        pub const fn hsipllrdy(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Internal High Speed Clock PLL ready flag."]
        #[inline(always)]
        pub const fn set_hsipllrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Force MR_BLE active transmission status (for debug purpose). Not documented in the reference manual (bit 15 reserved), only in the CMSIS header."]
        #[must_use]
        #[inline(always)]
        pub const fn fmrat(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Force MR_BLE active transmission status (for debug purpose). Not documented in the reference manual (bit 15 reserved), only in the CMSIS header."]
        #[inline(always)]
        pub const fn set_fmrat(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "External High Speed Clock enable. Set and reset by software. in low power mode, HSE is turned off."]
        #[must_use]
        #[inline(always)]
        pub const fn hseon(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "External High Speed Clock enable. Set and reset by software. in low power mode, HSE is turned off."]
        #[inline(always)]
        pub const fn set_hseon(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "External High Speed Clock ready flag. Set by hardware to indicate that HSE oscillator is stable."]
        #[must_use]
        #[inline(always)]
        pub const fn hserdy(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "External High Speed Clock ready flag. Set by hardware to indicate that HSE oscillator is stable."]
        #[inline(always)]
        pub const fn set_hserdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
    }
    impl Default for Cr {
        #[inline(always)]
        fn default() -> Cr {
            Cr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr")
                .field("lsion", &self.lsion())
                .field("lsirdy", &self.lsirdy())
                .field("lseon", &self.lseon())
                .field("lserdy", &self.lserdy())
                .field("lsebyp", &self.lsebyp())
                .field("lockdet_nstop", &self.lockdet_nstop())
                .field("hsirdy", &self.hsirdy())
                .field("hsepllbufon", &self.hsepllbufon())
                .field("hsipllon", &self.hsipllon())
                .field("hsipllrdy", &self.hsipllrdy())
                .field("fmrat", &self.fmrat())
                .field("hseon", &self.hseon())
                .field("hserdy", &self.hserdy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ lsion: {=bool:?}, lsirdy: {=bool:?}, lseon: {=bool:?}, lserdy: {=bool:?}, lsebyp: {=bool:?}, lockdet_nstop: {=u8:?}, hsirdy: {=bool:?}, hsepllbufon: {=bool:?}, hsipllon: {=bool:?}, hsipllrdy: {=bool:?}, fmrat: {=bool:?}, hseon: {=bool:?}, hserdy: {=bool:?} }}",
                self.lsion(),
                self.lsirdy(),
                self.lseon(),
                self.lserdy(),
                self.lsebyp(),
                self.lockdet_nstop(),
                self.hsirdy(),
                self.hsepllbufon(),
                self.hsipllon(),
                self.hsipllrdy(),
                self.fmrat(),
                self.hseon(),
                self.hserdy()
            )
        }
    }
    #[doc = "Clock switch command register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cscmdr(pub u32);
    impl Cscmdr {
        #[doc = "Request for system clock switching Cleared by hardware when system clock frequency switch is done."]
        #[must_use]
        #[inline(always)]
        pub const fn request(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Request for system clock switching Cleared by hardware when system clock frequency switch is done."]
        #[inline(always)]
        pub const fn set_request(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "System clock requested division factor from HSI_64M (same format as RCC_CFGR.CLKSYSDIV)"]
        #[must_use]
        #[inline(always)]
        pub const fn clksysdiv_req(&self) -> super::vals::Clksysdiv {
            let val = (self.0 >> 1usize) & 0x07;
            super::vals::Clksysdiv::from_bits(val as u8)
        }
        #[doc = "System clock requested division factor from HSI_64M (same format as RCC_CFGR.CLKSYSDIV)"]
        #[inline(always)]
        pub const fn set_clksysdiv_req(&mut self, val: super::vals::Clksysdiv) {
            self.0 = (self.0 & !(0x07 << 1usize)) | (((val.to_bits() as u32) & 0x07) << 1usize);
        }
        #[doc = "Status of clock switch sequence."]
        #[must_use]
        #[inline(always)]
        pub const fn status(&self) -> super::vals::Status {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Status::from_bits(val as u8)
        }
        #[doc = "Status of clock switch sequence."]
        #[inline(always)]
        pub const fn set_status(&mut self, val: super::vals::Status) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "End of sequence Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the clock system switch."]
        #[must_use]
        #[inline(always)]
        pub const fn eofseq_ie(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "End of sequence Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the clock system switch."]
        #[inline(always)]
        pub const fn set_eofseq_ie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "End of Sequence flag Set by hardware when clock system swtich is ended."]
        #[must_use]
        #[inline(always)]
        pub const fn eofseq_irq(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "End of Sequence flag Set by hardware when clock system swtich is ended."]
        #[inline(always)]
        pub const fn set_eofseq_irq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for Cscmdr {
        #[inline(always)]
        fn default() -> Cscmdr {
            Cscmdr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cscmdr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cscmdr")
                .field("request", &self.request())
                .field("clksysdiv_req", &self.clksysdiv_req())
                .field("status", &self.status())
                .field("eofseq_ie", &self.eofseq_ie())
                .field("eofseq_irq", &self.eofseq_irq())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cscmdr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cscmdr {{ request: {=bool:?}, clksysdiv_req: {:?}, status: {:?}, eofseq_ie: {=bool:?}, eofseq_irq: {=bool:?} }}",
                self.request(),
                self.clksysdiv_req(),
                self.status(),
                self.eofseq_ie(),
                self.eofseq_irq()
            )
        }
    }
    #[doc = "Clock control and reset status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csr(pub u32);
    impl Csr {
        #[doc = "Remove reset flag Set by software to clear the value of the reset flags. It auto clears by HW after clearing reason flags."]
        #[must_use]
        #[inline(always)]
        pub const fn rmvf(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Remove reset flag Set by software to clear the value of the reset flags. It auto clears by HW after clearing reason flags."]
        #[inline(always)]
        pub const fn set_rmvf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "SYSTEM reset flag Reset by software by writing the RMVF bit. Set by hardware when a reset from pad occurs."]
        #[must_use]
        #[inline(always)]
        pub const fn padrstf(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "SYSTEM reset flag Reset by software by writing the RMVF bit. Set by hardware when a reset from pad occurs."]
        #[inline(always)]
        pub const fn set_padrstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "POWER reset flag Reset by software by writing the RMVF bit. Set by hardware when a power reset occurs from LPMURESET block."]
        #[must_use]
        #[inline(always)]
        pub const fn porrstf(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "POWER reset flag Reset by software by writing the RMVF bit. Set by hardware when a power reset occurs from LPMURESET block."]
        #[inline(always)]
        pub const fn set_porrstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Software reset flag Reset by software by writing the RMVF bit. Set by hardware when a software reset occurs."]
        #[must_use]
        #[inline(always)]
        pub const fn sftrstf(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Software reset flag Reset by software by writing the RMVF bit. Set by hardware when a software reset occurs."]
        #[inline(always)]
        pub const fn set_sftrstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Watchdog reset flag Reset by software by writing the RMVF bit. Set by hardware when a watchdog reset from V33 domain occurs."]
        #[must_use]
        #[inline(always)]
        pub const fn wdgrstf(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Watchdog reset flag Reset by software by writing the RMVF bit. Set by hardware when a watchdog reset from V33 domain occurs."]
        #[inline(always)]
        pub const fn set_wdgrstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "LOCK UP reset flag from CM0 Reset by software by writing the RMVF bit. Set by hardware from unrecoverable exception CPU. It reset V12i domain, FLASH controller and peripherals."]
        #[must_use]
        #[inline(always)]
        pub const fn lockuprstf(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "LOCK UP reset flag from CM0 Reset by software by writing the RMVF bit. Set by hardware from unrecoverable exception CPU. It reset V12i domain, FLASH controller and peripherals."]
        #[inline(always)]
        pub const fn set_lockuprstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Csr {
        #[inline(always)]
        fn default() -> Csr {
            Csr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csr")
                .field("rmvf", &self.rmvf())
                .field("padrstf", &self.padrstf())
                .field("porrstf", &self.porrstf())
                .field("sftrstf", &self.sftrstf())
                .field("wdgrstf", &self.wdgrstf())
                .field("lockuprstf", &self.lockuprstf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csr {{ rmvf: {=bool:?}, padrstf: {=bool:?}, porrstf: {=bool:?}, sftrstf: {=bool:?}, wdgrstf: {=bool:?}, lockuprstf: {=bool:?} }}",
                self.rmvf(),
                self.padrstf(),
                self.porrstf(),
                self.sftrstf(),
                self.wdgrstf(),
                self.lockuprstf()
            )
        }
    }
    #[doc = "Clock sources software calibration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csswcr(pub u32);
    impl Csswcr {
        #[doc = "Low speed internal RC software trimming enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lsiswtrimen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Low speed internal RC software trimming enable."]
        #[inline(always)]
        pub const fn set_lsiswtrimen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Low speed internal RC trimming value set by software. Used instead of the trimming value loaded by hardware at reset if LSISWTRIMEN is set."]
        #[must_use]
        #[inline(always)]
        pub const fn lsiswbw(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x0f;
            val as u8
        }
        #[doc = "Low speed internal RC trimming value set by software. Used instead of the trimming value loaded by hardware at reset if LSISWTRIMEN is set."]
        #[inline(always)]
        pub const fn set_lsiswbw(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 1usize)) | (((val as u32) & 0x0f) << 1usize);
        }
        #[doc = "GM for the external 32kHz crystal."]
        #[must_use]
        #[inline(always)]
        pub const fn lsedrv(&self) -> super::vals::Lsedrv {
            let val = (self.0 >> 5usize) & 0x03;
            super::vals::Lsedrv::from_bits(val as u8)
        }
        #[doc = "GM for the external 32kHz crystal."]
        #[inline(always)]
        pub const fn set_lsedrv(&mut self, val: super::vals::Lsedrv) {
            self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u32) & 0x03) << 5usize);
        }
        #[doc = "High speed internal RC software trimming enable."]
        #[must_use]
        #[inline(always)]
        pub const fn hsiswtrimen(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "High speed internal RC software trimming enable."]
        #[inline(always)]
        pub const fn set_hsiswtrimen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "High speed clock trimming set by software. Used instead of the trimming value loaded by hardware at reset if HSISWTRIMEN is set."]
        #[must_use]
        #[inline(always)]
        pub const fn hsitrimsw(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x3f;
            val as u8
        }
        #[doc = "High speed clock trimming set by software. Used instead of the trimming value loaded by hardware at reset if HSISWTRIMEN is set."]
        #[inline(always)]
        pub const fn set_hsitrimsw(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 24usize)) | (((val as u32) & 0x3f) << 24usize);
        }
    }
    impl Default for Csswcr {
        #[inline(always)]
        fn default() -> Csswcr {
            Csswcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csswcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csswcr")
                .field("lsiswtrimen", &self.lsiswtrimen())
                .field("lsiswbw", &self.lsiswbw())
                .field("lsedrv", &self.lsedrv())
                .field("hsiswtrimen", &self.hsiswtrimen())
                .field("hsitrimsw", &self.hsitrimsw())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csswcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csswcr {{ lsiswtrimen: {=bool:?}, lsiswbw: {=u8:?}, lsedrv: {:?}, hsiswtrimen: {=bool:?}, hsitrimsw: {=u8:?} }}",
                self.lsiswtrimen(),
                self.lsiswbw(),
                self.lsedrv(),
                self.hsiswtrimen(),
                self.hsitrimsw()
            )
        }
    }
    #[doc = "RF high speed external register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rfhsecr(pub u32);
    impl Rfhsecr {
        #[doc = "RF-HSE capacitor bank tuning loaded by HW at reset. This field is read-only."]
        #[must_use]
        #[inline(always)]
        pub const fn xotune(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "RF-HSE capacitor bank tuning loaded by HW at reset. This field is read-only."]
        #[inline(always)]
        pub const fn set_xotune(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
    }
    impl Default for Rfhsecr {
        #[inline(always)]
        fn default() -> Rfhsecr {
            Rfhsecr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rfhsecr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rfhsecr").field("xotune", &self.xotune()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rfhsecr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Rfhsecr {{ xotune: {=u8:?} }}", self.xotune())
        }
    }
    #[doc = "RF software high speed external register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rfswhsecr(pub u32);
    impl Rfswhsecr {
        #[doc = "Sense Amplifier threshold Set by software."]
        #[must_use]
        #[inline(always)]
        pub const fn satrg(&self) -> super::vals::Satrg {
            let val = (self.0 >> 3usize) & 0x01;
            super::vals::Satrg::from_bits(val as u8)
        }
        #[doc = "Sense Amplifier threshold Set by software."]
        #[inline(always)]
        pub const fn set_satrg(&mut self, val: super::vals::Satrg) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
        }
        #[doc = "High Speed External XO current control Set by software."]
        #[must_use]
        #[inline(always)]
        pub const fn gmc(&self) -> super::vals::Gmc {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Gmc::from_bits(val as u8)
        }
        #[doc = "High Speed External XO current control Set by software."]
        #[inline(always)]
        pub const fn set_gmc(&mut self, val: super::vals::Gmc) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "RF-HSE capacitor bank tuning by SW enable Set by software."]
        #[must_use]
        #[inline(always)]
        pub const fn swxotuneen(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "RF-HSE capacitor bank tuning by SW enable Set by software."]
        #[inline(always)]
        pub const fn set_swxotuneen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "RF-HSE capacitor bank tuning value by SW Set by software."]
        #[must_use]
        #[inline(always)]
        pub const fn swxotune(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "RF-HSE capacitor bank tuning value by SW Set by software."]
        #[inline(always)]
        pub const fn set_swxotune(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
    }
    impl Default for Rfswhsecr {
        #[inline(always)]
        fn default() -> Rfswhsecr {
            Rfswhsecr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rfswhsecr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rfswhsecr")
                .field("satrg", &self.satrg())
                .field("gmc", &self.gmc())
                .field("swxotuneen", &self.swxotuneen())
                .field("swxotune", &self.swxotune())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rfswhsecr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rfswhsecr {{ satrg: {:?}, gmc: {:?}, swxotuneen: {=bool:?}, swxotune: {=u8:?} }}",
                self.satrg(),
                self.gmc(),
                self.swxotuneen(),
                self.swxotune()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ccopre {
        #[doc = "CCO clock is divided by 1."]
        Div1 = 0x0,
        #[doc = "CCO clock is divided by 2."]
        Div2 = 0x01,
        #[doc = "CCO clock is divided by 4."]
        Div4 = 0x02,
        #[doc = "CCO clock is divided by 8."]
        Div8 = 0x03,
        #[doc = "CCO clock is divided by 16."]
        Div16 = 0x04,
        #[doc = "CCO clock is divided by 32."]
        Div32 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Ccopre {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ccopre {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ccopre {
        #[inline(always)]
        fn from(val: u8) -> Ccopre {
            Ccopre::from_bits(val)
        }
    }
    impl From<Ccopre> for u8 {
        #[inline(always)]
        fn from(val: Ccopre) -> u8 {
            Ccopre::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Clkblediv {
        #[doc = "MR_BLE clock is 32 MHz"]
        MHz32 = 0x0,
        #[doc = "MR_BLE clock is 16 MHz"]
        MHz16 = 0x01,
    }
    impl Clkblediv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Clkblediv {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Clkblediv {
        #[inline(always)]
        fn from(val: u8) -> Clkblediv {
            Clkblediv::from_bits(val)
        }
    }
    impl From<Clkblediv> for u8 {
        #[inline(always)]
        fn from(val: Clkblediv) -> u8 {
            Clkblediv::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Clkslowsel {
        _RESERVED_0 = 0x0,
        #[doc = "LSE oscillator clock used as slow clock"]
        Lse = 0x01,
        #[doc = "LSI oscillator clock used as slow clock"]
        Lsi = 0x02,
        #[doc = "16 MHz divided by 512 used as slow clock"]
        HsiDiv2048 = 0x03,
    }
    impl Clkslowsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Clkslowsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Clkslowsel {
        #[inline(always)]
        fn from(val: u8) -> Clkslowsel {
            Clkslowsel::from_bits(val)
        }
    }
    impl From<Clkslowsel> for u8 {
        #[inline(always)]
        fn from(val: Clkslowsel) -> u8 {
            Clkslowsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Clksysdiv {
        #[doc = "System clock frequency is 64 MHz (not available when HSESEL=1)"]
        Div1 = 0x0,
        #[doc = "System clock frequency is 32 MHz"]
        Div2 = 0x01,
        #[doc = "System clock frequency is 16 MHz"]
        Div4 = 0x02,
        #[doc = "System clock frequency is 8 MHz"]
        Div8 = 0x03,
        #[doc = "System clock frequency is 4 MHz"]
        Div16 = 0x04,
        #[doc = "System clock frequency is 2 MHz"]
        Div32 = 0x05,
        #[doc = "System clock frequency is 1 MHz"]
        Div64 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Clksysdiv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Clksysdiv {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Clksysdiv {
        #[inline(always)]
        fn from(val: u8) -> Clksysdiv {
            Clksysdiv::from_bits(val)
        }
    }
    impl From<Clksysdiv> for u8 {
        #[inline(always)]
        fn from(val: Clksysdiv) -> u8 {
            Clksysdiv::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Gmc {
        #[doc = "Max 0.18 mA/V"]
        Gm0_18 = 0x0,
        #[doc = "Max 0.57 mA/V"]
        Gm0_57 = 0x01,
        #[doc = "Max 0.78 mA/V"]
        Gm0_78 = 0x02,
        #[doc = "Max 1.13 mA/V (default)"]
        Gm1_13 = 0x03,
        #[doc = "Max 0.61 mA/V"]
        Gm0_61 = 0x04,
        #[doc = "Max 1.65 mA/V"]
        Gm1_65 = 0x05,
        #[doc = "Max 2.12 mA/V"]
        Gm2_12 = 0x06,
        #[doc = "Max 2.84 mA/V"]
        Gm2_84 = 0x07,
    }
    impl Gmc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Gmc {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Gmc {
        #[inline(always)]
        fn from(val: u8) -> Gmc {
            Gmc::from_bits(val)
        }
    }
    impl From<Gmc> for u8 {
        #[inline(always)]
        fn from(val: Gmc) -> u8 {
            Gmc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lcosel {
        #[doc = "LCO output disabled, no clock on LCO"]
        Disable = 0x0,
        _RESERVED_1 = 0x01,
        #[doc = "LSI oscillator clock selected"]
        Lsi = 0x02,
        #[doc = "LSE oscillator clock selected"]
        Lse = 0x03,
    }
    impl Lcosel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lcosel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lcosel {
        #[inline(always)]
        fn from(val: u8) -> Lcosel {
            Lcosel::from_bits(val)
        }
    }
    impl From<Lcosel> for u8 {
        #[inline(always)]
        fn from(val: Lcosel) -> u8 {
            Lcosel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lpuclksel {
        #[doc = "16MHz peripheral clock (default)."]
        Always16mHz = 0x0,
        #[doc = "LSE clock."]
        Lse = 0x01,
    }
    impl Lpuclksel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lpuclksel {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lpuclksel {
        #[inline(always)]
        fn from(val: u8) -> Lpuclksel {
            Lpuclksel::from_bits(val)
        }
    }
    impl From<Lpuclksel> for u8 {
        #[inline(always)]
        fn from(val: Lpuclksel) -> u8 {
            Lpuclksel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lsedrv {
        #[doc = "Low drive capability."]
        Low = 0x0,
        #[doc = "Medium-low drive capability."]
        MediumLow = 0x01,
        #[doc = "Medium-high drive capability."]
        MediumHigh = 0x02,
        #[doc = "High drive capability."]
        High = 0x03,
    }
    impl Lsedrv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lsedrv {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lsedrv {
        #[inline(always)]
        fn from(val: u8) -> Lsedrv {
            Lsedrv::from_bits(val)
        }
    }
    impl From<Lsedrv> for u8 {
        #[inline(always)]
        fn from(val: Lsedrv) -> u8 {
            Lsedrv::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mcosel {
        #[doc = "MCO output disabled, no clock on MCO"]
        Disable = 0x0,
        #[doc = "System clock selected"]
        Sys = 0x01,
        _RESERVED_2 = 0x02,
        #[doc = "HSI_64M (RC64MPLL block output clock) selected"]
        Hsi = 0x03,
        #[doc = "HSE (external 32 MHz oscillator) selected"]
        Hse = 0x04,
        #[doc = "HSI_64M divided by 2048 (16 MHz divided by 512) selected"]
        HsiDiv2048 = 0x05,
        #[doc = "SMPS clock selected"]
        Smps = 0x06,
        #[doc = "ADC clock selected"]
        Adc = 0x07,
    }
    impl Mcosel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mcosel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Mcosel {
        #[inline(always)]
        fn from(val: u8) -> Mcosel {
            Mcosel::from_bits(val)
        }
    }
    impl From<Mcosel> for u8 {
        #[inline(always)]
        fn from(val: Mcosel) -> u8 {
            Mcosel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Satrg {
        #[doc = "the bias current is confronted to a reference current with a ratio of 1/2."]
        Ratio1_2 = 0x0,
        #[doc = "the bias current is confronted to a reference current with a ratio of 3/4."]
        Ratio3_4 = 0x01,
    }
    impl Satrg {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Satrg {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Satrg {
        #[inline(always)]
        fn from(val: u8) -> Satrg {
            Satrg::from_bits(val)
        }
    }
    impl From<Satrg> for u8 {
        #[inline(always)]
        fn from(val: Satrg) -> u8 {
            Satrg::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Smpsdiv {
        #[doc = "SMPS clock is 8 MHz"]
        MHz8 = 0x0,
        #[doc = "SMPS clock is 4 MHz"]
        MHz4 = 0x01,
    }
    impl Smpsdiv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Smpsdiv {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Smpsdiv {
        #[inline(always)]
        fn from(val: u8) -> Smpsdiv {
            Smpsdiv::from_bits(val)
        }
    }
    impl From<Smpsdiv> for u8 {
        #[inline(always)]
        fn from(val: Smpsdiv) -> u8 {
            Smpsdiv::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Spi3i2sclksel {
        #[doc = "16 MHz peripheral clock (default)"]
        MHz16 = 0x0,
        #[doc = "32 MHz peripheral clock"]
        MHz32 = 0x01,
        #[doc = "64 MHz peripheral clock (only when HSESEL=0). Value 3 also selects 64 MHz."]
        MHz64 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Spi3i2sclksel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Spi3i2sclksel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Spi3i2sclksel {
        #[inline(always)]
        fn from(val: u8) -> Spi3i2sclksel {
            Spi3i2sclksel::from_bits(val)
        }
    }
    impl From<Spi3i2sclksel> for u8 {
        #[inline(always)]
        fn from(val: Spi3i2sclksel) -> u8 {
            Spi3i2sclksel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Status {
        #[doc = "IDLE no switch requested."]
        Idle = 0x0,
        #[doc = "ONGOING clock frequency switch is ongoing."]
        Ongoing = 0x01,
        #[doc = "DONE clock frequency switch done."]
        Done = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Status {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Status {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Status {
        #[inline(always)]
        fn from(val: u8) -> Status {
            Status::from_bits(val)
        }
    }
    impl From<Status> for u8 {
        #[inline(always)]
        fn from(val: Status) -> u8 {
            Status::to_bits(val)
        }
    }
}
