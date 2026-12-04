#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Resource isolation framework security controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rifsc {
    ptr: *mut u8,
}
unsafe impl Send for Rifsc {}
unsafe impl Sync for Rifsc {}
impl Rifsc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "RIFSC RISC slave control register."]
    #[inline(always)]
    pub const fn risc_cr(self) -> crate::common::Reg<regs::RiscCr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "RIFSC RISC slave security configuration register."]
    #[inline(always)]
    pub const fn risc_seccfgr(self, n: usize) -> crate::common::Reg<regs::RiscSeccfgr, crate::common::RW> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 4usize) as _) }
    }
    #[doc = "RIFSC RISC slave privilege configuration register."]
    #[inline(always)]
    pub const fn risc_privcfgr(self, n: usize) -> crate::common::Reg<regs::RiscPrivcfgr, crate::common::RW> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize + n * 4usize) as _) }
    }
    #[doc = "RIFSC RISC slave resource configuration lock register."]
    #[inline(always)]
    pub const fn risc_rcfglockr(self, n: usize) -> crate::common::Reg<regs::RiscRcfglockr, crate::common::RW> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize + n * 4usize) as _) }
    }
    #[doc = "RIFSC RIMC master control register."]
    #[inline(always)]
    pub const fn rimc_cr(self) -> crate::common::Reg<regs::RimcCr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c00usize) as _) }
    }
    #[doc = "RIFSC RIMC master attribute register."]
    #[inline(always)]
    pub const fn rimc_attr(self, n: usize) -> crate::common::Reg<regs::RimcAttr, crate::common::RW> {
        assert!(n < 13usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c10usize + n * 4usize) as _) }
    }
    #[doc = "RIFSC peripheral protection status register."]
    #[inline(always)]
    pub const fn ppsr(self, n: usize) -> crate::common::Reg<regs::Ppsr, crate::common::R> {
        assert!(n < 6usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fb0usize + n * 4usize) as _) }
    }
}
pub mod regs {
    #[doc = "RIFSC peripheral protection status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ppsr(pub u32);
    impl Ppsr {
        #[doc = "Peripheral protection enable for peripheral {n + 32 * x}. 0 = SEC/PRIV/RLOCK bits not present, 1 = present."]
        #[must_use]
        #[inline(always)]
        pub const fn ppen(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Peripheral protection enable for peripheral {n + 32 * x}. 0 = SEC/PRIV/RLOCK bits not present, 1 = present."]
        #[inline(always)]
        pub const fn set_ppen(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Ppsr {
        #[inline(always)]
        fn default() -> Ppsr {
            Ppsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ppsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ppsr")
                .field("ppen[0]", &self.ppen(0usize))
                .field("ppen[1]", &self.ppen(1usize))
                .field("ppen[2]", &self.ppen(2usize))
                .field("ppen[3]", &self.ppen(3usize))
                .field("ppen[4]", &self.ppen(4usize))
                .field("ppen[5]", &self.ppen(5usize))
                .field("ppen[6]", &self.ppen(6usize))
                .field("ppen[7]", &self.ppen(7usize))
                .field("ppen[8]", &self.ppen(8usize))
                .field("ppen[9]", &self.ppen(9usize))
                .field("ppen[10]", &self.ppen(10usize))
                .field("ppen[11]", &self.ppen(11usize))
                .field("ppen[12]", &self.ppen(12usize))
                .field("ppen[13]", &self.ppen(13usize))
                .field("ppen[14]", &self.ppen(14usize))
                .field("ppen[15]", &self.ppen(15usize))
                .field("ppen[16]", &self.ppen(16usize))
                .field("ppen[17]", &self.ppen(17usize))
                .field("ppen[18]", &self.ppen(18usize))
                .field("ppen[19]", &self.ppen(19usize))
                .field("ppen[20]", &self.ppen(20usize))
                .field("ppen[21]", &self.ppen(21usize))
                .field("ppen[22]", &self.ppen(22usize))
                .field("ppen[23]", &self.ppen(23usize))
                .field("ppen[24]", &self.ppen(24usize))
                .field("ppen[25]", &self.ppen(25usize))
                .field("ppen[26]", &self.ppen(26usize))
                .field("ppen[27]", &self.ppen(27usize))
                .field("ppen[28]", &self.ppen(28usize))
                .field("ppen[29]", &self.ppen(29usize))
                .field("ppen[30]", &self.ppen(30usize))
                .field("ppen[31]", &self.ppen(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ppsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ppsr {{ ppen[0]: {=bool:?}, ppen[1]: {=bool:?}, ppen[2]: {=bool:?}, ppen[3]: {=bool:?}, ppen[4]: {=bool:?}, ppen[5]: {=bool:?}, ppen[6]: {=bool:?}, ppen[7]: {=bool:?}, ppen[8]: {=bool:?}, ppen[9]: {=bool:?}, ppen[10]: {=bool:?}, ppen[11]: {=bool:?}, ppen[12]: {=bool:?}, ppen[13]: {=bool:?}, ppen[14]: {=bool:?}, ppen[15]: {=bool:?}, ppen[16]: {=bool:?}, ppen[17]: {=bool:?}, ppen[18]: {=bool:?}, ppen[19]: {=bool:?}, ppen[20]: {=bool:?}, ppen[21]: {=bool:?}, ppen[22]: {=bool:?}, ppen[23]: {=bool:?}, ppen[24]: {=bool:?}, ppen[25]: {=bool:?}, ppen[26]: {=bool:?}, ppen[27]: {=bool:?}, ppen[28]: {=bool:?}, ppen[29]: {=bool:?}, ppen[30]: {=bool:?}, ppen[31]: {=bool:?} }}",
                self.ppen(0usize),
                self.ppen(1usize),
                self.ppen(2usize),
                self.ppen(3usize),
                self.ppen(4usize),
                self.ppen(5usize),
                self.ppen(6usize),
                self.ppen(7usize),
                self.ppen(8usize),
                self.ppen(9usize),
                self.ppen(10usize),
                self.ppen(11usize),
                self.ppen(12usize),
                self.ppen(13usize),
                self.ppen(14usize),
                self.ppen(15usize),
                self.ppen(16usize),
                self.ppen(17usize),
                self.ppen(18usize),
                self.ppen(19usize),
                self.ppen(20usize),
                self.ppen(21usize),
                self.ppen(22usize),
                self.ppen(23usize),
                self.ppen(24usize),
                self.ppen(25usize),
                self.ppen(26usize),
                self.ppen(27usize),
                self.ppen(28usize),
                self.ppen(29usize),
                self.ppen(30usize),
                self.ppen(31usize)
            )
        }
    }
    #[doc = "RIFSC RIMC master attribute register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RimcAttr(pub u32);
    impl RimcAttr {
        #[doc = "Master compartment ID. Cannot be written with 0x7 (write is ignored)."]
        #[must_use]
        #[inline(always)]
        pub const fn mcid(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x07;
            val as u8
        }
        #[doc = "Master compartment ID. Cannot be written with 0x7 (write is ignored)."]
        #[inline(always)]
        pub const fn set_mcid(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val as u32) & 0x07) << 4usize);
        }
        #[doc = "Master secure attribute."]
        #[must_use]
        #[inline(always)]
        pub const fn msec(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Master secure attribute."]
        #[inline(always)]
        pub const fn set_msec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Master privilege attribute."]
        #[must_use]
        #[inline(always)]
        pub const fn mpriv(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Master privilege attribute."]
        #[inline(always)]
        pub const fn set_mpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
    }
    impl Default for RimcAttr {
        #[inline(always)]
        fn default() -> RimcAttr {
            RimcAttr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for RimcAttr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("RimcAttr")
                .field("mcid", &self.mcid())
                .field("msec", &self.msec())
                .field("mpriv", &self.mpriv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for RimcAttr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "RimcAttr {{ mcid: {=u8:?}, msec: {=bool:?}, mpriv: {=bool:?} }}",
                self.mcid(),
                self.msec(),
                self.mpriv()
            )
        }
    }
    #[doc = "RIFSC RIMC master control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RimcCr(pub u32);
    impl RimcCr {
        #[doc = "Global lock. When set, all writes to RIFSC RIMC registers are ignored."]
        #[must_use]
        #[inline(always)]
        pub const fn glock(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Global lock. When set, all writes to RIFSC RIMC registers are ignored."]
        #[inline(always)]
        pub const fn set_glock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Debug access port compartment ID."]
        #[must_use]
        #[inline(always)]
        pub const fn dapcid(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x07;
            val as u8
        }
        #[doc = "Debug access port compartment ID."]
        #[inline(always)]
        pub const fn set_dapcid(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val as u32) & 0x07) << 8usize);
        }
    }
    impl Default for RimcCr {
        #[inline(always)]
        fn default() -> RimcCr {
            RimcCr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for RimcCr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("RimcCr")
                .field("glock", &self.glock())
                .field("dapcid", &self.dapcid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for RimcCr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "RimcCr {{ glock: {=bool:?}, dapcid: {=u8:?} }}",
                self.glock(),
                self.dapcid()
            )
        }
    }
    #[doc = "RIFSC RISC slave control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RiscCr(pub u32);
    impl RiscCr {
        #[doc = "Global lock. When set, all writes to RIFSC RISC registers are ignored."]
        #[must_use]
        #[inline(always)]
        pub const fn glock(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Global lock. When set, all writes to RIFSC RISC registers are ignored."]
        #[inline(always)]
        pub const fn set_glock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for RiscCr {
        #[inline(always)]
        fn default() -> RiscCr {
            RiscCr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for RiscCr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("RiscCr").field("glock", &self.glock()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for RiscCr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "RiscCr {{ glock: {=bool:?} }}", self.glock())
        }
    }
    #[doc = "RIFSC RISC slave privilege configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RiscPrivcfgr(pub u32);
    impl RiscPrivcfgr {
        #[doc = "Privileged-only access for peripheral {n + 32 * x}."]
        #[must_use]
        #[inline(always)]
        pub const fn priv_(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Privileged-only access for peripheral {n + 32 * x}."]
        #[inline(always)]
        pub const fn set_priv_(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for RiscPrivcfgr {
        #[inline(always)]
        fn default() -> RiscPrivcfgr {
            RiscPrivcfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for RiscPrivcfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("RiscPrivcfgr")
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
    impl defmt::Format for RiscPrivcfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "RiscPrivcfgr {{ priv_[0]: {=bool:?}, priv_[1]: {=bool:?}, priv_[2]: {=bool:?}, priv_[3]: {=bool:?}, priv_[4]: {=bool:?}, priv_[5]: {=bool:?}, priv_[6]: {=bool:?}, priv_[7]: {=bool:?}, priv_[8]: {=bool:?}, priv_[9]: {=bool:?}, priv_[10]: {=bool:?}, priv_[11]: {=bool:?}, priv_[12]: {=bool:?}, priv_[13]: {=bool:?}, priv_[14]: {=bool:?}, priv_[15]: {=bool:?}, priv_[16]: {=bool:?}, priv_[17]: {=bool:?}, priv_[18]: {=bool:?}, priv_[19]: {=bool:?}, priv_[20]: {=bool:?}, priv_[21]: {=bool:?}, priv_[22]: {=bool:?}, priv_[23]: {=bool:?}, priv_[24]: {=bool:?}, priv_[25]: {=bool:?}, priv_[26]: {=bool:?}, priv_[27]: {=bool:?}, priv_[28]: {=bool:?}, priv_[29]: {=bool:?}, priv_[30]: {=bool:?}, priv_[31]: {=bool:?} }}",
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
    #[doc = "RIFSC RISC slave resource configuration lock register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RiscRcfglockr(pub u32);
    impl RiscRcfglockr {
        #[doc = "Resource configuration lock for peripheral {n + 32 * x}."]
        #[must_use]
        #[inline(always)]
        pub const fn rlock(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Resource configuration lock for peripheral {n + 32 * x}."]
        #[inline(always)]
        pub const fn set_rlock(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for RiscRcfglockr {
        #[inline(always)]
        fn default() -> RiscRcfglockr {
            RiscRcfglockr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for RiscRcfglockr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("RiscRcfglockr")
                .field("rlock[0]", &self.rlock(0usize))
                .field("rlock[1]", &self.rlock(1usize))
                .field("rlock[2]", &self.rlock(2usize))
                .field("rlock[3]", &self.rlock(3usize))
                .field("rlock[4]", &self.rlock(4usize))
                .field("rlock[5]", &self.rlock(5usize))
                .field("rlock[6]", &self.rlock(6usize))
                .field("rlock[7]", &self.rlock(7usize))
                .field("rlock[8]", &self.rlock(8usize))
                .field("rlock[9]", &self.rlock(9usize))
                .field("rlock[10]", &self.rlock(10usize))
                .field("rlock[11]", &self.rlock(11usize))
                .field("rlock[12]", &self.rlock(12usize))
                .field("rlock[13]", &self.rlock(13usize))
                .field("rlock[14]", &self.rlock(14usize))
                .field("rlock[15]", &self.rlock(15usize))
                .field("rlock[16]", &self.rlock(16usize))
                .field("rlock[17]", &self.rlock(17usize))
                .field("rlock[18]", &self.rlock(18usize))
                .field("rlock[19]", &self.rlock(19usize))
                .field("rlock[20]", &self.rlock(20usize))
                .field("rlock[21]", &self.rlock(21usize))
                .field("rlock[22]", &self.rlock(22usize))
                .field("rlock[23]", &self.rlock(23usize))
                .field("rlock[24]", &self.rlock(24usize))
                .field("rlock[25]", &self.rlock(25usize))
                .field("rlock[26]", &self.rlock(26usize))
                .field("rlock[27]", &self.rlock(27usize))
                .field("rlock[28]", &self.rlock(28usize))
                .field("rlock[29]", &self.rlock(29usize))
                .field("rlock[30]", &self.rlock(30usize))
                .field("rlock[31]", &self.rlock(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for RiscRcfglockr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "RiscRcfglockr {{ rlock[0]: {=bool:?}, rlock[1]: {=bool:?}, rlock[2]: {=bool:?}, rlock[3]: {=bool:?}, rlock[4]: {=bool:?}, rlock[5]: {=bool:?}, rlock[6]: {=bool:?}, rlock[7]: {=bool:?}, rlock[8]: {=bool:?}, rlock[9]: {=bool:?}, rlock[10]: {=bool:?}, rlock[11]: {=bool:?}, rlock[12]: {=bool:?}, rlock[13]: {=bool:?}, rlock[14]: {=bool:?}, rlock[15]: {=bool:?}, rlock[16]: {=bool:?}, rlock[17]: {=bool:?}, rlock[18]: {=bool:?}, rlock[19]: {=bool:?}, rlock[20]: {=bool:?}, rlock[21]: {=bool:?}, rlock[22]: {=bool:?}, rlock[23]: {=bool:?}, rlock[24]: {=bool:?}, rlock[25]: {=bool:?}, rlock[26]: {=bool:?}, rlock[27]: {=bool:?}, rlock[28]: {=bool:?}, rlock[29]: {=bool:?}, rlock[30]: {=bool:?}, rlock[31]: {=bool:?} }}",
                self.rlock(0usize),
                self.rlock(1usize),
                self.rlock(2usize),
                self.rlock(3usize),
                self.rlock(4usize),
                self.rlock(5usize),
                self.rlock(6usize),
                self.rlock(7usize),
                self.rlock(8usize),
                self.rlock(9usize),
                self.rlock(10usize),
                self.rlock(11usize),
                self.rlock(12usize),
                self.rlock(13usize),
                self.rlock(14usize),
                self.rlock(15usize),
                self.rlock(16usize),
                self.rlock(17usize),
                self.rlock(18usize),
                self.rlock(19usize),
                self.rlock(20usize),
                self.rlock(21usize),
                self.rlock(22usize),
                self.rlock(23usize),
                self.rlock(24usize),
                self.rlock(25usize),
                self.rlock(26usize),
                self.rlock(27usize),
                self.rlock(28usize),
                self.rlock(29usize),
                self.rlock(30usize),
                self.rlock(31usize)
            )
        }
    }
    #[doc = "RIFSC RISC slave security configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RiscSeccfgr(pub u32);
    impl RiscSeccfgr {
        #[doc = "Secure-only access for peripheral {n + 32 * x}."]
        #[must_use]
        #[inline(always)]
        pub const fn sec(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Secure-only access for peripheral {n + 32 * x}."]
        #[inline(always)]
        pub const fn set_sec(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for RiscSeccfgr {
        #[inline(always)]
        fn default() -> RiscSeccfgr {
            RiscSeccfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for RiscSeccfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("RiscSeccfgr")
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
    impl defmt::Format for RiscSeccfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "RiscSeccfgr {{ sec[0]: {=bool:?}, sec[1]: {=bool:?}, sec[2]: {=bool:?}, sec[3]: {=bool:?}, sec[4]: {=bool:?}, sec[5]: {=bool:?}, sec[6]: {=bool:?}, sec[7]: {=bool:?}, sec[8]: {=bool:?}, sec[9]: {=bool:?}, sec[10]: {=bool:?}, sec[11]: {=bool:?}, sec[12]: {=bool:?}, sec[13]: {=bool:?}, sec[14]: {=bool:?}, sec[15]: {=bool:?}, sec[16]: {=bool:?}, sec[17]: {=bool:?}, sec[18]: {=bool:?}, sec[19]: {=bool:?}, sec[20]: {=bool:?}, sec[21]: {=bool:?}, sec[22]: {=bool:?}, sec[23]: {=bool:?}, sec[24]: {=bool:?}, sec[25]: {=bool:?}, sec[26]: {=bool:?}, sec[27]: {=bool:?}, sec[28]: {=bool:?}, sec[29]: {=bool:?}, sec[30]: {=bool:?}, sec[31]: {=bool:?} }}",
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
}
