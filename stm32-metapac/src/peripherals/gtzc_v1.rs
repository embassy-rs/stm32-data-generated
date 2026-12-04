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
    #[doc = "MPCBB control register."]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::MpcbbCr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "MPCBB configuration lock register."]
    #[inline(always)]
    pub const fn cfglock(self) -> crate::common::Reg<regs::Cfglock, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "MPCBB security configuration for super-block register."]
    #[inline(always)]
    pub const fn seccfgr(self, n: usize) -> crate::common::Reg<regs::Seccfgr, crate::common::RW> {
        assert!(n < 32usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize + n * 4usize) as _) }
    }
    #[doc = "MPCBB privilege configuration for super-block register."]
    #[inline(always)]
    pub const fn privcfgr(self, n: usize) -> crate::common::Reg<regs::Privcfgr, crate::common::RW> {
        assert!(n < 32usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize + n * 4usize) as _) }
    }
}
#[doc = "TrustZone illegal access controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tzic {
    ptr: *mut u8,
}
unsafe impl Send for Tzic {}
unsafe impl Sync for Tzic {}
impl Tzic {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "TZIC interrupt enable register."]
    #[inline(always)]
    pub const fn ier(self, n: usize) -> crate::common::Reg<regs::Ier, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
    #[doc = "TZIC status register."]
    #[inline(always)]
    pub const fn sr(self, n: usize) -> crate::common::Reg<regs::Sr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 4usize) as _) }
    }
    #[doc = "TZIC flag clear register."]
    #[inline(always)]
    pub const fn fcr(self, n: usize) -> crate::common::Reg<regs::Fcr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize + n * 4usize) as _) }
    }
}
#[doc = "TrustZone security controller."]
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
    #[doc = "TZSC control register."]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "TZSC secure configuration register 1."]
    #[inline(always)]
    pub const fn seccfgr1(self) -> crate::common::Reg<regs::Seccfgr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "TZSC secure configuration register 2."]
    #[inline(always)]
    pub const fn seccfgr2(self) -> crate::common::Reg<regs::Seccfgr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "TZSC secure configuration register 3."]
    #[inline(always)]
    pub const fn seccfgr3(self) -> crate::common::Reg<regs::Seccfgr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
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
    #[doc = "TZSC memory 1 sub-region A watermark configuration register."]
    #[inline(always)]
    pub const fn mpcwm1acfgr(self) -> crate::common::Reg<regs::Mpcwmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "TZSC memory 1 sub-region A watermark register."]
    #[inline(always)]
    pub const fn mpcwm1ar(self) -> crate::common::Reg<regs::Mpcwmar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "TZSC memory 1 sub-region B watermark configuration register."]
    #[inline(always)]
    pub const fn mpcwm1bcfgr(self) -> crate::common::Reg<regs::Mpcwmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "TZSC memory 1 sub-region B watermark register."]
    #[inline(always)]
    pub const fn mpcwm1br(self) -> crate::common::Reg<regs::Mpcwmbr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "TZSC memory 2 sub-region A watermark configuration register."]
    #[inline(always)]
    pub const fn mpcwm2acfgr(self) -> crate::common::Reg<regs::Mpcwmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "TZSC memory 2 sub-region A watermark register."]
    #[inline(always)]
    pub const fn mpcwm2ar(self) -> crate::common::Reg<regs::Mpcwmar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "TZSC memory 2 sub-region B watermark configuration register."]
    #[inline(always)]
    pub const fn mpcwm2bcfgr(self) -> crate::common::Reg<regs::Mpcwmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "TZSC memory 2 sub-region B watermark register."]
    #[inline(always)]
    pub const fn mpcwm2br(self) -> crate::common::Reg<regs::Mpcwmbr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "TZSC memory 3 sub-region A watermark configuration register."]
    #[inline(always)]
    pub const fn mpcwm3acfgr(self) -> crate::common::Reg<regs::Mpcwmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "TZSC memory 3 sub-region A watermark register."]
    #[inline(always)]
    pub const fn mpcwm3ar(self) -> crate::common::Reg<regs::Mpcwmar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
    #[doc = "TZSC memory 3 sub-region B watermark configuration register (not on STM32H523/H533)."]
    #[inline(always)]
    pub const fn mpcwm3bcfgr(self) -> crate::common::Reg<regs::Mpcwmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "TZSC memory 3 sub-region B watermark register (not on STM32H523/H533)."]
    #[inline(always)]
    pub const fn mpcwm3br(self) -> crate::common::Reg<regs::Mpcwmbr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x6cusize) as _) }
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
    #[doc = "TZSC memory 4 sub-region B watermark configuration register (not on STM32H523/H533)."]
    #[inline(always)]
    pub const fn mpcwm4bcfgr(self) -> crate::common::Reg<regs::Mpcwmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x78usize) as _) }
    }
    #[doc = "TZSC memory 4 sub-region B watermark register (not on STM32H523/H533)."]
    #[inline(always)]
    pub const fn mpcwm4br(self) -> crate::common::Reg<regs::Mpcwmbr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x7cusize) as _) }
    }
    #[doc = "TZSC memory 5 sub-region A watermark configuration register (only on STM32H5Ex/H5Fx)."]
    #[inline(always)]
    pub const fn mpcwm5acfgr(self) -> crate::common::Reg<regs::Mpcwmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "TZSC memory 5 sub-region A watermark register (only on STM32H5Ex/H5Fx)."]
    #[inline(always)]
    pub const fn mpcwm5ar(self) -> crate::common::Reg<regs::Mpcwmar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
    #[doc = "TZSC memory 5 sub-region B watermark configuration register (only on STM32H5Ex/H5Fx)."]
    #[inline(always)]
    pub const fn mpcwm5bcfgr(self) -> crate::common::Reg<regs::Mpcwmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x88usize) as _) }
    }
    #[doc = "TZSC memory 5 sub-region B watermark register (only on STM32H5Ex/H5Fx)."]
    #[inline(always)]
    pub const fn mpcwm5br(self) -> crate::common::Reg<regs::Mpcwmbr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x8cusize) as _) }
    }
}
pub mod regs {
    #[doc = "MPCBB configuration lock register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfglock(pub u32);
    impl Cfglock {
        #[doc = "Security/privilege configuration lock for super-block n."]
        #[must_use]
        #[inline(always)]
        pub const fn splck(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Security/privilege configuration lock for super-block n."]
        #[inline(always)]
        pub const fn set_splck(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Cfglock {
        #[inline(always)]
        fn default() -> Cfglock {
            Cfglock(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cfglock {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfglock")
                .field("splck[0]", &self.splck(0usize))
                .field("splck[1]", &self.splck(1usize))
                .field("splck[2]", &self.splck(2usize))
                .field("splck[3]", &self.splck(3usize))
                .field("splck[4]", &self.splck(4usize))
                .field("splck[5]", &self.splck(5usize))
                .field("splck[6]", &self.splck(6usize))
                .field("splck[7]", &self.splck(7usize))
                .field("splck[8]", &self.splck(8usize))
                .field("splck[9]", &self.splck(9usize))
                .field("splck[10]", &self.splck(10usize))
                .field("splck[11]", &self.splck(11usize))
                .field("splck[12]", &self.splck(12usize))
                .field("splck[13]", &self.splck(13usize))
                .field("splck[14]", &self.splck(14usize))
                .field("splck[15]", &self.splck(15usize))
                .field("splck[16]", &self.splck(16usize))
                .field("splck[17]", &self.splck(17usize))
                .field("splck[18]", &self.splck(18usize))
                .field("splck[19]", &self.splck(19usize))
                .field("splck[20]", &self.splck(20usize))
                .field("splck[21]", &self.splck(21usize))
                .field("splck[22]", &self.splck(22usize))
                .field("splck[23]", &self.splck(23usize))
                .field("splck[24]", &self.splck(24usize))
                .field("splck[25]", &self.splck(25usize))
                .field("splck[26]", &self.splck(26usize))
                .field("splck[27]", &self.splck(27usize))
                .field("splck[28]", &self.splck(28usize))
                .field("splck[29]", &self.splck(29usize))
                .field("splck[30]", &self.splck(30usize))
                .field("splck[31]", &self.splck(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfglock {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfglock {{ splck[0]: {=bool:?}, splck[1]: {=bool:?}, splck[2]: {=bool:?}, splck[3]: {=bool:?}, splck[4]: {=bool:?}, splck[5]: {=bool:?}, splck[6]: {=bool:?}, splck[7]: {=bool:?}, splck[8]: {=bool:?}, splck[9]: {=bool:?}, splck[10]: {=bool:?}, splck[11]: {=bool:?}, splck[12]: {=bool:?}, splck[13]: {=bool:?}, splck[14]: {=bool:?}, splck[15]: {=bool:?}, splck[16]: {=bool:?}, splck[17]: {=bool:?}, splck[18]: {=bool:?}, splck[19]: {=bool:?}, splck[20]: {=bool:?}, splck[21]: {=bool:?}, splck[22]: {=bool:?}, splck[23]: {=bool:?}, splck[24]: {=bool:?}, splck[25]: {=bool:?}, splck[26]: {=bool:?}, splck[27]: {=bool:?}, splck[28]: {=bool:?}, splck[29]: {=bool:?}, splck[30]: {=bool:?}, splck[31]: {=bool:?} }}",
                self.splck(0usize),
                self.splck(1usize),
                self.splck(2usize),
                self.splck(3usize),
                self.splck(4usize),
                self.splck(5usize),
                self.splck(6usize),
                self.splck(7usize),
                self.splck(8usize),
                self.splck(9usize),
                self.splck(10usize),
                self.splck(11usize),
                self.splck(12usize),
                self.splck(13usize),
                self.splck(14usize),
                self.splck(15usize),
                self.splck(16usize),
                self.splck(17usize),
                self.splck(18usize),
                self.splck(19usize),
                self.splck(20usize),
                self.splck(21usize),
                self.splck(22usize),
                self.splck(23usize),
                self.splck(24usize),
                self.splck(25usize),
                self.splck(26usize),
                self.splck(27usize),
                self.splck(28usize),
                self.splck(29usize),
                self.splck(30usize),
                self.splck(31usize)
            )
        }
    }
    #[doc = "TZSC control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Lock the configuration of the TZSC SECCFGRn and PRIVCFGRn registers until next reset."]
        #[must_use]
        #[inline(always)]
        pub const fn lck(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Lock the configuration of the TZSC SECCFGRn and PRIVCFGRn registers until next reset."]
        #[inline(always)]
        pub const fn set_lck(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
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
            f.debug_struct("Cr").field("lck", &self.lck()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cr {{ lck: {=bool:?} }}", self.lck())
        }
    }
    #[doc = "TZIC flag clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fcr(pub u32);
    impl Fcr {
        #[doc = "Clear the illegal access flag, one bit per source."]
        #[must_use]
        #[inline(always)]
        pub const fn cf(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Clear the illegal access flag, one bit per source."]
        #[inline(always)]
        pub const fn set_cf(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Fcr {
        #[inline(always)]
        fn default() -> Fcr {
            Fcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fcr").field("cf", &self.cf()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Fcr {{ cf: {=u32:?} }}", self.cf())
        }
    }
    #[doc = "TZIC interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ier(pub u32);
    impl Ier {
        #[doc = "Illegal access interrupt enable, one bit per source."]
        #[must_use]
        #[inline(always)]
        pub const fn ie(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Illegal access interrupt enable, one bit per source."]
        #[inline(always)]
        pub const fn set_ie(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Ier {
        #[inline(always)]
        fn default() -> Ier {
            Ier(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ier {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ier").field("ie", &self.ie()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ier {{ ie: {=u32:?} }}", self.ie())
        }
    }
    #[doc = "MPCBB control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MpcbbCr(pub u32);
    impl MpcbbCr {
        #[doc = "Lock the control register of the MPCBB until next reset."]
        #[must_use]
        #[inline(always)]
        pub const fn glock(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Lock the control register of the MPCBB until next reset."]
        #[inline(always)]
        pub const fn set_glock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "SRAM clocks security state. Inverts the MPCBB security state reported to the RCC."]
        #[must_use]
        #[inline(always)]
        pub const fn invsecstate(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "SRAM clocks security state. Inverts the MPCBB security state reported to the RCC."]
        #[inline(always)]
        pub const fn set_invsecstate(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Secure read/write illegal access disable."]
        #[must_use]
        #[inline(always)]
        pub const fn srwiladis(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Secure read/write illegal access disable."]
        #[inline(always)]
        pub const fn set_srwiladis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for MpcbbCr {
        #[inline(always)]
        fn default() -> MpcbbCr {
            MpcbbCr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for MpcbbCr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("MpcbbCr")
                .field("glock", &self.glock())
                .field("invsecstate", &self.invsecstate())
                .field("srwiladis", &self.srwiladis())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for MpcbbCr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "MpcbbCr {{ glock: {=bool:?}, invsecstate: {=bool:?}, srwiladis: {=bool:?} }}",
                self.glock(),
                self.invsecstate(),
                self.srwiladis()
            )
        }
    }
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
    #[doc = "TZSC memory sub-region B watermark register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mpcwmbr(pub u32);
    impl Mpcwmbr {
        #[doc = "Start of sub-region B, in units of the watermark granularity, relative to the start of the region."]
        #[must_use]
        #[inline(always)]
        pub const fn subb_start(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Start of sub-region B, in units of the watermark granularity, relative to the start of the region."]
        #[inline(always)]
        pub const fn set_subb_start(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Length of sub-region B, in units of the watermark granularity. Zero disables the sub-region."]
        #[must_use]
        #[inline(always)]
        pub const fn subb_length(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Length of sub-region B, in units of the watermark granularity. Zero disables the sub-region."]
        #[inline(always)]
        pub const fn set_subb_length(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Mpcwmbr {
        #[inline(always)]
        fn default() -> Mpcwmbr {
            Mpcwmbr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mpcwmbr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mpcwmbr")
                .field("subb_start", &self.subb_start())
                .field("subb_length", &self.subb_length())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mpcwmbr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Mpcwmbr {{ subb_start: {=u16:?}, subb_length: {=u16:?} }}",
                self.subb_start(),
                self.subb_length()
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
        #[doc = "Secure sub-region. Taken into account only if SREN is set."]
        #[must_use]
        #[inline(always)]
        pub const fn sec(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Secure sub-region. Taken into account only if SREN is set."]
        #[inline(always)]
        pub const fn set_sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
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
                .field("sec", &self.sec())
                .field("priv_", &self.priv_())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mpcwmcfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Mpcwmcfgr {{ sren: {=bool:?}, srlock: {=bool:?}, sec: {=bool:?}, priv_: {=bool:?} }}",
                self.sren(),
                self.srlock(),
                self.sec(),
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
        #[doc = "Privileged access mode for TIM4."]
        #[must_use]
        #[inline(always)]
        pub const fn tim4priv(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM4."]
        #[inline(always)]
        pub const fn set_tim4priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Privileged access mode for TIM5."]
        #[must_use]
        #[inline(always)]
        pub const fn tim5priv(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM5."]
        #[inline(always)]
        pub const fn set_tim5priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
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
        #[doc = "Privileged access mode for TIM12."]
        #[must_use]
        #[inline(always)]
        pub const fn tim12priv(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM12."]
        #[inline(always)]
        pub const fn set_tim12priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Privileged access mode for TIM13."]
        #[must_use]
        #[inline(always)]
        pub const fn tim13priv(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM13."]
        #[inline(always)]
        pub const fn set_tim13priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Privileged access mode for TIM14."]
        #[must_use]
        #[inline(always)]
        pub const fn tim14priv(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM14."]
        #[inline(always)]
        pub const fn set_tim14priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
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
        #[doc = "Privileged access mode for UART4."]
        #[must_use]
        #[inline(always)]
        pub const fn uart4priv(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for UART4."]
        #[inline(always)]
        pub const fn set_uart4priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Privileged access mode for UART5."]
        #[must_use]
        #[inline(always)]
        pub const fn uart5priv(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for UART5."]
        #[inline(always)]
        pub const fn set_uart5priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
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
        #[doc = "Privileged access mode for USART6."]
        #[must_use]
        #[inline(always)]
        pub const fn usart6priv(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USART6."]
        #[inline(always)]
        pub const fn set_usart6priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Privileged access mode for USART10."]
        #[must_use]
        #[inline(always)]
        pub const fn usart10priv(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USART10."]
        #[inline(always)]
        pub const fn set_usart10priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Privileged access mode for USART11."]
        #[must_use]
        #[inline(always)]
        pub const fn usart11priv(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USART11."]
        #[inline(always)]
        pub const fn set_usart11priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Privileged access mode for HDMICEC."]
        #[must_use]
        #[inline(always)]
        pub const fn hdmicecpriv(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for HDMICEC."]
        #[inline(always)]
        pub const fn set_hdmicecpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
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
        #[doc = "Privileged access mode for UART7."]
        #[must_use]
        #[inline(always)]
        pub const fn uart7priv(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for UART7."]
        #[inline(always)]
        pub const fn set_uart7priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Privileged access mode for UART8."]
        #[must_use]
        #[inline(always)]
        pub const fn uart8priv(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for UART8."]
        #[inline(always)]
        pub const fn set_uart8priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Privileged access mode for UART9."]
        #[must_use]
        #[inline(always)]
        pub const fn uart9priv(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for UART9."]
        #[inline(always)]
        pub const fn set_uart9priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Privileged access mode for UART12."]
        #[must_use]
        #[inline(always)]
        pub const fn uart12priv(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for UART12."]
        #[inline(always)]
        pub const fn set_uart12priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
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
                .field("tim4priv", &self.tim4priv())
                .field("tim5priv", &self.tim5priv())
                .field("tim6priv", &self.tim6priv())
                .field("tim7priv", &self.tim7priv())
                .field("tim12priv", &self.tim12priv())
                .field("tim13priv", &self.tim13priv())
                .field("tim14priv", &self.tim14priv())
                .field("wwdgpriv", &self.wwdgpriv())
                .field("iwdgpriv", &self.iwdgpriv())
                .field("spi2priv", &self.spi2priv())
                .field("spi3priv", &self.spi3priv())
                .field("usart2priv", &self.usart2priv())
                .field("usart3priv", &self.usart3priv())
                .field("uart4priv", &self.uart4priv())
                .field("uart5priv", &self.uart5priv())
                .field("i2c1priv", &self.i2c1priv())
                .field("i2c2priv", &self.i2c2priv())
                .field("i3c1priv", &self.i3c1priv())
                .field("crspriv", &self.crspriv())
                .field("usart6priv", &self.usart6priv())
                .field("usart10priv", &self.usart10priv())
                .field("usart11priv", &self.usart11priv())
                .field("hdmicecpriv", &self.hdmicecpriv())
                .field("dac1priv", &self.dac1priv())
                .field("uart7priv", &self.uart7priv())
                .field("uart8priv", &self.uart8priv())
                .field("uart9priv", &self.uart9priv())
                .field("uart12priv", &self.uart12priv())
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
                "Privcfgr1 {{ tim2priv: {=bool:?}, tim3priv: {=bool:?}, tim4priv: {=bool:?}, tim5priv: {=bool:?}, tim6priv: {=bool:?}, tim7priv: {=bool:?}, tim12priv: {=bool:?}, tim13priv: {=bool:?}, tim14priv: {=bool:?}, wwdgpriv: {=bool:?}, iwdgpriv: {=bool:?}, spi2priv: {=bool:?}, spi3priv: {=bool:?}, usart2priv: {=bool:?}, usart3priv: {=bool:?}, uart4priv: {=bool:?}, uart5priv: {=bool:?}, i2c1priv: {=bool:?}, i2c2priv: {=bool:?}, i3c1priv: {=bool:?}, crspriv: {=bool:?}, usart6priv: {=bool:?}, usart10priv: {=bool:?}, usart11priv: {=bool:?}, hdmicecpriv: {=bool:?}, dac1priv: {=bool:?}, uart7priv: {=bool:?}, uart8priv: {=bool:?}, uart9priv: {=bool:?}, uart12priv: {=bool:?}, dtspriv: {=bool:?}, lptim2priv: {=bool:?} }}",
                self.tim2priv(),
                self.tim3priv(),
                self.tim4priv(),
                self.tim5priv(),
                self.tim6priv(),
                self.tim7priv(),
                self.tim12priv(),
                self.tim13priv(),
                self.tim14priv(),
                self.wwdgpriv(),
                self.iwdgpriv(),
                self.spi2priv(),
                self.spi3priv(),
                self.usart2priv(),
                self.usart3priv(),
                self.uart4priv(),
                self.uart5priv(),
                self.i2c1priv(),
                self.i2c2priv(),
                self.i3c1priv(),
                self.crspriv(),
                self.usart6priv(),
                self.usart10priv(),
                self.usart11priv(),
                self.hdmicecpriv(),
                self.dac1priv(),
                self.uart7priv(),
                self.uart8priv(),
                self.uart9priv(),
                self.uart12priv(),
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
        #[doc = "Privileged access mode for FDCAN2."]
        #[must_use]
        #[inline(always)]
        pub const fn fdcan2priv(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for FDCAN2."]
        #[inline(always)]
        pub const fn set_fdcan2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Privileged access mode for UCPD."]
        #[must_use]
        #[inline(always)]
        pub const fn ucpd1priv(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for UCPD."]
        #[inline(always)]
        pub const fn set_ucpd1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Privileged access mode for OPAMP (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn opamppriv(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for OPAMP (only on STM32H5Ex/H5Fx)."]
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
        #[doc = "Privileged access mode for FDCAN3 (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn fdcan3priv(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for FDCAN3 (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_fdcan3priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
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
        #[doc = "Privileged access mode for TIM8."]
        #[must_use]
        #[inline(always)]
        pub const fn tim8priv(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM8."]
        #[inline(always)]
        pub const fn set_tim8priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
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
        #[doc = "Privileged access mode for TIM15."]
        #[must_use]
        #[inline(always)]
        pub const fn tim15priv(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM15."]
        #[inline(always)]
        pub const fn set_tim15priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Privileged access mode for TIM16."]
        #[must_use]
        #[inline(always)]
        pub const fn tim16priv(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM16."]
        #[inline(always)]
        pub const fn set_tim16priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Privileged access mode for TIM17."]
        #[must_use]
        #[inline(always)]
        pub const fn tim17priv(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM17."]
        #[inline(always)]
        pub const fn set_tim17priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Privileged access mode for SPI4."]
        #[must_use]
        #[inline(always)]
        pub const fn spi4priv(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SPI4."]
        #[inline(always)]
        pub const fn set_spi4priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Privileged access mode for SPI6."]
        #[must_use]
        #[inline(always)]
        pub const fn spi6priv(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SPI6."]
        #[inline(always)]
        pub const fn set_spi6priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Privileged access mode for SAI1."]
        #[must_use]
        #[inline(always)]
        pub const fn sai1priv(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SAI1."]
        #[inline(always)]
        pub const fn set_sai1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Privileged access mode for SAI2."]
        #[must_use]
        #[inline(always)]
        pub const fn sai2priv(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SAI2."]
        #[inline(always)]
        pub const fn set_sai2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Privileged access mode for USB (only on STM32H52x/H53x/H54x/H55x/H56x/H57x)."]
        #[must_use]
        #[inline(always)]
        pub const fn usbpriv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USB (only on STM32H52x/H53x/H54x/H55x/H56x/H57x)."]
        #[inline(always)]
        pub const fn set_usbpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Privileged access mode for LTDC (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn ltdcpriv(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for LTDC (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_ltdcpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Privileged access mode for GFXTIM (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn gfxtimpriv(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for GFXTIM (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_gfxtimpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Privileged access mode for SPI5."]
        #[must_use]
        #[inline(always)]
        pub const fn spi5priv(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SPI5."]
        #[inline(always)]
        pub const fn set_spi5priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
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
        #[doc = "Privileged access mode for I2C3."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c3priv(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I2C3."]
        #[inline(always)]
        pub const fn set_i2c3priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Privileged access mode for I2C4."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c4priv(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I2C4."]
        #[inline(always)]
        pub const fn set_i2c4priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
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
        #[doc = "Privileged access mode for LPTIM3."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim3priv(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for LPTIM3."]
        #[inline(always)]
        pub const fn set_lptim3priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Privileged access mode for LPTIM4."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim4priv(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for LPTIM4."]
        #[inline(always)]
        pub const fn set_lptim4priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Privileged access mode for LPTIM5."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim5priv(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for LPTIM5."]
        #[inline(always)]
        pub const fn set_lptim5priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
                .field("fdcan2priv", &self.fdcan2priv())
                .field("ucpd1priv", &self.ucpd1priv())
                .field("opamppriv", &self.opamppriv())
                .field("comppriv", &self.comppriv())
                .field("fdcan3priv", &self.fdcan3priv())
                .field("tim1priv", &self.tim1priv())
                .field("spi1priv", &self.spi1priv())
                .field("tim8priv", &self.tim8priv())
                .field("usart1priv", &self.usart1priv())
                .field("tim15priv", &self.tim15priv())
                .field("tim16priv", &self.tim16priv())
                .field("tim17priv", &self.tim17priv())
                .field("spi4priv", &self.spi4priv())
                .field("spi6priv", &self.spi6priv())
                .field("sai1priv", &self.sai1priv())
                .field("sai2priv", &self.sai2priv())
                .field("usbpriv", &self.usbpriv())
                .field("ltdcpriv", &self.ltdcpriv())
                .field("gfxtimpriv", &self.gfxtimpriv())
                .field("spi5priv", &self.spi5priv())
                .field("lpuart1priv", &self.lpuart1priv())
                .field("i2c3priv", &self.i2c3priv())
                .field("i2c4priv", &self.i2c4priv())
                .field("lptim1priv", &self.lptim1priv())
                .field("lptim3priv", &self.lptim3priv())
                .field("lptim4priv", &self.lptim4priv())
                .field("lptim5priv", &self.lptim5priv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr2 {{ fdcan1priv: {=bool:?}, fdcan2priv: {=bool:?}, ucpd1priv: {=bool:?}, opamppriv: {=bool:?}, comppriv: {=bool:?}, fdcan3priv: {=bool:?}, tim1priv: {=bool:?}, spi1priv: {=bool:?}, tim8priv: {=bool:?}, usart1priv: {=bool:?}, tim15priv: {=bool:?}, tim16priv: {=bool:?}, tim17priv: {=bool:?}, spi4priv: {=bool:?}, spi6priv: {=bool:?}, sai1priv: {=bool:?}, sai2priv: {=bool:?}, usbpriv: {=bool:?}, ltdcpriv: {=bool:?}, gfxtimpriv: {=bool:?}, spi5priv: {=bool:?}, lpuart1priv: {=bool:?}, i2c3priv: {=bool:?}, i2c4priv: {=bool:?}, lptim1priv: {=bool:?}, lptim3priv: {=bool:?}, lptim4priv: {=bool:?}, lptim5priv: {=bool:?} }}",
                self.fdcan1priv(),
                self.fdcan2priv(),
                self.ucpd1priv(),
                self.opamppriv(),
                self.comppriv(),
                self.fdcan3priv(),
                self.tim1priv(),
                self.spi1priv(),
                self.tim8priv(),
                self.usart1priv(),
                self.tim15priv(),
                self.tim16priv(),
                self.tim17priv(),
                self.spi4priv(),
                self.spi6priv(),
                self.sai1priv(),
                self.sai2priv(),
                self.usbpriv(),
                self.ltdcpriv(),
                self.gfxtimpriv(),
                self.spi5priv(),
                self.lpuart1priv(),
                self.i2c3priv(),
                self.i2c4priv(),
                self.lptim1priv(),
                self.lptim3priv(),
                self.lptim4priv(),
                self.lptim5priv()
            )
        }
    }
    #[doc = "TZSC privilege configuration register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Privcfgr3(pub u32);
    impl Privcfgr3 {
        #[doc = "Privileged access mode for LPTIM6."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim6priv(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for LPTIM6."]
        #[inline(always)]
        pub const fn set_lptim6priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Privileged access mode for VREFBUF."]
        #[must_use]
        #[inline(always)]
        pub const fn vrefbufpriv(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for VREFBUF."]
        #[inline(always)]
        pub const fn set_vrefbufpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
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
        #[doc = "Privileged access mode for CCB."]
        #[must_use]
        #[inline(always)]
        pub const fn ccbpriv(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for CCB."]
        #[inline(always)]
        pub const fn set_ccbpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Privileged access mode for OCTOSPIM (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn octospimpriv(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for OCTOSPIM (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_octospimpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Privileged access mode for ADC3."]
        #[must_use]
        #[inline(always)]
        pub const fn adc3priv(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for ADC3."]
        #[inline(always)]
        pub const fn set_adc3priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Privileged access mode for ADF1 (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn adf1priv(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for ADF1 (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_adf1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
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
        #[doc = "Privileged access mode for CORDIC."]
        #[must_use]
        #[inline(always)]
        pub const fn cordicpriv(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for CORDIC."]
        #[inline(always)]
        pub const fn set_cordicpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Privileged access mode for FMAC."]
        #[must_use]
        #[inline(always)]
        pub const fn fmacpriv(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for FMAC."]
        #[inline(always)]
        pub const fn set_fmacpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Privileged access mode for register of ETH."]
        #[must_use]
        #[inline(always)]
        pub const fn ethpriv(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for register of ETH."]
        #[inline(always)]
        pub const fn set_ethpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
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
        #[doc = "Privileged access mode for DCACHE."]
        #[must_use]
        #[inline(always)]
        pub const fn dcache1priv(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for DCACHE."]
        #[inline(always)]
        pub const fn set_dcache1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Privileged access mode for ADC1 and ADC2."]
        #[must_use]
        #[inline(always)]
        pub const fn adc12priv(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for ADC1 and ADC2."]
        #[inline(always)]
        pub const fn set_adc12priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Privileged access mode for DCMI."]
        #[must_use]
        #[inline(always)]
        pub const fn dcmipriv(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for DCMI."]
        #[inline(always)]
        pub const fn set_dcmipriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Privileged access mode for AES."]
        #[must_use]
        #[inline(always)]
        pub const fn aespriv(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for AES."]
        #[inline(always)]
        pub const fn set_aespriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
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
        #[doc = "Privileged access mode for SAES."]
        #[must_use]
        #[inline(always)]
        pub const fn saespriv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SAES."]
        #[inline(always)]
        pub const fn set_saespriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Privileged access mode for PKA."]
        #[must_use]
        #[inline(always)]
        pub const fn pkapriv(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for PKA."]
        #[inline(always)]
        pub const fn set_pkapriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Privileged access mode for SDMMC1."]
        #[must_use]
        #[inline(always)]
        pub const fn sdmmc1priv(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SDMMC1."]
        #[inline(always)]
        pub const fn set_sdmmc1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Privileged access mode for SDMMC2."]
        #[must_use]
        #[inline(always)]
        pub const fn sdmmc2priv(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SDMMC2."]
        #[inline(always)]
        pub const fn set_sdmmc2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Privileged access mode for FMC."]
        #[must_use]
        #[inline(always)]
        pub const fn fmcpriv(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for FMC."]
        #[inline(always)]
        pub const fn set_fmcpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Privileged access mode for OCTOSPI1."]
        #[must_use]
        #[inline(always)]
        pub const fn octospi1priv(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for OCTOSPI1."]
        #[inline(always)]
        pub const fn set_octospi1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Privileged access mode for OCTOSPI2 (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn octospi2priv(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for OCTOSPI2 (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_octospi2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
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
        #[doc = "Privileged access mode for MDF1 (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn mdf1priv(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for MDF1 (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_mdf1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Privileged access mode for DMA2D (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn dma2dpriv(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for DMA2D (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_dma2dpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Privileged access mode for JPEG (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn jpegpriv(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for JPEG (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_jpegpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Privileged access mode for OTGHS (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn otghspriv(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for OTGHS (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_otghspriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Privileged access mode for OTGFS (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn otgfspriv(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for OTGFS (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_otgfspriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
                .field("lptim6priv", &self.lptim6priv())
                .field("vrefbufpriv", &self.vrefbufpriv())
                .field("i3c2priv", &self.i3c2priv())
                .field("ccbpriv", &self.ccbpriv())
                .field("octospimpriv", &self.octospimpriv())
                .field("adc3priv", &self.adc3priv())
                .field("adf1priv", &self.adf1priv())
                .field("crcpriv", &self.crcpriv())
                .field("cordicpriv", &self.cordicpriv())
                .field("fmacpriv", &self.fmacpriv())
                .field("ethpriv", &self.ethpriv())
                .field("icachepriv", &self.icachepriv())
                .field("dcache1priv", &self.dcache1priv())
                .field("adc12priv", &self.adc12priv())
                .field("dcmipriv", &self.dcmipriv())
                .field("aespriv", &self.aespriv())
                .field("hashpriv", &self.hashpriv())
                .field("rngpriv", &self.rngpriv())
                .field("saespriv", &self.saespriv())
                .field("pkapriv", &self.pkapriv())
                .field("sdmmc1priv", &self.sdmmc1priv())
                .field("sdmmc2priv", &self.sdmmc2priv())
                .field("fmcpriv", &self.fmcpriv())
                .field("octospi1priv", &self.octospi1priv())
                .field("octospi2priv", &self.octospi2priv())
                .field("ramcfgpriv", &self.ramcfgpriv())
                .field("mdf1priv", &self.mdf1priv())
                .field("dma2dpriv", &self.dma2dpriv())
                .field("jpegpriv", &self.jpegpriv())
                .field("otghspriv", &self.otghspriv())
                .field("otgfspriv", &self.otgfspriv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr3 {{ lptim6priv: {=bool:?}, vrefbufpriv: {=bool:?}, i3c2priv: {=bool:?}, ccbpriv: {=bool:?}, octospimpriv: {=bool:?}, adc3priv: {=bool:?}, adf1priv: {=bool:?}, crcpriv: {=bool:?}, cordicpriv: {=bool:?}, fmacpriv: {=bool:?}, ethpriv: {=bool:?}, icachepriv: {=bool:?}, dcache1priv: {=bool:?}, adc12priv: {=bool:?}, dcmipriv: {=bool:?}, aespriv: {=bool:?}, hashpriv: {=bool:?}, rngpriv: {=bool:?}, saespriv: {=bool:?}, pkapriv: {=bool:?}, sdmmc1priv: {=bool:?}, sdmmc2priv: {=bool:?}, fmcpriv: {=bool:?}, octospi1priv: {=bool:?}, octospi2priv: {=bool:?}, ramcfgpriv: {=bool:?}, mdf1priv: {=bool:?}, dma2dpriv: {=bool:?}, jpegpriv: {=bool:?}, otghspriv: {=bool:?}, otgfspriv: {=bool:?} }}",
                self.lptim6priv(),
                self.vrefbufpriv(),
                self.i3c2priv(),
                self.ccbpriv(),
                self.octospimpriv(),
                self.adc3priv(),
                self.adf1priv(),
                self.crcpriv(),
                self.cordicpriv(),
                self.fmacpriv(),
                self.ethpriv(),
                self.icachepriv(),
                self.dcache1priv(),
                self.adc12priv(),
                self.dcmipriv(),
                self.aespriv(),
                self.hashpriv(),
                self.rngpriv(),
                self.saespriv(),
                self.pkapriv(),
                self.sdmmc1priv(),
                self.sdmmc2priv(),
                self.fmcpriv(),
                self.octospi1priv(),
                self.octospi2priv(),
                self.ramcfgpriv(),
                self.mdf1priv(),
                self.dma2dpriv(),
                self.jpegpriv(),
                self.otghspriv(),
                self.otgfspriv()
            )
        }
    }
    #[doc = "MPCBB security configuration for super-block register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Seccfgr(pub u32);
    impl Seccfgr {
        #[doc = "Security configuration for block n of the super-block."]
        #[must_use]
        #[inline(always)]
        pub const fn sec(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Security configuration for block n of the super-block."]
        #[inline(always)]
        pub const fn set_sec(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Seccfgr {
        #[inline(always)]
        fn default() -> Seccfgr {
            Seccfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Seccfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Seccfgr")
                .field("sec[0]", &self.sec(0usize))
                .field("sec[1]", &self.sec(1usize))
                .field("sec[2]", &self.sec(2usize))
                .field("sec[3]", &self.sec(3usize))
                .field("sec[4]", &self.sec(4usize))
                .field("sec[5]", &self.sec(5usize))
                .field("sec[6]", &self.sec(6usize))
                .field("sec[7]", &self.sec(7usize))
                .field("sec[8]", &self.sec(8usize))
                .field("sec[9]", &self.sec(9usize))
                .field("sec[10]", &self.sec(10usize))
                .field("sec[11]", &self.sec(11usize))
                .field("sec[12]", &self.sec(12usize))
                .field("sec[13]", &self.sec(13usize))
                .field("sec[14]", &self.sec(14usize))
                .field("sec[15]", &self.sec(15usize))
                .field("sec[16]", &self.sec(16usize))
                .field("sec[17]", &self.sec(17usize))
                .field("sec[18]", &self.sec(18usize))
                .field("sec[19]", &self.sec(19usize))
                .field("sec[20]", &self.sec(20usize))
                .field("sec[21]", &self.sec(21usize))
                .field("sec[22]", &self.sec(22usize))
                .field("sec[23]", &self.sec(23usize))
                .field("sec[24]", &self.sec(24usize))
                .field("sec[25]", &self.sec(25usize))
                .field("sec[26]", &self.sec(26usize))
                .field("sec[27]", &self.sec(27usize))
                .field("sec[28]", &self.sec(28usize))
                .field("sec[29]", &self.sec(29usize))
                .field("sec[30]", &self.sec(30usize))
                .field("sec[31]", &self.sec(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seccfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seccfgr {{ sec[0]: {=bool:?}, sec[1]: {=bool:?}, sec[2]: {=bool:?}, sec[3]: {=bool:?}, sec[4]: {=bool:?}, sec[5]: {=bool:?}, sec[6]: {=bool:?}, sec[7]: {=bool:?}, sec[8]: {=bool:?}, sec[9]: {=bool:?}, sec[10]: {=bool:?}, sec[11]: {=bool:?}, sec[12]: {=bool:?}, sec[13]: {=bool:?}, sec[14]: {=bool:?}, sec[15]: {=bool:?}, sec[16]: {=bool:?}, sec[17]: {=bool:?}, sec[18]: {=bool:?}, sec[19]: {=bool:?}, sec[20]: {=bool:?}, sec[21]: {=bool:?}, sec[22]: {=bool:?}, sec[23]: {=bool:?}, sec[24]: {=bool:?}, sec[25]: {=bool:?}, sec[26]: {=bool:?}, sec[27]: {=bool:?}, sec[28]: {=bool:?}, sec[29]: {=bool:?}, sec[30]: {=bool:?}, sec[31]: {=bool:?} }}",
                self.sec(0usize),
                self.sec(1usize),
                self.sec(2usize),
                self.sec(3usize),
                self.sec(4usize),
                self.sec(5usize),
                self.sec(6usize),
                self.sec(7usize),
                self.sec(8usize),
                self.sec(9usize),
                self.sec(10usize),
                self.sec(11usize),
                self.sec(12usize),
                self.sec(13usize),
                self.sec(14usize),
                self.sec(15usize),
                self.sec(16usize),
                self.sec(17usize),
                self.sec(18usize),
                self.sec(19usize),
                self.sec(20usize),
                self.sec(21usize),
                self.sec(22usize),
                self.sec(23usize),
                self.sec(24usize),
                self.sec(25usize),
                self.sec(26usize),
                self.sec(27usize),
                self.sec(28usize),
                self.sec(29usize),
                self.sec(30usize),
                self.sec(31usize)
            )
        }
    }
    #[doc = "TZSC secure configuration register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Seccfgr1(pub u32);
    impl Seccfgr1 {
        #[doc = "Secure access mode for TIM2."]
        #[must_use]
        #[inline(always)]
        pub const fn tim2sec(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM2."]
        #[inline(always)]
        pub const fn set_tim2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Secure access mode for TIM3."]
        #[must_use]
        #[inline(always)]
        pub const fn tim3sec(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM3."]
        #[inline(always)]
        pub const fn set_tim3sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Secure access mode for TIM4."]
        #[must_use]
        #[inline(always)]
        pub const fn tim4sec(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM4."]
        #[inline(always)]
        pub const fn set_tim4sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Secure access mode for TIM5."]
        #[must_use]
        #[inline(always)]
        pub const fn tim5sec(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM5."]
        #[inline(always)]
        pub const fn set_tim5sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Secure access mode for TIM6."]
        #[must_use]
        #[inline(always)]
        pub const fn tim6sec(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM6."]
        #[inline(always)]
        pub const fn set_tim6sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Secure access mode for TIM7."]
        #[must_use]
        #[inline(always)]
        pub const fn tim7sec(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM7."]
        #[inline(always)]
        pub const fn set_tim7sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Secure access mode for TIM12."]
        #[must_use]
        #[inline(always)]
        pub const fn tim12sec(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM12."]
        #[inline(always)]
        pub const fn set_tim12sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Secure access mode for TIM13."]
        #[must_use]
        #[inline(always)]
        pub const fn tim13sec(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM13."]
        #[inline(always)]
        pub const fn set_tim13sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Secure access mode for TIM14."]
        #[must_use]
        #[inline(always)]
        pub const fn tim14sec(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM14."]
        #[inline(always)]
        pub const fn set_tim14sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Secure access mode for WWDG."]
        #[must_use]
        #[inline(always)]
        pub const fn wwdgsec(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for WWDG."]
        #[inline(always)]
        pub const fn set_wwdgsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Secure access mode for IWDG."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdgsec(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for IWDG."]
        #[inline(always)]
        pub const fn set_iwdgsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Secure access mode for SPI2."]
        #[must_use]
        #[inline(always)]
        pub const fn spi2sec(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SPI2."]
        #[inline(always)]
        pub const fn set_spi2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Secure access mode for SPI3."]
        #[must_use]
        #[inline(always)]
        pub const fn spi3sec(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SPI3."]
        #[inline(always)]
        pub const fn set_spi3sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Secure access mode for USART2."]
        #[must_use]
        #[inline(always)]
        pub const fn usart2sec(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for USART2."]
        #[inline(always)]
        pub const fn set_usart2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Secure access mode for USART3."]
        #[must_use]
        #[inline(always)]
        pub const fn usart3sec(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for USART3."]
        #[inline(always)]
        pub const fn set_usart3sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Secure access mode for UART4."]
        #[must_use]
        #[inline(always)]
        pub const fn uart4sec(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for UART4."]
        #[inline(always)]
        pub const fn set_uart4sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Secure access mode for UART5."]
        #[must_use]
        #[inline(always)]
        pub const fn uart5sec(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for UART5."]
        #[inline(always)]
        pub const fn set_uart5sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Secure access mode for I2C1."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1sec(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I2C1."]
        #[inline(always)]
        pub const fn set_i2c1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Secure access mode for I2C2."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c2sec(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I2C2."]
        #[inline(always)]
        pub const fn set_i2c2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Secure access mode for I3C1."]
        #[must_use]
        #[inline(always)]
        pub const fn i3c1sec(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I3C1."]
        #[inline(always)]
        pub const fn set_i3c1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Secure access mode for CRS."]
        #[must_use]
        #[inline(always)]
        pub const fn crssec(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for CRS."]
        #[inline(always)]
        pub const fn set_crssec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Secure access mode for USART6."]
        #[must_use]
        #[inline(always)]
        pub const fn usart6sec(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for USART6."]
        #[inline(always)]
        pub const fn set_usart6sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Secure access mode for USART10."]
        #[must_use]
        #[inline(always)]
        pub const fn usart10sec(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for USART10."]
        #[inline(always)]
        pub const fn set_usart10sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Secure access mode for USART11."]
        #[must_use]
        #[inline(always)]
        pub const fn usart11sec(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for USART11."]
        #[inline(always)]
        pub const fn set_usart11sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Secure access mode for HDMICEC."]
        #[must_use]
        #[inline(always)]
        pub const fn hdmicecsec(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for HDMICEC."]
        #[inline(always)]
        pub const fn set_hdmicecsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Secure access mode for DAC1."]
        #[must_use]
        #[inline(always)]
        pub const fn dac1sec(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for DAC1."]
        #[inline(always)]
        pub const fn set_dac1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Secure access mode for UART7."]
        #[must_use]
        #[inline(always)]
        pub const fn uart7sec(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for UART7."]
        #[inline(always)]
        pub const fn set_uart7sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Secure access mode for UART8."]
        #[must_use]
        #[inline(always)]
        pub const fn uart8sec(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for UART8."]
        #[inline(always)]
        pub const fn set_uart8sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Secure access mode for UART9."]
        #[must_use]
        #[inline(always)]
        pub const fn uart9sec(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for UART9."]
        #[inline(always)]
        pub const fn set_uart9sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Secure access mode for UART12."]
        #[must_use]
        #[inline(always)]
        pub const fn uart12sec(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for UART12."]
        #[inline(always)]
        pub const fn set_uart12sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Secure access mode for DTS."]
        #[must_use]
        #[inline(always)]
        pub const fn dtssec(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for DTS."]
        #[inline(always)]
        pub const fn set_dtssec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Secure access mode for LPTIM2."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim2sec(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for LPTIM2."]
        #[inline(always)]
        pub const fn set_lptim2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Seccfgr1 {
        #[inline(always)]
        fn default() -> Seccfgr1 {
            Seccfgr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Seccfgr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Seccfgr1")
                .field("tim2sec", &self.tim2sec())
                .field("tim3sec", &self.tim3sec())
                .field("tim4sec", &self.tim4sec())
                .field("tim5sec", &self.tim5sec())
                .field("tim6sec", &self.tim6sec())
                .field("tim7sec", &self.tim7sec())
                .field("tim12sec", &self.tim12sec())
                .field("tim13sec", &self.tim13sec())
                .field("tim14sec", &self.tim14sec())
                .field("wwdgsec", &self.wwdgsec())
                .field("iwdgsec", &self.iwdgsec())
                .field("spi2sec", &self.spi2sec())
                .field("spi3sec", &self.spi3sec())
                .field("usart2sec", &self.usart2sec())
                .field("usart3sec", &self.usart3sec())
                .field("uart4sec", &self.uart4sec())
                .field("uart5sec", &self.uart5sec())
                .field("i2c1sec", &self.i2c1sec())
                .field("i2c2sec", &self.i2c2sec())
                .field("i3c1sec", &self.i3c1sec())
                .field("crssec", &self.crssec())
                .field("usart6sec", &self.usart6sec())
                .field("usart10sec", &self.usart10sec())
                .field("usart11sec", &self.usart11sec())
                .field("hdmicecsec", &self.hdmicecsec())
                .field("dac1sec", &self.dac1sec())
                .field("uart7sec", &self.uart7sec())
                .field("uart8sec", &self.uart8sec())
                .field("uart9sec", &self.uart9sec())
                .field("uart12sec", &self.uart12sec())
                .field("dtssec", &self.dtssec())
                .field("lptim2sec", &self.lptim2sec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seccfgr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seccfgr1 {{ tim2sec: {=bool:?}, tim3sec: {=bool:?}, tim4sec: {=bool:?}, tim5sec: {=bool:?}, tim6sec: {=bool:?}, tim7sec: {=bool:?}, tim12sec: {=bool:?}, tim13sec: {=bool:?}, tim14sec: {=bool:?}, wwdgsec: {=bool:?}, iwdgsec: {=bool:?}, spi2sec: {=bool:?}, spi3sec: {=bool:?}, usart2sec: {=bool:?}, usart3sec: {=bool:?}, uart4sec: {=bool:?}, uart5sec: {=bool:?}, i2c1sec: {=bool:?}, i2c2sec: {=bool:?}, i3c1sec: {=bool:?}, crssec: {=bool:?}, usart6sec: {=bool:?}, usart10sec: {=bool:?}, usart11sec: {=bool:?}, hdmicecsec: {=bool:?}, dac1sec: {=bool:?}, uart7sec: {=bool:?}, uart8sec: {=bool:?}, uart9sec: {=bool:?}, uart12sec: {=bool:?}, dtssec: {=bool:?}, lptim2sec: {=bool:?} }}",
                self.tim2sec(),
                self.tim3sec(),
                self.tim4sec(),
                self.tim5sec(),
                self.tim6sec(),
                self.tim7sec(),
                self.tim12sec(),
                self.tim13sec(),
                self.tim14sec(),
                self.wwdgsec(),
                self.iwdgsec(),
                self.spi2sec(),
                self.spi3sec(),
                self.usart2sec(),
                self.usart3sec(),
                self.uart4sec(),
                self.uart5sec(),
                self.i2c1sec(),
                self.i2c2sec(),
                self.i3c1sec(),
                self.crssec(),
                self.usart6sec(),
                self.usart10sec(),
                self.usart11sec(),
                self.hdmicecsec(),
                self.dac1sec(),
                self.uart7sec(),
                self.uart8sec(),
                self.uart9sec(),
                self.uart12sec(),
                self.dtssec(),
                self.lptim2sec()
            )
        }
    }
    #[doc = "TZSC secure configuration register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Seccfgr2(pub u32);
    impl Seccfgr2 {
        #[doc = "Secure access mode for FDCAN1."]
        #[must_use]
        #[inline(always)]
        pub const fn fdcan1sec(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for FDCAN1."]
        #[inline(always)]
        pub const fn set_fdcan1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Secure access mode for FDCAN2."]
        #[must_use]
        #[inline(always)]
        pub const fn fdcan2sec(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for FDCAN2."]
        #[inline(always)]
        pub const fn set_fdcan2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Secure access mode for UCPD."]
        #[must_use]
        #[inline(always)]
        pub const fn ucpd1sec(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for UCPD."]
        #[inline(always)]
        pub const fn set_ucpd1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Secure access mode for OPAMP (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn opampsec(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for OPAMP (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_opampsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Secure access mode for COMP."]
        #[must_use]
        #[inline(always)]
        pub const fn compsec(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for COMP."]
        #[inline(always)]
        pub const fn set_compsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Secure access mode for FDCAN3 (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn fdcan3sec(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for FDCAN3 (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_fdcan3sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Secure access mode for TIM1."]
        #[must_use]
        #[inline(always)]
        pub const fn tim1sec(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM1."]
        #[inline(always)]
        pub const fn set_tim1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Secure access mode for SPI1."]
        #[must_use]
        #[inline(always)]
        pub const fn spi1sec(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SPI1."]
        #[inline(always)]
        pub const fn set_spi1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Secure access mode for TIM8."]
        #[must_use]
        #[inline(always)]
        pub const fn tim8sec(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM8."]
        #[inline(always)]
        pub const fn set_tim8sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Secure access mode for USART1."]
        #[must_use]
        #[inline(always)]
        pub const fn usart1sec(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for USART1."]
        #[inline(always)]
        pub const fn set_usart1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Secure access mode for TIM15."]
        #[must_use]
        #[inline(always)]
        pub const fn tim15sec(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM15."]
        #[inline(always)]
        pub const fn set_tim15sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Secure access mode for TIM16."]
        #[must_use]
        #[inline(always)]
        pub const fn tim16sec(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM16."]
        #[inline(always)]
        pub const fn set_tim16sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Secure access mode for TIM17."]
        #[must_use]
        #[inline(always)]
        pub const fn tim17sec(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM17."]
        #[inline(always)]
        pub const fn set_tim17sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Secure access mode for SPI4."]
        #[must_use]
        #[inline(always)]
        pub const fn spi4sec(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SPI4."]
        #[inline(always)]
        pub const fn set_spi4sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Secure access mode for SPI6."]
        #[must_use]
        #[inline(always)]
        pub const fn spi6sec(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SPI6."]
        #[inline(always)]
        pub const fn set_spi6sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Secure access mode for SAI1."]
        #[must_use]
        #[inline(always)]
        pub const fn sai1sec(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SAI1."]
        #[inline(always)]
        pub const fn set_sai1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Secure access mode for SAI2."]
        #[must_use]
        #[inline(always)]
        pub const fn sai2sec(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SAI2."]
        #[inline(always)]
        pub const fn set_sai2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Secure access mode for USB (only on STM32H52x/H53x/H54x/H55x/H56x/H57x)."]
        #[must_use]
        #[inline(always)]
        pub const fn usbsec(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for USB (only on STM32H52x/H53x/H54x/H55x/H56x/H57x)."]
        #[inline(always)]
        pub const fn set_usbsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Secure access mode for LTDC (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn ltdcsec(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for LTDC (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_ltdcsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Secure access mode for GFXTIM (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn gfxtimsec(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for GFXTIM (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_gfxtimsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Secure access mode for SPI5."]
        #[must_use]
        #[inline(always)]
        pub const fn spi5sec(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SPI5."]
        #[inline(always)]
        pub const fn set_spi5sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Secure access mode for LPUART."]
        #[must_use]
        #[inline(always)]
        pub const fn lpuart1sec(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for LPUART."]
        #[inline(always)]
        pub const fn set_lpuart1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Secure access mode for I2C3."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c3sec(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I2C3."]
        #[inline(always)]
        pub const fn set_i2c3sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Secure access mode for I2C4."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c4sec(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I2C4."]
        #[inline(always)]
        pub const fn set_i2c4sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Secure access mode for LPTIM1."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim1sec(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for LPTIM1."]
        #[inline(always)]
        pub const fn set_lptim1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Secure access mode for LPTIM3."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim3sec(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for LPTIM3."]
        #[inline(always)]
        pub const fn set_lptim3sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Secure access mode for LPTIM4."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim4sec(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for LPTIM4."]
        #[inline(always)]
        pub const fn set_lptim4sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Secure access mode for LPTIM5."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim5sec(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for LPTIM5."]
        #[inline(always)]
        pub const fn set_lptim5sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Seccfgr2 {
        #[inline(always)]
        fn default() -> Seccfgr2 {
            Seccfgr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Seccfgr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Seccfgr2")
                .field("fdcan1sec", &self.fdcan1sec())
                .field("fdcan2sec", &self.fdcan2sec())
                .field("ucpd1sec", &self.ucpd1sec())
                .field("opampsec", &self.opampsec())
                .field("compsec", &self.compsec())
                .field("fdcan3sec", &self.fdcan3sec())
                .field("tim1sec", &self.tim1sec())
                .field("spi1sec", &self.spi1sec())
                .field("tim8sec", &self.tim8sec())
                .field("usart1sec", &self.usart1sec())
                .field("tim15sec", &self.tim15sec())
                .field("tim16sec", &self.tim16sec())
                .field("tim17sec", &self.tim17sec())
                .field("spi4sec", &self.spi4sec())
                .field("spi6sec", &self.spi6sec())
                .field("sai1sec", &self.sai1sec())
                .field("sai2sec", &self.sai2sec())
                .field("usbsec", &self.usbsec())
                .field("ltdcsec", &self.ltdcsec())
                .field("gfxtimsec", &self.gfxtimsec())
                .field("spi5sec", &self.spi5sec())
                .field("lpuart1sec", &self.lpuart1sec())
                .field("i2c3sec", &self.i2c3sec())
                .field("i2c4sec", &self.i2c4sec())
                .field("lptim1sec", &self.lptim1sec())
                .field("lptim3sec", &self.lptim3sec())
                .field("lptim4sec", &self.lptim4sec())
                .field("lptim5sec", &self.lptim5sec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seccfgr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seccfgr2 {{ fdcan1sec: {=bool:?}, fdcan2sec: {=bool:?}, ucpd1sec: {=bool:?}, opampsec: {=bool:?}, compsec: {=bool:?}, fdcan3sec: {=bool:?}, tim1sec: {=bool:?}, spi1sec: {=bool:?}, tim8sec: {=bool:?}, usart1sec: {=bool:?}, tim15sec: {=bool:?}, tim16sec: {=bool:?}, tim17sec: {=bool:?}, spi4sec: {=bool:?}, spi6sec: {=bool:?}, sai1sec: {=bool:?}, sai2sec: {=bool:?}, usbsec: {=bool:?}, ltdcsec: {=bool:?}, gfxtimsec: {=bool:?}, spi5sec: {=bool:?}, lpuart1sec: {=bool:?}, i2c3sec: {=bool:?}, i2c4sec: {=bool:?}, lptim1sec: {=bool:?}, lptim3sec: {=bool:?}, lptim4sec: {=bool:?}, lptim5sec: {=bool:?} }}",
                self.fdcan1sec(),
                self.fdcan2sec(),
                self.ucpd1sec(),
                self.opampsec(),
                self.compsec(),
                self.fdcan3sec(),
                self.tim1sec(),
                self.spi1sec(),
                self.tim8sec(),
                self.usart1sec(),
                self.tim15sec(),
                self.tim16sec(),
                self.tim17sec(),
                self.spi4sec(),
                self.spi6sec(),
                self.sai1sec(),
                self.sai2sec(),
                self.usbsec(),
                self.ltdcsec(),
                self.gfxtimsec(),
                self.spi5sec(),
                self.lpuart1sec(),
                self.i2c3sec(),
                self.i2c4sec(),
                self.lptim1sec(),
                self.lptim3sec(),
                self.lptim4sec(),
                self.lptim5sec()
            )
        }
    }
    #[doc = "TZSC secure configuration register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Seccfgr3(pub u32);
    impl Seccfgr3 {
        #[doc = "Secure access mode for LPTIM6."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim6sec(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for LPTIM6."]
        #[inline(always)]
        pub const fn set_lptim6sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Secure access mode for VREFBUF."]
        #[must_use]
        #[inline(always)]
        pub const fn vrefbufsec(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for VREFBUF."]
        #[inline(always)]
        pub const fn set_vrefbufsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Secure access mode for I3C2."]
        #[must_use]
        #[inline(always)]
        pub const fn i3c2sec(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I3C2."]
        #[inline(always)]
        pub const fn set_i3c2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Secure access mode for CCB."]
        #[must_use]
        #[inline(always)]
        pub const fn ccbsec(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for CCB."]
        #[inline(always)]
        pub const fn set_ccbsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Secure access mode for OCTOSPIM (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn octospimsec(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for OCTOSPIM (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_octospimsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Secure access mode for ADC3."]
        #[must_use]
        #[inline(always)]
        pub const fn adc3sec(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for ADC3."]
        #[inline(always)]
        pub const fn set_adc3sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Secure access mode for ADF1 (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn adf1sec(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for ADF1 (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_adf1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Secure access mode for CRC."]
        #[must_use]
        #[inline(always)]
        pub const fn crcsec(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for CRC."]
        #[inline(always)]
        pub const fn set_crcsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Secure access mode for CORDIC."]
        #[must_use]
        #[inline(always)]
        pub const fn cordicsec(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for CORDIC."]
        #[inline(always)]
        pub const fn set_cordicsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Secure access mode for FMAC."]
        #[must_use]
        #[inline(always)]
        pub const fn fmacsec(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for FMAC."]
        #[inline(always)]
        pub const fn set_fmacsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Secure access mode for register of ETH."]
        #[must_use]
        #[inline(always)]
        pub const fn ethsec(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for register of ETH."]
        #[inline(always)]
        pub const fn set_ethsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Secure access mode for ICACHE."]
        #[must_use]
        #[inline(always)]
        pub const fn icachesec(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for ICACHE."]
        #[inline(always)]
        pub const fn set_icachesec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Secure access mode for DCACHE."]
        #[must_use]
        #[inline(always)]
        pub const fn dcache1sec(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for DCACHE."]
        #[inline(always)]
        pub const fn set_dcache1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Secure access mode for ADC1 and ADC2."]
        #[must_use]
        #[inline(always)]
        pub const fn adc12sec(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for ADC1 and ADC2."]
        #[inline(always)]
        pub const fn set_adc12sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Secure access mode for DCMI."]
        #[must_use]
        #[inline(always)]
        pub const fn dcmisec(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for DCMI."]
        #[inline(always)]
        pub const fn set_dcmisec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Secure access mode for AES."]
        #[must_use]
        #[inline(always)]
        pub const fn aessec(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for AES."]
        #[inline(always)]
        pub const fn set_aessec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Secure access mode for HASH."]
        #[must_use]
        #[inline(always)]
        pub const fn hashsec(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for HASH."]
        #[inline(always)]
        pub const fn set_hashsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Secure access mode for RNG."]
        #[must_use]
        #[inline(always)]
        pub const fn rngsec(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for RNG."]
        #[inline(always)]
        pub const fn set_rngsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Secure access mode for SAES."]
        #[must_use]
        #[inline(always)]
        pub const fn saessec(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SAES."]
        #[inline(always)]
        pub const fn set_saessec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Secure access mode for PKA."]
        #[must_use]
        #[inline(always)]
        pub const fn pkasec(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for PKA."]
        #[inline(always)]
        pub const fn set_pkasec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Secure access mode for SDMMC1."]
        #[must_use]
        #[inline(always)]
        pub const fn sdmmc1sec(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SDMMC1."]
        #[inline(always)]
        pub const fn set_sdmmc1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Secure access mode for SDMMC2."]
        #[must_use]
        #[inline(always)]
        pub const fn sdmmc2sec(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SDMMC2."]
        #[inline(always)]
        pub const fn set_sdmmc2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Secure access mode for FMC."]
        #[must_use]
        #[inline(always)]
        pub const fn fmcsec(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for FMC."]
        #[inline(always)]
        pub const fn set_fmcsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Secure access mode for OCTOSPI1."]
        #[must_use]
        #[inline(always)]
        pub const fn octospi1sec(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for OCTOSPI1."]
        #[inline(always)]
        pub const fn set_octospi1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Secure access mode for OCTOSPI2 (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn octospi2sec(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for OCTOSPI2 (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_octospi2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Secure access mode for RAMSCFG."]
        #[must_use]
        #[inline(always)]
        pub const fn ramcfgsec(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for RAMSCFG."]
        #[inline(always)]
        pub const fn set_ramcfgsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Secure access mode for MDF1 (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn mdf1sec(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for MDF1 (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_mdf1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Secure access mode for DMA2D (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn dma2dsec(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for DMA2D (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_dma2dsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Secure access mode for JPEG (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn jpegsec(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for JPEG (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_jpegsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Secure access mode for OTGHS (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn otghssec(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for OTGHS (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_otghssec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Secure access mode for OTGFS (only on STM32H5Ex/H5Fx)."]
        #[must_use]
        #[inline(always)]
        pub const fn otgfssec(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for OTGFS (only on STM32H5Ex/H5Fx)."]
        #[inline(always)]
        pub const fn set_otgfssec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Seccfgr3 {
        #[inline(always)]
        fn default() -> Seccfgr3 {
            Seccfgr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Seccfgr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Seccfgr3")
                .field("lptim6sec", &self.lptim6sec())
                .field("vrefbufsec", &self.vrefbufsec())
                .field("i3c2sec", &self.i3c2sec())
                .field("ccbsec", &self.ccbsec())
                .field("octospimsec", &self.octospimsec())
                .field("adc3sec", &self.adc3sec())
                .field("adf1sec", &self.adf1sec())
                .field("crcsec", &self.crcsec())
                .field("cordicsec", &self.cordicsec())
                .field("fmacsec", &self.fmacsec())
                .field("ethsec", &self.ethsec())
                .field("icachesec", &self.icachesec())
                .field("dcache1sec", &self.dcache1sec())
                .field("adc12sec", &self.adc12sec())
                .field("dcmisec", &self.dcmisec())
                .field("aessec", &self.aessec())
                .field("hashsec", &self.hashsec())
                .field("rngsec", &self.rngsec())
                .field("saessec", &self.saessec())
                .field("pkasec", &self.pkasec())
                .field("sdmmc1sec", &self.sdmmc1sec())
                .field("sdmmc2sec", &self.sdmmc2sec())
                .field("fmcsec", &self.fmcsec())
                .field("octospi1sec", &self.octospi1sec())
                .field("octospi2sec", &self.octospi2sec())
                .field("ramcfgsec", &self.ramcfgsec())
                .field("mdf1sec", &self.mdf1sec())
                .field("dma2dsec", &self.dma2dsec())
                .field("jpegsec", &self.jpegsec())
                .field("otghssec", &self.otghssec())
                .field("otgfssec", &self.otgfssec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seccfgr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seccfgr3 {{ lptim6sec: {=bool:?}, vrefbufsec: {=bool:?}, i3c2sec: {=bool:?}, ccbsec: {=bool:?}, octospimsec: {=bool:?}, adc3sec: {=bool:?}, adf1sec: {=bool:?}, crcsec: {=bool:?}, cordicsec: {=bool:?}, fmacsec: {=bool:?}, ethsec: {=bool:?}, icachesec: {=bool:?}, dcache1sec: {=bool:?}, adc12sec: {=bool:?}, dcmisec: {=bool:?}, aessec: {=bool:?}, hashsec: {=bool:?}, rngsec: {=bool:?}, saessec: {=bool:?}, pkasec: {=bool:?}, sdmmc1sec: {=bool:?}, sdmmc2sec: {=bool:?}, fmcsec: {=bool:?}, octospi1sec: {=bool:?}, octospi2sec: {=bool:?}, ramcfgsec: {=bool:?}, mdf1sec: {=bool:?}, dma2dsec: {=bool:?}, jpegsec: {=bool:?}, otghssec: {=bool:?}, otgfssec: {=bool:?} }}",
                self.lptim6sec(),
                self.vrefbufsec(),
                self.i3c2sec(),
                self.ccbsec(),
                self.octospimsec(),
                self.adc3sec(),
                self.adf1sec(),
                self.crcsec(),
                self.cordicsec(),
                self.fmacsec(),
                self.ethsec(),
                self.icachesec(),
                self.dcache1sec(),
                self.adc12sec(),
                self.dcmisec(),
                self.aessec(),
                self.hashsec(),
                self.rngsec(),
                self.saessec(),
                self.pkasec(),
                self.sdmmc1sec(),
                self.sdmmc2sec(),
                self.fmcsec(),
                self.octospi1sec(),
                self.octospi2sec(),
                self.ramcfgsec(),
                self.mdf1sec(),
                self.dma2dsec(),
                self.jpegsec(),
                self.otghssec(),
                self.otgfssec()
            )
        }
    }
    #[doc = "TZIC status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "Illegal access flag, one bit per source."]
        #[must_use]
        #[inline(always)]
        pub const fn f(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Illegal access flag, one bit per source."]
        #[inline(always)]
        pub const fn set_f(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Sr {
        #[inline(always)]
        fn default() -> Sr {
            Sr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sr").field("f", &self.f()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Sr {{ f: {=u32:?} }}", self.f())
        }
    }
}
