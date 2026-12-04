#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Block-based memory protection controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mpcbb {
    ptr: *mut u8,
}
unsafe impl Send for Mpcbb {}
unsafe impl Sync for Mpcbb {}
impl Mpcbb {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "MPCBB privilege configuration for super-block register."]
    #[inline(always)]
    pub const fn privcfgr(self, n: usize) -> crate::common::Reg<regs::Privcfgr, crate::common::RW> {
        assert!(n < 32usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize + n * 4usize) as _) }
    }
}
#[doc = "Privilege controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tzsc {
    ptr: *mut u8,
}
unsafe impl Send for Tzsc {}
unsafe impl Sync for Tzsc {}
impl Tzsc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "TZSC privilege configuration register 1."]
    #[inline(always)]
    pub const fn privcfgr1(self) -> crate::common::Reg<regs::Privcfgr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "TZSC privilege configuration register 2."]
    #[inline(always)]
    pub const fn privcfgr2(self) -> crate::common::Reg<regs::Privcfgr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "TZSC privilege configuration register 3."]
    #[inline(always)]
    pub const fn privcfgr3(self) -> crate::common::Reg<regs::Privcfgr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "TZSC memory 4 sub-region A watermark configuration register."]
    #[inline(always)]
    pub const fn mpcwm4acfgr(self) -> crate::common::Reg<regs::Mpcwmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "TZSC memory 4 sub-region A watermark register."]
    #[inline(always)]
    pub const fn mpcwm4ar(self) -> crate::common::Reg<regs::Mpcwmar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x74usize) as _) }
    }
}
pub mod regs {
    #[doc = "TZSC memory sub-region A watermark register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mpcwmar(pub u32);
    impl Mpcwmar {
        #[doc = "Start of sub-region A, in units of the watermark granularity, relative to the start of the region."]
        #[must_use]
        #[inline(always)]
        pub const fn suba_start(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Start of sub-region A, in units of the watermark granularity, relative to the start of the region."]
        #[inline(always)]
        pub const fn set_suba_start(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Length of sub-region A, in units of the watermark granularity. Zero disables the sub-region."]
        #[must_use]
        #[inline(always)]
        pub const fn suba_length(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Length of sub-region A, in units of the watermark granularity. Zero disables the sub-region."]
        #[inline(always)]
        pub const fn set_suba_length(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Mpcwmar {
        #[inline(always)]
        fn default() -> Mpcwmar {
            Mpcwmar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mpcwmar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mpcwmar")
                .field("suba_start", &self.suba_start())
                .field("suba_length", &self.suba_length())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mpcwmar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Mpcwmar {{ suba_start: {=u16:?}, suba_length: {=u16:?} }}",
                self.suba_start(),
                self.suba_length()
            )
        }
    }
    #[doc = "TZSC memory sub-region watermark configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mpcwmcfgr(pub u32);
    impl Mpcwmcfgr {
        #[doc = "Sub-region enable."]
        #[must_use]
        #[inline(always)]
        pub const fn sren(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Sub-region enable."]
        #[inline(always)]
        pub const fn set_sren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Sub-region lock. Once set, it can be cleared only by a system reset."]
        #[must_use]
        #[inline(always)]
        pub const fn srlock(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Sub-region lock. Once set, it can be cleared only by a system reset."]
        #[inline(always)]
        pub const fn set_srlock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Privileged sub-region. Taken into account only if SREN is set."]
        #[must_use]
        #[inline(always)]
        pub const fn priv_(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged sub-region. Taken into account only if SREN is set."]
        #[inline(always)]
        pub const fn set_priv_(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
    }
    impl Default for Mpcwmcfgr {
        #[inline(always)]
        fn default() -> Mpcwmcfgr {
            Mpcwmcfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mpcwmcfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mpcwmcfgr")
                .field("sren", &self.sren())
                .field("srlock", &self.srlock())
                .field("priv_", &self.priv_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mpcwmcfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Mpcwmcfgr {{ sren: {=bool:?}, srlock: {=bool:?}, priv_: {=bool:?} }}",
                self.sren(),
                self.srlock(),
                self.priv_()
            )
        }
    }
    #[doc = "MPCBB privilege configuration for super-block register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Privcfgr(pub u32);
    impl Privcfgr {
        #[doc = "Privileged configuration for block n of the super-block."]
        #[must_use]
        #[inline(always)]
        pub const fn priv_(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Privileged configuration for block n of the super-block."]
        #[inline(always)]
        pub const fn set_priv_(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Privcfgr {
        #[inline(always)]
        fn default() -> Privcfgr {
            Privcfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Privcfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Privcfgr")
                .field("priv_[0]", &self.priv_(0usize))
                .field("priv_[1]", &self.priv_(1usize))
                .field("priv_[2]", &self.priv_(2usize))
                .field("priv_[3]", &self.priv_(3usize))
                .field("priv_[4]", &self.priv_(4usize))
                .field("priv_[5]", &self.priv_(5usize))
                .field("priv_[6]", &self.priv_(6usize))
                .field("priv_[7]", &self.priv_(7usize))
                .field("priv_[8]", &self.priv_(8usize))
                .field("priv_[9]", &self.priv_(9usize))
                .field("priv_[10]", &self.priv_(10usize))
                .field("priv_[11]", &self.priv_(11usize))
                .field("priv_[12]", &self.priv_(12usize))
                .field("priv_[13]", &self.priv_(13usize))
                .field("priv_[14]", &self.priv_(14usize))
                .field("priv_[15]", &self.priv_(15usize))
                .field("priv_[16]", &self.priv_(16usize))
                .field("priv_[17]", &self.priv_(17usize))
                .field("priv_[18]", &self.priv_(18usize))
                .field("priv_[19]", &self.priv_(19usize))
                .field("priv_[20]", &self.priv_(20usize))
                .field("priv_[21]", &self.priv_(21usize))
                .field("priv_[22]", &self.priv_(22usize))
                .field("priv_[23]", &self.priv_(23usize))
                .field("priv_[24]", &self.priv_(24usize))
                .field("priv_[25]", &self.priv_(25usize))
                .field("priv_[26]", &self.priv_(26usize))
                .field("priv_[27]", &self.priv_(27usize))
                .field("priv_[28]", &self.priv_(28usize))
                .field("priv_[29]", &self.priv_(29usize))
                .field("priv_[30]", &self.priv_(30usize))
                .field("priv_[31]", &self.priv_(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr {{ priv_[0]: {=bool:?}, priv_[1]: {=bool:?}, priv_[2]: {=bool:?}, priv_[3]: {=bool:?}, priv_[4]: {=bool:?}, priv_[5]: {=bool:?}, priv_[6]: {=bool:?}, priv_[7]: {=bool:?}, priv_[8]: {=bool:?}, priv_[9]: {=bool:?}, priv_[10]: {=bool:?}, priv_[11]: {=bool:?}, priv_[12]: {=bool:?}, priv_[13]: {=bool:?}, priv_[14]: {=bool:?}, priv_[15]: {=bool:?}, priv_[16]: {=bool:?}, priv_[17]: {=bool:?}, priv_[18]: {=bool:?}, priv_[19]: {=bool:?}, priv_[20]: {=bool:?}, priv_[21]: {=bool:?}, priv_[22]: {=bool:?}, priv_[23]: {=bool:?}, priv_[24]: {=bool:?}, priv_[25]: {=bool:?}, priv_[26]: {=bool:?}, priv_[27]: {=bool:?}, priv_[28]: {=bool:?}, priv_[29]: {=bool:?}, priv_[30]: {=bool:?}, priv_[31]: {=bool:?} }}",
                self.priv_(0usize),
                self.priv_(1usize),
                self.priv_(2usize),
                self.priv_(3usize),
                self.priv_(4usize),
                self.priv_(5usize),
                self.priv_(6usize),
                self.priv_(7usize),
                self.priv_(8usize),
                self.priv_(9usize),
                self.priv_(10usize),
                self.priv_(11usize),
                self.priv_(12usize),
                self.priv_(13usize),
                self.priv_(14usize),
                self.priv_(15usize),
                self.priv_(16usize),
                self.priv_(17usize),
                self.priv_(18usize),
                self.priv_(19usize),
                self.priv_(20usize),
                self.priv_(21usize),
                self.priv_(22usize),
                self.priv_(23usize),
                self.priv_(24usize),
                self.priv_(25usize),
                self.priv_(26usize),
                self.priv_(27usize),
                self.priv_(28usize),
                self.priv_(29usize),
                self.priv_(30usize),
                self.priv_(31usize)
            )
        }
    }
    #[doc = "TZSC privilege configuration register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Privcfgr1(pub u32);
    impl Privcfgr1 {
        #[doc = "Privileged access mode for TIM2."]
        #[must_use]
        #[inline(always)]
        pub const fn tim2priv(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM2."]
        #[inline(always)]
        pub const fn set_tim2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Privileged access mode for TIM3."]
        #[must_use]
        #[inline(always)]
        pub const fn tim3priv(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM3."]
        #[inline(always)]
        pub const fn set_tim3priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Privileged access mode for TIM6."]
        #[must_use]
        #[inline(always)]
        pub const fn tim6priv(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM6."]
        #[inline(always)]
        pub const fn set_tim6priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Privileged access mode for TIM7."]
        #[must_use]
        #[inline(always)]
        pub const fn tim7priv(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM7."]
        #[inline(always)]
        pub const fn set_tim7priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Privileged access mode for WWDG."]
        #[must_use]
        #[inline(always)]
        pub const fn wwdgpriv(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for WWDG."]
        #[inline(always)]
        pub const fn set_wwdgpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Privileged access mode for IWDG."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdgpriv(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for IWDG."]
        #[inline(always)]
        pub const fn set_iwdgpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Privileged access mode for SPI2."]
        #[must_use]
        #[inline(always)]
        pub const fn spi2priv(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SPI2."]
        #[inline(always)]
        pub const fn set_spi2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Privileged access mode for SPI3."]
        #[must_use]
        #[inline(always)]
        pub const fn spi3priv(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SPI3."]
        #[inline(always)]
        pub const fn set_spi3priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Privileged access mode for USART2."]
        #[must_use]
        #[inline(always)]
        pub const fn usart2priv(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USART2."]
        #[inline(always)]
        pub const fn set_usart2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Privileged access mode for USART3."]
        #[must_use]
        #[inline(always)]
        pub const fn usart3priv(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USART3."]
        #[inline(always)]
        pub const fn set_usart3priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Privileged access mode for I2C1."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1priv(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I2C1."]
        #[inline(always)]
        pub const fn set_i2c1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Privileged access mode for I2C2."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c2priv(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I2C2."]
        #[inline(always)]
        pub const fn set_i2c2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Privileged access mode for I3C1."]
        #[must_use]
        #[inline(always)]
        pub const fn i3c1priv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I3C1."]
        #[inline(always)]
        pub const fn set_i3c1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Privileged access mode for CRS."]
        #[must_use]
        #[inline(always)]
        pub const fn crspriv(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for CRS."]
        #[inline(always)]
        pub const fn set_crspriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Privileged access mode for DAC1."]
        #[must_use]
        #[inline(always)]
        pub const fn dac1priv(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for DAC1."]
        #[inline(always)]
        pub const fn set_dac1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Privileged access mode for DTS."]
        #[must_use]
        #[inline(always)]
        pub const fn dtspriv(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for DTS."]
        #[inline(always)]
        pub const fn set_dtspriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Privileged access mode for LPTIM2."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim2priv(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for LPTIM2."]
        #[inline(always)]
        pub const fn set_lptim2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Privcfgr1 {
        #[inline(always)]
        fn default() -> Privcfgr1 {
            Privcfgr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Privcfgr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Privcfgr1")
                .field("tim2priv", &self.tim2priv())
                .field("tim3priv", &self.tim3priv())
                .field("tim6priv", &self.tim6priv())
                .field("tim7priv", &self.tim7priv())
                .field("wwdgpriv", &self.wwdgpriv())
                .field("iwdgpriv", &self.iwdgpriv())
                .field("spi2priv", &self.spi2priv())
                .field("spi3priv", &self.spi3priv())
                .field("usart2priv", &self.usart2priv())
                .field("usart3priv", &self.usart3priv())
                .field("i2c1priv", &self.i2c1priv())
                .field("i2c2priv", &self.i2c2priv())
                .field("i3c1priv", &self.i3c1priv())
                .field("crspriv", &self.crspriv())
                .field("dac1priv", &self.dac1priv())
                .field("dtspriv", &self.dtspriv())
                .field("lptim2priv", &self.lptim2priv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr1 {{ tim2priv: {=bool:?}, tim3priv: {=bool:?}, tim6priv: {=bool:?}, tim7priv: {=bool:?}, wwdgpriv: {=bool:?}, iwdgpriv: {=bool:?}, spi2priv: {=bool:?}, spi3priv: {=bool:?}, usart2priv: {=bool:?}, usart3priv: {=bool:?}, i2c1priv: {=bool:?}, i2c2priv: {=bool:?}, i3c1priv: {=bool:?}, crspriv: {=bool:?}, dac1priv: {=bool:?}, dtspriv: {=bool:?}, lptim2priv: {=bool:?} }}",
                self.tim2priv(),
                self.tim3priv(),
                self.tim6priv(),
                self.tim7priv(),
                self.wwdgpriv(),
                self.iwdgpriv(),
                self.spi2priv(),
                self.spi3priv(),
                self.usart2priv(),
                self.usart3priv(),
                self.i2c1priv(),
                self.i2c2priv(),
                self.i3c1priv(),
                self.crspriv(),
                self.dac1priv(),
                self.dtspriv(),
                self.lptim2priv()
            )
        }
    }
    #[doc = "TZSC privilege configuration register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Privcfgr2(pub u32);
    impl Privcfgr2 {
        #[doc = "Privileged access mode for FDCAN1."]
        #[must_use]
        #[inline(always)]
        pub const fn fdcan1priv(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for FDCAN1."]
        #[inline(always)]
        pub const fn set_fdcan1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Privileged access mode for OPAMP."]
        #[must_use]
        #[inline(always)]
        pub const fn opamppriv(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for OPAMP."]
        #[inline(always)]
        pub const fn set_opamppriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Privileged access mode for COMP."]
        #[must_use]
        #[inline(always)]
        pub const fn comppriv(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for COMP."]
        #[inline(always)]
        pub const fn set_comppriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Privileged access mode for TIM1."]
        #[must_use]
        #[inline(always)]
        pub const fn tim1priv(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM1."]
        #[inline(always)]
        pub const fn set_tim1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Privileged access mode for SPI1."]
        #[must_use]
        #[inline(always)]
        pub const fn spi1priv(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SPI1."]
        #[inline(always)]
        pub const fn set_spi1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Privileged access mode for USART1."]
        #[must_use]
        #[inline(always)]
        pub const fn usart1priv(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USART1."]
        #[inline(always)]
        pub const fn set_usart1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Privileged access mode for USB."]
        #[must_use]
        #[inline(always)]
        pub const fn usbpriv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USB."]
        #[inline(always)]
        pub const fn set_usbpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Privileged access mode for LPUART."]
        #[must_use]
        #[inline(always)]
        pub const fn lpuart1priv(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for LPUART."]
        #[inline(always)]
        pub const fn set_lpuart1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Privileged access mode for LPTIM1."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim1priv(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for LPTIM1."]
        #[inline(always)]
        pub const fn set_lptim1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
    }
    impl Default for Privcfgr2 {
        #[inline(always)]
        fn default() -> Privcfgr2 {
            Privcfgr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Privcfgr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Privcfgr2")
                .field("fdcan1priv", &self.fdcan1priv())
                .field("opamppriv", &self.opamppriv())
                .field("comppriv", &self.comppriv())
                .field("tim1priv", &self.tim1priv())
                .field("spi1priv", &self.spi1priv())
                .field("usart1priv", &self.usart1priv())
                .field("usbpriv", &self.usbpriv())
                .field("lpuart1priv", &self.lpuart1priv())
                .field("lptim1priv", &self.lptim1priv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr2 {{ fdcan1priv: {=bool:?}, opamppriv: {=bool:?}, comppriv: {=bool:?}, tim1priv: {=bool:?}, spi1priv: {=bool:?}, usart1priv: {=bool:?}, usbpriv: {=bool:?}, lpuart1priv: {=bool:?}, lptim1priv: {=bool:?} }}",
                self.fdcan1priv(),
                self.opamppriv(),
                self.comppriv(),
                self.tim1priv(),
                self.spi1priv(),
                self.usart1priv(),
                self.usbpriv(),
                self.lpuart1priv(),
                self.lptim1priv()
            )
        }
    }
    #[doc = "TZSC privilege configuration register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Privcfgr3(pub u32);
    impl Privcfgr3 {
        #[doc = "Privileged access mode for I3C2."]
        #[must_use]
        #[inline(always)]
        pub const fn i3c2priv(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I3C2."]
        #[inline(always)]
        pub const fn set_i3c2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Privileged access mode for CRC."]
        #[must_use]
        #[inline(always)]
        pub const fn crcpriv(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for CRC."]
        #[inline(always)]
        pub const fn set_crcpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Privileged access mode for ICACHE."]
        #[must_use]
        #[inline(always)]
        pub const fn icachepriv(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for ICACHE."]
        #[inline(always)]
        pub const fn set_icachepriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Privileged access mode for ADC1."]
        #[must_use]
        #[inline(always)]
        pub const fn adc1priv(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for ADC1."]
        #[inline(always)]
        pub const fn set_adc1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Privileged access mode for HASH."]
        #[must_use]
        #[inline(always)]
        pub const fn hashpriv(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for HASH."]
        #[inline(always)]
        pub const fn set_hashpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Privileged access mode for RNG."]
        #[must_use]
        #[inline(always)]
        pub const fn rngpriv(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for RNG."]
        #[inline(always)]
        pub const fn set_rngpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Privileged access mode for RAMSCFG."]
        #[must_use]
        #[inline(always)]
        pub const fn ramcfgpriv(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for RAMSCFG."]
        #[inline(always)]
        pub const fn set_ramcfgpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
    }
    impl Default for Privcfgr3 {
        #[inline(always)]
        fn default() -> Privcfgr3 {
            Privcfgr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Privcfgr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Privcfgr3")
                .field("i3c2priv", &self.i3c2priv())
                .field("crcpriv", &self.crcpriv())
                .field("icachepriv", &self.icachepriv())
                .field("adc1priv", &self.adc1priv())
                .field("hashpriv", &self.hashpriv())
                .field("rngpriv", &self.rngpriv())
                .field("ramcfgpriv", &self.ramcfgpriv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr3 {{ i3c2priv: {=bool:?}, crcpriv: {=bool:?}, icachepriv: {=bool:?}, adc1priv: {=bool:?}, hashpriv: {=bool:?}, rngpriv: {=bool:?}, ramcfgpriv: {=bool:?} }}",
                self.i3c2priv(),
                self.crcpriv(),
                self.icachepriv(),
                self.adc1priv(),
                self.hashpriv(),
                self.rngpriv(),
                self.ramcfgpriv()
            )
        }
    }
}
