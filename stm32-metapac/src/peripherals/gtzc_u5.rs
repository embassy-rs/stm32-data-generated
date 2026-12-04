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
    #[doc = "MPCBB configuration lock register 2."]
    #[inline(always)]
    pub const fn cfglock2(self) -> crate::common::Reg<regs::Cfglock2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "MPCBB security configuration for super-block register."]
    #[inline(always)]
    pub const fn seccfgr(self, n: usize) -> crate::common::Reg<regs::Seccfgr, crate::common::RW> {
        assert!(n < 52usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize + n * 4usize) as _) }
    }
    #[doc = "MPCBB privilege configuration for super-block register."]
    #[inline(always)]
    pub const fn privcfgr(self, n: usize) -> crate::common::Reg<regs::Privcfgr, crate::common::RW> {
        assert!(n < 52usize);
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
    #[doc = "TZSC memory 5 sub-region A watermark configuration register."]
    #[inline(always)]
    pub const fn mpcwm5acfgr(self) -> crate::common::Reg<regs::Mpcwmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "TZSC memory 5 sub-region A watermark register."]
    #[inline(always)]
    pub const fn mpcwm5ar(self) -> crate::common::Reg<regs::Mpcwmar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
    #[doc = "TZSC memory 5 sub-region B watermark configuration register."]
    #[inline(always)]
    pub const fn mpcwm5bcfgr(self) -> crate::common::Reg<regs::Mpcwmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x88usize) as _) }
    }
    #[doc = "TZSC memory 5 sub-region B watermark register."]
    #[inline(always)]
    pub const fn mpcwm5br(self) -> crate::common::Reg<regs::Mpcwmbr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x8cusize) as _) }
    }
    #[doc = "TZSC memory 6 sub-region A watermark configuration register."]
    #[inline(always)]
    pub const fn mpcwm6acfgr(self) -> crate::common::Reg<regs::Mpcwmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x90usize) as _) }
    }
    #[doc = "TZSC memory 6 sub-region A watermark register."]
    #[inline(always)]
    pub const fn mpcwm6ar(self) -> crate::common::Reg<regs::Mpcwmar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x94usize) as _) }
    }
    #[doc = "TZSC memory 6 sub-region B watermark configuration register."]
    #[inline(always)]
    pub const fn mpcwm6bcfgr(self) -> crate::common::Reg<regs::Mpcwmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x98usize) as _) }
    }
    #[doc = "TZSC memory 6 sub-region B watermark register."]
    #[inline(always)]
    pub const fn mpcwm6br(self) -> crate::common::Reg<regs::Mpcwmbr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x9cusize) as _) }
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
    #[doc = "MPCBB configuration lock register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfglock2(pub u32);
    impl Cfglock2 {
        #[doc = "Security/privilege configuration lock for super-block 32+n."]
        #[must_use]
        #[inline(always)]
        pub const fn splck(&self, n: usize) -> bool {
            assert!(n < 20usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Security/privilege configuration lock for super-block 32+n."]
        #[inline(always)]
        pub const fn set_splck(&mut self, n: usize, val: bool) {
            assert!(n < 20usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Cfglock2 {
        #[inline(always)]
        fn default() -> Cfglock2 {
            Cfglock2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cfglock2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfglock2")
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
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfglock2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfglock2 {{ splck[0]: {=bool:?}, splck[1]: {=bool:?}, splck[2]: {=bool:?}, splck[3]: {=bool:?}, splck[4]: {=bool:?}, splck[5]: {=bool:?}, splck[6]: {=bool:?}, splck[7]: {=bool:?}, splck[8]: {=bool:?}, splck[9]: {=bool:?}, splck[10]: {=bool:?}, splck[11]: {=bool:?}, splck[12]: {=bool:?}, splck[13]: {=bool:?}, splck[14]: {=bool:?}, splck[15]: {=bool:?}, splck[16]: {=bool:?}, splck[17]: {=bool:?}, splck[18]: {=bool:?}, splck[19]: {=bool:?} }}",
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
                self.splck(19usize)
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
        #[doc = "Privileged access mode for WWDG."]
        #[must_use]
        #[inline(always)]
        pub const fn wwdgpriv(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for WWDG."]
        #[inline(always)]
        pub const fn set_wwdgpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Privileged access mode for IWDG."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdgpriv(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for IWDG."]
        #[inline(always)]
        pub const fn set_iwdgpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Privileged access mode for SPI2."]
        #[must_use]
        #[inline(always)]
        pub const fn spi2priv(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SPI2."]
        #[inline(always)]
        pub const fn set_spi2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Privileged access mode for USART2."]
        #[must_use]
        #[inline(always)]
        pub const fn usart2priv(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USART2."]
        #[inline(always)]
        pub const fn set_usart2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Privileged access mode for USART3."]
        #[must_use]
        #[inline(always)]
        pub const fn usart3priv(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USART3."]
        #[inline(always)]
        pub const fn set_usart3priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Privileged access mode for UART4."]
        #[must_use]
        #[inline(always)]
        pub const fn uart4priv(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for UART4."]
        #[inline(always)]
        pub const fn set_uart4priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Privileged access mode for UART5."]
        #[must_use]
        #[inline(always)]
        pub const fn uart5priv(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for UART5."]
        #[inline(always)]
        pub const fn set_uart5priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Privileged access mode for I2C1."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1priv(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I2C1."]
        #[inline(always)]
        pub const fn set_i2c1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Privileged access mode for I2C2."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c2priv(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I2C2."]
        #[inline(always)]
        pub const fn set_i2c2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Privileged access mode for CRS."]
        #[must_use]
        #[inline(always)]
        pub const fn crspriv(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for CRS."]
        #[inline(always)]
        pub const fn set_crspriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Privileged access mode for I2C4."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c4priv(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I2C4."]
        #[inline(always)]
        pub const fn set_i2c4priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Privileged access mode for LPTIM2."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim2priv(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for LPTIM2."]
        #[inline(always)]
        pub const fn set_lptim2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Privileged access mode for FDCAN1."]
        #[must_use]
        #[inline(always)]
        pub const fn fdcan1priv(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for FDCAN1."]
        #[inline(always)]
        pub const fn set_fdcan1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Privileged access mode for UCPD1."]
        #[must_use]
        #[inline(always)]
        pub const fn ucpd1priv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for UCPD1."]
        #[inline(always)]
        pub const fn set_ucpd1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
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
        #[doc = "Privileged access mode for I2C5."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c5priv(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I2C5."]
        #[inline(always)]
        pub const fn set_i2c5priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Privileged access mode for I2C6."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c6priv(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I2C6."]
        #[inline(always)]
        pub const fn set_i2c6priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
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
                .field("wwdgpriv", &self.wwdgpriv())
                .field("iwdgpriv", &self.iwdgpriv())
                .field("spi2priv", &self.spi2priv())
                .field("usart2priv", &self.usart2priv())
                .field("usart3priv", &self.usart3priv())
                .field("uart4priv", &self.uart4priv())
                .field("uart5priv", &self.uart5priv())
                .field("i2c1priv", &self.i2c1priv())
                .field("i2c2priv", &self.i2c2priv())
                .field("crspriv", &self.crspriv())
                .field("i2c4priv", &self.i2c4priv())
                .field("lptim2priv", &self.lptim2priv())
                .field("fdcan1priv", &self.fdcan1priv())
                .field("ucpd1priv", &self.ucpd1priv())
                .field("usart6priv", &self.usart6priv())
                .field("i2c5priv", &self.i2c5priv())
                .field("i2c6priv", &self.i2c6priv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr1 {{ tim2priv: {=bool:?}, tim3priv: {=bool:?}, tim4priv: {=bool:?}, tim5priv: {=bool:?}, tim6priv: {=bool:?}, tim7priv: {=bool:?}, wwdgpriv: {=bool:?}, iwdgpriv: {=bool:?}, spi2priv: {=bool:?}, usart2priv: {=bool:?}, usart3priv: {=bool:?}, uart4priv: {=bool:?}, uart5priv: {=bool:?}, i2c1priv: {=bool:?}, i2c2priv: {=bool:?}, crspriv: {=bool:?}, i2c4priv: {=bool:?}, lptim2priv: {=bool:?}, fdcan1priv: {=bool:?}, ucpd1priv: {=bool:?}, usart6priv: {=bool:?}, i2c5priv: {=bool:?}, i2c6priv: {=bool:?} }}",
                self.tim2priv(),
                self.tim3priv(),
                self.tim4priv(),
                self.tim5priv(),
                self.tim6priv(),
                self.tim7priv(),
                self.wwdgpriv(),
                self.iwdgpriv(),
                self.spi2priv(),
                self.usart2priv(),
                self.usart3priv(),
                self.uart4priv(),
                self.uart5priv(),
                self.i2c1priv(),
                self.i2c2priv(),
                self.crspriv(),
                self.i2c4priv(),
                self.lptim2priv(),
                self.fdcan1priv(),
                self.ucpd1priv(),
                self.usart6priv(),
                self.i2c5priv(),
                self.i2c6priv()
            )
        }
    }
    #[doc = "TZSC privilege configuration register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Privcfgr2(pub u32);
    impl Privcfgr2 {
        #[doc = "Privileged access mode for TIM1."]
        #[must_use]
        #[inline(always)]
        pub const fn tim1priv(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM1."]
        #[inline(always)]
        pub const fn set_tim1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Privileged access mode for SPI1."]
        #[must_use]
        #[inline(always)]
        pub const fn spi1priv(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SPI1."]
        #[inline(always)]
        pub const fn set_spi1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Privileged access mode for TIM8."]
        #[must_use]
        #[inline(always)]
        pub const fn tim8priv(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM8."]
        #[inline(always)]
        pub const fn set_tim8priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Privileged access mode for USART1."]
        #[must_use]
        #[inline(always)]
        pub const fn usart1priv(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USART1."]
        #[inline(always)]
        pub const fn set_usart1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Privileged access mode for TIM15."]
        #[must_use]
        #[inline(always)]
        pub const fn tim15priv(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM15."]
        #[inline(always)]
        pub const fn set_tim15priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Privileged access mode for TIM16."]
        #[must_use]
        #[inline(always)]
        pub const fn tim16priv(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM16."]
        #[inline(always)]
        pub const fn set_tim16priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Privileged access mode for TIM17."]
        #[must_use]
        #[inline(always)]
        pub const fn tim17priv(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM17."]
        #[inline(always)]
        pub const fn set_tim17priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Privileged access mode for SAI1."]
        #[must_use]
        #[inline(always)]
        pub const fn sai1priv(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SAI1."]
        #[inline(always)]
        pub const fn set_sai1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Privileged access mode for SAI2."]
        #[must_use]
        #[inline(always)]
        pub const fn sai2priv(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SAI2."]
        #[inline(always)]
        pub const fn set_sai2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Privileged access mode for LTDC or USB. This bit privileges the LTDC on STM32U59x/5Ax/5Fx/5Gx. It privileges the USB on STM32U535/545. It is reserved on STM32U575/585."]
        #[must_use]
        #[inline(always)]
        pub const fn ltdcusbpriv(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for LTDC or USB. This bit privileges the LTDC on STM32U59x/5Ax/5Fx/5Gx. It privileges the USB on STM32U535/545. It is reserved on STM32U575/585."]
        #[inline(always)]
        pub const fn set_ltdcusbpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Privileged access mode for DSI."]
        #[must_use]
        #[inline(always)]
        pub const fn dsipriv(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for DSI."]
        #[inline(always)]
        pub const fn set_dsipriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Privileged access mode for GFXTIM."]
        #[must_use]
        #[inline(always)]
        pub const fn gfxtimpriv(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for GFXTIM."]
        #[inline(always)]
        pub const fn set_gfxtimpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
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
                .field("tim1priv", &self.tim1priv())
                .field("spi1priv", &self.spi1priv())
                .field("tim8priv", &self.tim8priv())
                .field("usart1priv", &self.usart1priv())
                .field("tim15priv", &self.tim15priv())
                .field("tim16priv", &self.tim16priv())
                .field("tim17priv", &self.tim17priv())
                .field("sai1priv", &self.sai1priv())
                .field("sai2priv", &self.sai2priv())
                .field("ltdcusbpriv", &self.ltdcusbpriv())
                .field("dsipriv", &self.dsipriv())
                .field("gfxtimpriv", &self.gfxtimpriv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr2 {{ tim1priv: {=bool:?}, spi1priv: {=bool:?}, tim8priv: {=bool:?}, usart1priv: {=bool:?}, tim15priv: {=bool:?}, tim16priv: {=bool:?}, tim17priv: {=bool:?}, sai1priv: {=bool:?}, sai2priv: {=bool:?}, ltdcusbpriv: {=bool:?}, dsipriv: {=bool:?}, gfxtimpriv: {=bool:?} }}",
                self.tim1priv(),
                self.spi1priv(),
                self.tim8priv(),
                self.usart1priv(),
                self.tim15priv(),
                self.tim16priv(),
                self.tim17priv(),
                self.sai1priv(),
                self.sai2priv(),
                self.ltdcusbpriv(),
                self.dsipriv(),
                self.gfxtimpriv()
            )
        }
    }
    #[doc = "TZSC privilege configuration register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Privcfgr3(pub u32);
    impl Privcfgr3 {
        #[doc = "Privileged access mode for MDF1."]
        #[must_use]
        #[inline(always)]
        pub const fn mdf1priv(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for MDF1."]
        #[inline(always)]
        pub const fn set_mdf1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Privileged access mode for CORDIC."]
        #[must_use]
        #[inline(always)]
        pub const fn cordicpriv(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for CORDIC."]
        #[inline(always)]
        pub const fn set_cordicpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Privileged access mode for FMAC."]
        #[must_use]
        #[inline(always)]
        pub const fn fmacpriv(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for FMAC."]
        #[inline(always)]
        pub const fn set_fmacpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Privileged access mode for CRC."]
        #[must_use]
        #[inline(always)]
        pub const fn crcpriv(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for CRC."]
        #[inline(always)]
        pub const fn set_crcpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Privileged access mode for TSC."]
        #[must_use]
        #[inline(always)]
        pub const fn tscpriv(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TSC."]
        #[inline(always)]
        pub const fn set_tscpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Privileged access mode for register of DMA2D."]
        #[must_use]
        #[inline(always)]
        pub const fn dma2dpriv(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for register of DMA2D."]
        #[inline(always)]
        pub const fn set_dma2dpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Privileged access mode for ICACHE registers."]
        #[must_use]
        #[inline(always)]
        pub const fn icachepriv(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for ICACHE registers."]
        #[inline(always)]
        pub const fn set_icachepriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Privileged access mode for DCACHE1 registers."]
        #[must_use]
        #[inline(always)]
        pub const fn dcache1priv(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for DCACHE1 registers."]
        #[inline(always)]
        pub const fn set_dcache1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Privileged access mode for ADC1 and ADC2."]
        #[must_use]
        #[inline(always)]
        pub const fn adc12priv(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for ADC1 and ADC2."]
        #[inline(always)]
        pub const fn set_adc12priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Privileged access mode for DCMI and PSSI."]
        #[must_use]
        #[inline(always)]
        pub const fn dcmipriv(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for DCMI and PSSI."]
        #[inline(always)]
        pub const fn set_dcmipriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Privileged access mode for OTG_FS or OTG_HS."]
        #[must_use]
        #[inline(always)]
        pub const fn otgpriv(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for OTG_FS or OTG_HS."]
        #[inline(always)]
        pub const fn set_otgpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Privileged access mode for AES."]
        #[must_use]
        #[inline(always)]
        pub const fn aespriv(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for AES."]
        #[inline(always)]
        pub const fn set_aespriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Privileged access mode for HASH."]
        #[must_use]
        #[inline(always)]
        pub const fn hashpriv(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for HASH."]
        #[inline(always)]
        pub const fn set_hashpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Privileged access mode for RNG."]
        #[must_use]
        #[inline(always)]
        pub const fn rngpriv(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for RNG."]
        #[inline(always)]
        pub const fn set_rngpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Privileged access mode for PKA."]
        #[must_use]
        #[inline(always)]
        pub const fn pkapriv(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for PKA."]
        #[inline(always)]
        pub const fn set_pkapriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Privileged access mode for SAES."]
        #[must_use]
        #[inline(always)]
        pub const fn saespriv(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SAES."]
        #[inline(always)]
        pub const fn set_saespriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Privileged access mode for OCTOSPIM."]
        #[must_use]
        #[inline(always)]
        pub const fn octospimpriv(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for OCTOSPIM."]
        #[inline(always)]
        pub const fn set_octospimpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Privileged access mode for SDMMC2."]
        #[must_use]
        #[inline(always)]
        pub const fn sdmmc1priv(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SDMMC2."]
        #[inline(always)]
        pub const fn set_sdmmc1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Privileged access mode for SDMMC1."]
        #[must_use]
        #[inline(always)]
        pub const fn sdmmc2priv(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SDMMC1."]
        #[inline(always)]
        pub const fn set_sdmmc2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Privileged access mode for FSMC registers."]
        #[must_use]
        #[inline(always)]
        pub const fn fmcpriv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for FSMC registers."]
        #[inline(always)]
        pub const fn set_fmcpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Privileged access mode for OCTOSPI1."]
        #[must_use]
        #[inline(always)]
        pub const fn octospi1priv(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for OCTOSPI1."]
        #[inline(always)]
        pub const fn set_octospi1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Privileged access mode for OCTOSPI2."]
        #[must_use]
        #[inline(always)]
        pub const fn octospi2priv(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for OCTOSPI2."]
        #[inline(always)]
        pub const fn set_octospi2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Privileged access mode for RAMCFG."]
        #[must_use]
        #[inline(always)]
        pub const fn ramcfgpriv(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for RAMCFG."]
        #[inline(always)]
        pub const fn set_ramcfgpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Privileged access mode for GPU2D."]
        #[must_use]
        #[inline(always)]
        pub const fn gpu2dpriv(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for GPU2D."]
        #[inline(always)]
        pub const fn set_gpu2dpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Privileged access mode for GFXMMU."]
        #[must_use]
        #[inline(always)]
        pub const fn gfxmmupriv(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for GFXMMU."]
        #[inline(always)]
        pub const fn set_gfxmmupriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Privileged access mode for GFXMMU registers."]
        #[must_use]
        #[inline(always)]
        pub const fn gfxmmu_regpriv(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for GFXMMU registers."]
        #[inline(always)]
        pub const fn set_gfxmmu_regpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Privileged access mode for HSPI1 registers."]
        #[must_use]
        #[inline(always)]
        pub const fn hspi1priv(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for HSPI1 registers."]
        #[inline(always)]
        pub const fn set_hspi1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Privileged access mode for DCACHE2 registers."]
        #[must_use]
        #[inline(always)]
        pub const fn dcache2priv(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for DCACHE2 registers."]
        #[inline(always)]
        pub const fn set_dcache2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Privileged access mode for JPEG."]
        #[must_use]
        #[inline(always)]
        pub const fn jpegpriv(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for JPEG."]
        #[inline(always)]
        pub const fn set_jpegpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("mdf1priv", &self.mdf1priv())
                .field("cordicpriv", &self.cordicpriv())
                .field("fmacpriv", &self.fmacpriv())
                .field("crcpriv", &self.crcpriv())
                .field("tscpriv", &self.tscpriv())
                .field("dma2dpriv", &self.dma2dpriv())
                .field("icachepriv", &self.icachepriv())
                .field("dcache1priv", &self.dcache1priv())
                .field("adc12priv", &self.adc12priv())
                .field("dcmipriv", &self.dcmipriv())
                .field("otgpriv", &self.otgpriv())
                .field("aespriv", &self.aespriv())
                .field("hashpriv", &self.hashpriv())
                .field("rngpriv", &self.rngpriv())
                .field("pkapriv", &self.pkapriv())
                .field("saespriv", &self.saespriv())
                .field("octospimpriv", &self.octospimpriv())
                .field("sdmmc1priv", &self.sdmmc1priv())
                .field("sdmmc2priv", &self.sdmmc2priv())
                .field("fmcpriv", &self.fmcpriv())
                .field("octospi1priv", &self.octospi1priv())
                .field("octospi2priv", &self.octospi2priv())
                .field("ramcfgpriv", &self.ramcfgpriv())
                .field("gpu2dpriv", &self.gpu2dpriv())
                .field("gfxmmupriv", &self.gfxmmupriv())
                .field("gfxmmu_regpriv", &self.gfxmmu_regpriv())
                .field("hspi1priv", &self.hspi1priv())
                .field("dcache2priv", &self.dcache2priv())
                .field("jpegpriv", &self.jpegpriv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr3 {{ mdf1priv: {=bool:?}, cordicpriv: {=bool:?}, fmacpriv: {=bool:?}, crcpriv: {=bool:?}, tscpriv: {=bool:?}, dma2dpriv: {=bool:?}, icachepriv: {=bool:?}, dcache1priv: {=bool:?}, adc12priv: {=bool:?}, dcmipriv: {=bool:?}, otgpriv: {=bool:?}, aespriv: {=bool:?}, hashpriv: {=bool:?}, rngpriv: {=bool:?}, pkapriv: {=bool:?}, saespriv: {=bool:?}, octospimpriv: {=bool:?}, sdmmc1priv: {=bool:?}, sdmmc2priv: {=bool:?}, fmcpriv: {=bool:?}, octospi1priv: {=bool:?}, octospi2priv: {=bool:?}, ramcfgpriv: {=bool:?}, gpu2dpriv: {=bool:?}, gfxmmupriv: {=bool:?}, gfxmmu_regpriv: {=bool:?}, hspi1priv: {=bool:?}, dcache2priv: {=bool:?}, jpegpriv: {=bool:?} }}",
                self.mdf1priv(),
                self.cordicpriv(),
                self.fmacpriv(),
                self.crcpriv(),
                self.tscpriv(),
                self.dma2dpriv(),
                self.icachepriv(),
                self.dcache1priv(),
                self.adc12priv(),
                self.dcmipriv(),
                self.otgpriv(),
                self.aespriv(),
                self.hashpriv(),
                self.rngpriv(),
                self.pkapriv(),
                self.saespriv(),
                self.octospimpriv(),
                self.sdmmc1priv(),
                self.sdmmc2priv(),
                self.fmcpriv(),
                self.octospi1priv(),
                self.octospi2priv(),
                self.ramcfgpriv(),
                self.gpu2dpriv(),
                self.gfxmmupriv(),
                self.gfxmmu_regpriv(),
                self.hspi1priv(),
                self.dcache2priv(),
                self.jpegpriv()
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
        #[doc = "Secure access mode for WWDG."]
        #[must_use]
        #[inline(always)]
        pub const fn wwdgsec(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for WWDG."]
        #[inline(always)]
        pub const fn set_wwdgsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Secure access mode for IWDG."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdgsec(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for IWDG."]
        #[inline(always)]
        pub const fn set_iwdgsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Secure access mode for SPI2."]
        #[must_use]
        #[inline(always)]
        pub const fn spi2sec(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SPI2."]
        #[inline(always)]
        pub const fn set_spi2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Secure access mode for USART2."]
        #[must_use]
        #[inline(always)]
        pub const fn usart2sec(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for USART2."]
        #[inline(always)]
        pub const fn set_usart2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Secure access mode for USART3."]
        #[must_use]
        #[inline(always)]
        pub const fn usart3sec(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for USART3."]
        #[inline(always)]
        pub const fn set_usart3sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Secure access mode for UART4."]
        #[must_use]
        #[inline(always)]
        pub const fn uart4sec(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for UART4."]
        #[inline(always)]
        pub const fn set_uart4sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Secure access mode for UART5."]
        #[must_use]
        #[inline(always)]
        pub const fn uart5sec(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for UART5."]
        #[inline(always)]
        pub const fn set_uart5sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Secure access mode for I2C1."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1sec(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I2C1."]
        #[inline(always)]
        pub const fn set_i2c1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Secure access mode for I2C2."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c2sec(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I2C2."]
        #[inline(always)]
        pub const fn set_i2c2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Secure access mode for CRS."]
        #[must_use]
        #[inline(always)]
        pub const fn crssec(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for CRS."]
        #[inline(always)]
        pub const fn set_crssec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Secure access mode for I2C4."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c4sec(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I2C4."]
        #[inline(always)]
        pub const fn set_i2c4sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Secure access mode for LPTIM2."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim2sec(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for LPTIM2."]
        #[inline(always)]
        pub const fn set_lptim2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Secure access mode for FDCAN1."]
        #[must_use]
        #[inline(always)]
        pub const fn fdcan1sec(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for FDCAN1."]
        #[inline(always)]
        pub const fn set_fdcan1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Secure access mode for UCPD1."]
        #[must_use]
        #[inline(always)]
        pub const fn ucpd1sec(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for UCPD1."]
        #[inline(always)]
        pub const fn set_ucpd1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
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
        #[doc = "Secure access mode for I2C5."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c5sec(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I2C5."]
        #[inline(always)]
        pub const fn set_i2c5sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Secure access mode for I2C6."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c6sec(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I2C6."]
        #[inline(always)]
        pub const fn set_i2c6sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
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
                .field("wwdgsec", &self.wwdgsec())
                .field("iwdgsec", &self.iwdgsec())
                .field("spi2sec", &self.spi2sec())
                .field("usart2sec", &self.usart2sec())
                .field("usart3sec", &self.usart3sec())
                .field("uart4sec", &self.uart4sec())
                .field("uart5sec", &self.uart5sec())
                .field("i2c1sec", &self.i2c1sec())
                .field("i2c2sec", &self.i2c2sec())
                .field("crssec", &self.crssec())
                .field("i2c4sec", &self.i2c4sec())
                .field("lptim2sec", &self.lptim2sec())
                .field("fdcan1sec", &self.fdcan1sec())
                .field("ucpd1sec", &self.ucpd1sec())
                .field("usart6sec", &self.usart6sec())
                .field("i2c5sec", &self.i2c5sec())
                .field("i2c6sec", &self.i2c6sec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seccfgr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seccfgr1 {{ tim2sec: {=bool:?}, tim3sec: {=bool:?}, tim4sec: {=bool:?}, tim5sec: {=bool:?}, tim6sec: {=bool:?}, tim7sec: {=bool:?}, wwdgsec: {=bool:?}, iwdgsec: {=bool:?}, spi2sec: {=bool:?}, usart2sec: {=bool:?}, usart3sec: {=bool:?}, uart4sec: {=bool:?}, uart5sec: {=bool:?}, i2c1sec: {=bool:?}, i2c2sec: {=bool:?}, crssec: {=bool:?}, i2c4sec: {=bool:?}, lptim2sec: {=bool:?}, fdcan1sec: {=bool:?}, ucpd1sec: {=bool:?}, usart6sec: {=bool:?}, i2c5sec: {=bool:?}, i2c6sec: {=bool:?} }}",
                self.tim2sec(),
                self.tim3sec(),
                self.tim4sec(),
                self.tim5sec(),
                self.tim6sec(),
                self.tim7sec(),
                self.wwdgsec(),
                self.iwdgsec(),
                self.spi2sec(),
                self.usart2sec(),
                self.usart3sec(),
                self.uart4sec(),
                self.uart5sec(),
                self.i2c1sec(),
                self.i2c2sec(),
                self.crssec(),
                self.i2c4sec(),
                self.lptim2sec(),
                self.fdcan1sec(),
                self.ucpd1sec(),
                self.usart6sec(),
                self.i2c5sec(),
                self.i2c6sec()
            )
        }
    }
    #[doc = "TZSC secure configuration register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Seccfgr2(pub u32);
    impl Seccfgr2 {
        #[doc = "Secure access mode for TIM1."]
        #[must_use]
        #[inline(always)]
        pub const fn tim1sec(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM1."]
        #[inline(always)]
        pub const fn set_tim1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Secure access mode for SPI1."]
        #[must_use]
        #[inline(always)]
        pub const fn spi1sec(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SPI1."]
        #[inline(always)]
        pub const fn set_spi1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Secure access mode for TIM8."]
        #[must_use]
        #[inline(always)]
        pub const fn tim8sec(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM8."]
        #[inline(always)]
        pub const fn set_tim8sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Secure access mode for USART1."]
        #[must_use]
        #[inline(always)]
        pub const fn usart1sec(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for USART1."]
        #[inline(always)]
        pub const fn set_usart1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Secure access mode for TIM5."]
        #[must_use]
        #[inline(always)]
        pub const fn tim15sec(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM5."]
        #[inline(always)]
        pub const fn set_tim15sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Secure access mode for TIM6."]
        #[must_use]
        #[inline(always)]
        pub const fn tim16sec(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM6."]
        #[inline(always)]
        pub const fn set_tim16sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Secure access mode for TIM7."]
        #[must_use]
        #[inline(always)]
        pub const fn tim17sec(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM7."]
        #[inline(always)]
        pub const fn set_tim17sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Secure access mode for SAI1."]
        #[must_use]
        #[inline(always)]
        pub const fn sai1sec(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SAI1."]
        #[inline(always)]
        pub const fn set_sai1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Secure access mode for SAI2."]
        #[must_use]
        #[inline(always)]
        pub const fn sai2sec(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SAI2."]
        #[inline(always)]
        pub const fn set_sai2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Secure access mode for LTDC or USB. This bit is secure for the LTDC on STM32U59x/5Ax/5Fx/5Gx. It is secure for the USB on STM32U535/545. It is reserved on STM32U575/585."]
        #[must_use]
        #[inline(always)]
        pub const fn ltdcusbsec(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for LTDC or USB. This bit is secure for the LTDC on STM32U59x/5Ax/5Fx/5Gx. It is secure for the USB on STM32U535/545. It is reserved on STM32U575/585."]
        #[inline(always)]
        pub const fn set_ltdcusbsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Secure access mode for DSI."]
        #[must_use]
        #[inline(always)]
        pub const fn dsisec(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for DSI."]
        #[inline(always)]
        pub const fn set_dsisec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Secure access mode for GFXTIM."]
        #[must_use]
        #[inline(always)]
        pub const fn gfxtimsec(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for GFXTIM."]
        #[inline(always)]
        pub const fn set_gfxtimsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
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
                .field("tim1sec", &self.tim1sec())
                .field("spi1sec", &self.spi1sec())
                .field("tim8sec", &self.tim8sec())
                .field("usart1sec", &self.usart1sec())
                .field("tim15sec", &self.tim15sec())
                .field("tim16sec", &self.tim16sec())
                .field("tim17sec", &self.tim17sec())
                .field("sai1sec", &self.sai1sec())
                .field("sai2sec", &self.sai2sec())
                .field("ltdcusbsec", &self.ltdcusbsec())
                .field("dsisec", &self.dsisec())
                .field("gfxtimsec", &self.gfxtimsec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seccfgr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seccfgr2 {{ tim1sec: {=bool:?}, spi1sec: {=bool:?}, tim8sec: {=bool:?}, usart1sec: {=bool:?}, tim15sec: {=bool:?}, tim16sec: {=bool:?}, tim17sec: {=bool:?}, sai1sec: {=bool:?}, sai2sec: {=bool:?}, ltdcusbsec: {=bool:?}, dsisec: {=bool:?}, gfxtimsec: {=bool:?} }}",
                self.tim1sec(),
                self.spi1sec(),
                self.tim8sec(),
                self.usart1sec(),
                self.tim15sec(),
                self.tim16sec(),
                self.tim17sec(),
                self.sai1sec(),
                self.sai2sec(),
                self.ltdcusbsec(),
                self.dsisec(),
                self.gfxtimsec()
            )
        }
    }
    #[doc = "TZSC secure configuration register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Seccfgr3(pub u32);
    impl Seccfgr3 {
        #[doc = "Secure access mode for MDF1."]
        #[must_use]
        #[inline(always)]
        pub const fn mdf1sec(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for MDF1."]
        #[inline(always)]
        pub const fn set_mdf1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Secure access mode for CORDIC."]
        #[must_use]
        #[inline(always)]
        pub const fn cordicsec(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for CORDIC."]
        #[inline(always)]
        pub const fn set_cordicsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Secure access mode for FMAC."]
        #[must_use]
        #[inline(always)]
        pub const fn fmacsec(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for FMAC."]
        #[inline(always)]
        pub const fn set_fmacsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Secure access mode for CRC."]
        #[must_use]
        #[inline(always)]
        pub const fn crcsec(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for CRC."]
        #[inline(always)]
        pub const fn set_crcsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Secure access mode for TSC."]
        #[must_use]
        #[inline(always)]
        pub const fn tscsec(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TSC."]
        #[inline(always)]
        pub const fn set_tscsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Secure access mode for register of DMA2D."]
        #[must_use]
        #[inline(always)]
        pub const fn dma2dsec(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for register of DMA2D."]
        #[inline(always)]
        pub const fn set_dma2dsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Secure access mode for ICACHE registers."]
        #[must_use]
        #[inline(always)]
        pub const fn icachesec(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for ICACHE registers."]
        #[inline(always)]
        pub const fn set_icachesec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Secure access mode for DCACHE1 registers."]
        #[must_use]
        #[inline(always)]
        pub const fn dcache1sec(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for DCACHE1 registers."]
        #[inline(always)]
        pub const fn set_dcache1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Secure access mode for ADC1 and ADC2."]
        #[must_use]
        #[inline(always)]
        pub const fn adc12sec(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for ADC1 and ADC2."]
        #[inline(always)]
        pub const fn set_adc12sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Secure access mode for DCMI and PSSI."]
        #[must_use]
        #[inline(always)]
        pub const fn dcmisec(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for DCMI and PSSI."]
        #[inline(always)]
        pub const fn set_dcmisec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Secure access mode for OTG_FS or OTG_HS."]
        #[must_use]
        #[inline(always)]
        pub const fn otgsec(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for OTG_FS or OTG_HS."]
        #[inline(always)]
        pub const fn set_otgsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Secure access mode for AES."]
        #[must_use]
        #[inline(always)]
        pub const fn aessec(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for AES."]
        #[inline(always)]
        pub const fn set_aessec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Secure access mode for HASH."]
        #[must_use]
        #[inline(always)]
        pub const fn hashsec(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for HASH."]
        #[inline(always)]
        pub const fn set_hashsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Secure access mode for RNG."]
        #[must_use]
        #[inline(always)]
        pub const fn rngsec(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for RNG."]
        #[inline(always)]
        pub const fn set_rngsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Secure access mode for PKA."]
        #[must_use]
        #[inline(always)]
        pub const fn pkasec(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for PKA."]
        #[inline(always)]
        pub const fn set_pkasec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Secure access mode for SAES."]
        #[must_use]
        #[inline(always)]
        pub const fn saessec(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SAES."]
        #[inline(always)]
        pub const fn set_saessec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Secure access mode for OCTOSPIM."]
        #[must_use]
        #[inline(always)]
        pub const fn octospimsec(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for OCTOSPIM."]
        #[inline(always)]
        pub const fn set_octospimsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Secure access mode for SDMMC2."]
        #[must_use]
        #[inline(always)]
        pub const fn sdmmc1sec(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SDMMC2."]
        #[inline(always)]
        pub const fn set_sdmmc1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Secure access mode for SDMMC1."]
        #[must_use]
        #[inline(always)]
        pub const fn sdmmc2sec(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SDMMC1."]
        #[inline(always)]
        pub const fn set_sdmmc2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Secure access mode for FSMC registers."]
        #[must_use]
        #[inline(always)]
        pub const fn fmcsec(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for FSMC registers."]
        #[inline(always)]
        pub const fn set_fmcsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Secure access mode for OCTOSPI1 registers."]
        #[must_use]
        #[inline(always)]
        pub const fn octospi1sec(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for OCTOSPI1 registers."]
        #[inline(always)]
        pub const fn set_octospi1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Secure access mode for OCTOSPI2 registers."]
        #[must_use]
        #[inline(always)]
        pub const fn octospi2sec(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for OCTOSPI2 registers."]
        #[inline(always)]
        pub const fn set_octospi2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Secure access mode for RAMCFG."]
        #[must_use]
        #[inline(always)]
        pub const fn ramcfgsec(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for RAMCFG."]
        #[inline(always)]
        pub const fn set_ramcfgsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Secure access mode for GPU2D."]
        #[must_use]
        #[inline(always)]
        pub const fn gpu2dsec(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for GPU2D."]
        #[inline(always)]
        pub const fn set_gpu2dsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Secure access mode for GFXMMU."]
        #[must_use]
        #[inline(always)]
        pub const fn gfxmmusec(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for GFXMMU."]
        #[inline(always)]
        pub const fn set_gfxmmusec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Secure access mode for GFXMMU registers."]
        #[must_use]
        #[inline(always)]
        pub const fn gfxmmu_regsec(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for GFXMMU registers."]
        #[inline(always)]
        pub const fn set_gfxmmu_regsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Secure access mode for HSPI1 registers."]
        #[must_use]
        #[inline(always)]
        pub const fn hspi1sec(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for HSPI1 registers."]
        #[inline(always)]
        pub const fn set_hspi1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Secure access mode for DCACHE2 registers."]
        #[must_use]
        #[inline(always)]
        pub const fn dcache2sec(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for DCACHE2 registers."]
        #[inline(always)]
        pub const fn set_dcache2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Secure access mode for JPEG."]
        #[must_use]
        #[inline(always)]
        pub const fn jpegsec(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for JPEG."]
        #[inline(always)]
        pub const fn set_jpegsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("mdf1sec", &self.mdf1sec())
                .field("cordicsec", &self.cordicsec())
                .field("fmacsec", &self.fmacsec())
                .field("crcsec", &self.crcsec())
                .field("tscsec", &self.tscsec())
                .field("dma2dsec", &self.dma2dsec())
                .field("icachesec", &self.icachesec())
                .field("dcache1sec", &self.dcache1sec())
                .field("adc12sec", &self.adc12sec())
                .field("dcmisec", &self.dcmisec())
                .field("otgsec", &self.otgsec())
                .field("aessec", &self.aessec())
                .field("hashsec", &self.hashsec())
                .field("rngsec", &self.rngsec())
                .field("pkasec", &self.pkasec())
                .field("saessec", &self.saessec())
                .field("octospimsec", &self.octospimsec())
                .field("sdmmc1sec", &self.sdmmc1sec())
                .field("sdmmc2sec", &self.sdmmc2sec())
                .field("fmcsec", &self.fmcsec())
                .field("octospi1sec", &self.octospi1sec())
                .field("octospi2sec", &self.octospi2sec())
                .field("ramcfgsec", &self.ramcfgsec())
                .field("gpu2dsec", &self.gpu2dsec())
                .field("gfxmmusec", &self.gfxmmusec())
                .field("gfxmmu_regsec", &self.gfxmmu_regsec())
                .field("hspi1sec", &self.hspi1sec())
                .field("dcache2sec", &self.dcache2sec())
                .field("jpegsec", &self.jpegsec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seccfgr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seccfgr3 {{ mdf1sec: {=bool:?}, cordicsec: {=bool:?}, fmacsec: {=bool:?}, crcsec: {=bool:?}, tscsec: {=bool:?}, dma2dsec: {=bool:?}, icachesec: {=bool:?}, dcache1sec: {=bool:?}, adc12sec: {=bool:?}, dcmisec: {=bool:?}, otgsec: {=bool:?}, aessec: {=bool:?}, hashsec: {=bool:?}, rngsec: {=bool:?}, pkasec: {=bool:?}, saessec: {=bool:?}, octospimsec: {=bool:?}, sdmmc1sec: {=bool:?}, sdmmc2sec: {=bool:?}, fmcsec: {=bool:?}, octospi1sec: {=bool:?}, octospi2sec: {=bool:?}, ramcfgsec: {=bool:?}, gpu2dsec: {=bool:?}, gfxmmusec: {=bool:?}, gfxmmu_regsec: {=bool:?}, hspi1sec: {=bool:?}, dcache2sec: {=bool:?}, jpegsec: {=bool:?} }}",
                self.mdf1sec(),
                self.cordicsec(),
                self.fmacsec(),
                self.crcsec(),
                self.tscsec(),
                self.dma2dsec(),
                self.icachesec(),
                self.dcache1sec(),
                self.adc12sec(),
                self.dcmisec(),
                self.otgsec(),
                self.aessec(),
                self.hashsec(),
                self.rngsec(),
                self.pkasec(),
                self.saessec(),
                self.octospimsec(),
                self.sdmmc1sec(),
                self.sdmmc2sec(),
                self.fmcsec(),
                self.octospi1sec(),
                self.octospi2sec(),
                self.ramcfgsec(),
                self.gpu2dsec(),
                self.gfxmmusec(),
                self.gfxmmu_regsec(),
                self.hspi1sec(),
                self.dcache2sec(),
                self.jpegsec()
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
