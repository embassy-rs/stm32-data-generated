#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "General-purpose I/Os"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Gpio {
    ptr: *mut u8,
}
unsafe impl Send for Gpio {}
unsafe impl Sync for Gpio {}
impl Gpio {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "GPIO port mode register"]
    #[inline(always)]
    pub const fn moder(self) -> crate::common::Reg<regs::Moder, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "GPIO port output type register"]
    #[inline(always)]
    pub const fn otyper(self) -> crate::common::Reg<regs::Otyper, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "GPIO port output speed register"]
    #[inline(always)]
    pub const fn ospeedr(self) -> crate::common::Reg<regs::Ospeedr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "GPIO port pull-up/pull-down register"]
    #[inline(always)]
    pub const fn pupdr(self) -> crate::common::Reg<regs::Pupdr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "GPIO port input data register"]
    #[inline(always)]
    pub const fn idr(self) -> crate::common::Reg<regs::Idr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "GPIO port output data register"]
    #[inline(always)]
    pub const fn odr(self) -> crate::common::Reg<regs::Odr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "GPIO port bit set/reset register"]
    #[inline(always)]
    pub const fn bsrr(self) -> crate::common::Reg<regs::Bsrr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "GPIO port configuration lock register"]
    #[inline(always)]
    pub const fn lckr(self) -> crate::common::Reg<regs::Lckr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "GPIO alternate function registers. The register described in the datasheet as AFRL is index 0 in this array, and AFRH is index 1. Note that when operating on AFRH, you need to subtract 8 from any operations on the field array it contains -- the alternate function for pin 9 is at index 1, for instance."]
    #[inline(always)]
    pub const fn afr(self, n: usize) -> crate::common::Reg<regs::Afr, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize + n * 4usize) as _) }
    }
    #[doc = "GPIO port bit reset register (not available on STM32F2, F4, F7, H742/743/745/747/750/753/755/757, H72x/73x, H7A3/7B3/7B0 and L1 Cat.1/2/3)"]
    #[inline(always)]
    pub const fn brr(self) -> crate::common::Reg<regs::Brr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "GPIO high-speed low-voltage register (only on STM32U5, U3, H5 and WBA6 ports D/E/G)"]
    #[inline(always)]
    pub const fn hslvr(self) -> crate::common::Reg<regs::Hslvr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "GPIO secure configuration register (only on STM32L5, U5, U3, H5 except H503, WBA, N6, G5 and MP1 GPIOZ)"]
    #[inline(always)]
    pub const fn seccfgr(self) -> crate::common::Reg<regs::Seccfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "GPIO privileged configuration register (only on STM32N6)"]
    #[inline(always)]
    pub const fn privcfgr(self) -> crate::common::Reg<regs::Privcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "GPIO resource configuration lock register (only on STM32N6)"]
    #[inline(always)]
    pub const fn rcfglockr(self) -> crate::common::Reg<regs::Rcfglockr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "GPIO delay registers (only on STM32N6). Index 0 is DELAYRL (pins 0-7), index 1 is DELAYRH (pins 8-15)."]
    #[inline(always)]
    pub const fn delayr(self, n: usize) -> crate::common::Reg<regs::Delayr, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize + n * 4usize) as _) }
    }
    #[doc = "GPIO advanced configuration registers (only on STM32N6). Index 0 is ADVCFGRL (pins 0-7), index 1 is ADVCFGRH (pins 8-15)."]
    #[inline(always)]
    pub const fn advcfgr(self, n: usize) -> crate::common::Reg<regs::Advcfgr, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize + n * 4usize) as _) }
    }
}
pub mod regs {
    #[doc = "GPIO advanced configuration register (only on STM32N6). Contains 8 groups of fields, for pins 0-7 (ADVCFGRL) or pins 8-15 (ADVCFGRH)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Advcfgr(pub u32);
    impl Advcfgr {
        #[doc = "Delay path selection: 0 = delay in the output path, 1 = delay in the input path"]
        #[must_use]
        #[inline(always)]
        pub const fn dlypath(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Delay path selection: 0 = delay in the output path, 1 = delay in the input path"]
        #[inline(always)]
        pub const fn set_dlypath(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Input/output data double edge selection"]
        #[must_use]
        #[inline(always)]
        pub const fn de(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 1usize + n * 4usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Input/output data double edge selection"]
        #[inline(always)]
        pub const fn set_de(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 1usize + n * 4usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Clock inversion selection: 0 = retime on rising edge, 1 = retime on falling edge"]
        #[must_use]
        #[inline(always)]
        pub const fn invclk(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 2usize + n * 4usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clock inversion selection: 0 = retime on rising edge, 1 = retime on falling edge"]
        #[inline(always)]
        pub const fn set_invclk(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 2usize + n * 4usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Data retiming enable"]
        #[must_use]
        #[inline(always)]
        pub const fn ret(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 3usize + n * 4usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Data retiming enable"]
        #[inline(always)]
        pub const fn set_ret(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 3usize + n * 4usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Advcfgr {
        #[inline(always)]
        fn default() -> Advcfgr {
            Advcfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Advcfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Advcfgr")
                .field("dlypath[0]", &self.dlypath(0usize))
                .field("dlypath[1]", &self.dlypath(1usize))
                .field("dlypath[2]", &self.dlypath(2usize))
                .field("dlypath[3]", &self.dlypath(3usize))
                .field("dlypath[4]", &self.dlypath(4usize))
                .field("dlypath[5]", &self.dlypath(5usize))
                .field("dlypath[6]", &self.dlypath(6usize))
                .field("dlypath[7]", &self.dlypath(7usize))
                .field("de[0]", &self.de(0usize))
                .field("de[1]", &self.de(1usize))
                .field("de[2]", &self.de(2usize))
                .field("de[3]", &self.de(3usize))
                .field("de[4]", &self.de(4usize))
                .field("de[5]", &self.de(5usize))
                .field("de[6]", &self.de(6usize))
                .field("de[7]", &self.de(7usize))
                .field("invclk[0]", &self.invclk(0usize))
                .field("invclk[1]", &self.invclk(1usize))
                .field("invclk[2]", &self.invclk(2usize))
                .field("invclk[3]", &self.invclk(3usize))
                .field("invclk[4]", &self.invclk(4usize))
                .field("invclk[5]", &self.invclk(5usize))
                .field("invclk[6]", &self.invclk(6usize))
                .field("invclk[7]", &self.invclk(7usize))
                .field("ret[0]", &self.ret(0usize))
                .field("ret[1]", &self.ret(1usize))
                .field("ret[2]", &self.ret(2usize))
                .field("ret[3]", &self.ret(3usize))
                .field("ret[4]", &self.ret(4usize))
                .field("ret[5]", &self.ret(5usize))
                .field("ret[6]", &self.ret(6usize))
                .field("ret[7]", &self.ret(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Advcfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Advcfgr {{ dlypath[0]: {=bool:?}, dlypath[1]: {=bool:?}, dlypath[2]: {=bool:?}, dlypath[3]: {=bool:?}, dlypath[4]: {=bool:?}, dlypath[5]: {=bool:?}, dlypath[6]: {=bool:?}, dlypath[7]: {=bool:?}, de[0]: {=bool:?}, de[1]: {=bool:?}, de[2]: {=bool:?}, de[3]: {=bool:?}, de[4]: {=bool:?}, de[5]: {=bool:?}, de[6]: {=bool:?}, de[7]: {=bool:?}, invclk[0]: {=bool:?}, invclk[1]: {=bool:?}, invclk[2]: {=bool:?}, invclk[3]: {=bool:?}, invclk[4]: {=bool:?}, invclk[5]: {=bool:?}, invclk[6]: {=bool:?}, invclk[7]: {=bool:?}, ret[0]: {=bool:?}, ret[1]: {=bool:?}, ret[2]: {=bool:?}, ret[3]: {=bool:?}, ret[4]: {=bool:?}, ret[5]: {=bool:?}, ret[6]: {=bool:?}, ret[7]: {=bool:?} }}",
                self.dlypath(0usize),
                self.dlypath(1usize),
                self.dlypath(2usize),
                self.dlypath(3usize),
                self.dlypath(4usize),
                self.dlypath(5usize),
                self.dlypath(6usize),
                self.dlypath(7usize),
                self.de(0usize),
                self.de(1usize),
                self.de(2usize),
                self.de(3usize),
                self.de(4usize),
                self.de(5usize),
                self.de(6usize),
                self.de(7usize),
                self.invclk(0usize),
                self.invclk(1usize),
                self.invclk(2usize),
                self.invclk(3usize),
                self.invclk(4usize),
                self.invclk(5usize),
                self.invclk(6usize),
                self.invclk(7usize),
                self.ret(0usize),
                self.ret(1usize),
                self.ret(2usize),
                self.ret(3usize),
                self.ret(4usize),
                self.ret(5usize),
                self.ret(6usize),
                self.ret(7usize)
            )
        }
    }
    #[doc = "GPIO alternate function register. This contains an array of 8 fields, which correspond to pins 0-7 of the port (for AFRL) or pins 8-15 of the port (for AFRH)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Afr(pub u32);
    impl Afr {
        #[doc = "Alternate function selection for one of the pins controlled by this register (0-7)."]
        #[must_use]
        #[inline(always)]
        pub const fn afr(&self, n: usize) -> u8 {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            let val = (self.0 >> offs) & 0x0f;
            val as u8
        }
        #[doc = "Alternate function selection for one of the pins controlled by this register (0-7)."]
        #[inline(always)]
        pub const fn set_afr(&mut self, n: usize, val: u8) {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            self.0 = (self.0 & !(0x0f << offs)) | (((val as u32) & 0x0f) << offs);
        }
    }
    impl Default for Afr {
        #[inline(always)]
        fn default() -> Afr {
            Afr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Afr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Afr")
                .field("afr[0]", &self.afr(0usize))
                .field("afr[1]", &self.afr(1usize))
                .field("afr[2]", &self.afr(2usize))
                .field("afr[3]", &self.afr(3usize))
                .field("afr[4]", &self.afr(4usize))
                .field("afr[5]", &self.afr(5usize))
                .field("afr[6]", &self.afr(6usize))
                .field("afr[7]", &self.afr(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Afr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Afr {{ afr[0]: {=u8:?}, afr[1]: {=u8:?}, afr[2]: {=u8:?}, afr[3]: {=u8:?}, afr[4]: {=u8:?}, afr[5]: {=u8:?}, afr[6]: {=u8:?}, afr[7]: {=u8:?} }}",
                self.afr(0usize),
                self.afr(1usize),
                self.afr(2usize),
                self.afr(3usize),
                self.afr(4usize),
                self.afr(5usize),
                self.afr(6usize),
                self.afr(7usize)
            )
        }
    }
    #[doc = "GPIO port bit reset register (not available on STM32F2, F4, F7, H742/743/745/747/750/753/755/757, H72x/73x, H7A3/7B3/7B0 and L1 Cat.1/2/3)"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Brr(pub u32);
    impl Brr {
        #[doc = "Port x reset bit y (y= 0..15)"]
        #[must_use]
        #[inline(always)]
        pub const fn br(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Port x reset bit y (y= 0..15)"]
        #[inline(always)]
        pub const fn set_br(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Brr {
        #[inline(always)]
        fn default() -> Brr {
            Brr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Brr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Brr")
                .field("br[0]", &self.br(0usize))
                .field("br[1]", &self.br(1usize))
                .field("br[2]", &self.br(2usize))
                .field("br[3]", &self.br(3usize))
                .field("br[4]", &self.br(4usize))
                .field("br[5]", &self.br(5usize))
                .field("br[6]", &self.br(6usize))
                .field("br[7]", &self.br(7usize))
                .field("br[8]", &self.br(8usize))
                .field("br[9]", &self.br(9usize))
                .field("br[10]", &self.br(10usize))
                .field("br[11]", &self.br(11usize))
                .field("br[12]", &self.br(12usize))
                .field("br[13]", &self.br(13usize))
                .field("br[14]", &self.br(14usize))
                .field("br[15]", &self.br(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Brr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Brr {{ br[0]: {=bool:?}, br[1]: {=bool:?}, br[2]: {=bool:?}, br[3]: {=bool:?}, br[4]: {=bool:?}, br[5]: {=bool:?}, br[6]: {=bool:?}, br[7]: {=bool:?}, br[8]: {=bool:?}, br[9]: {=bool:?}, br[10]: {=bool:?}, br[11]: {=bool:?}, br[12]: {=bool:?}, br[13]: {=bool:?}, br[14]: {=bool:?}, br[15]: {=bool:?} }}",
                self.br(0usize),
                self.br(1usize),
                self.br(2usize),
                self.br(3usize),
                self.br(4usize),
                self.br(5usize),
                self.br(6usize),
                self.br(7usize),
                self.br(8usize),
                self.br(9usize),
                self.br(10usize),
                self.br(11usize),
                self.br(12usize),
                self.br(13usize),
                self.br(14usize),
                self.br(15usize)
            )
        }
    }
    #[doc = "GPIO port bit set/reset register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bsrr(pub u32);
    impl Bsrr {
        #[doc = "Port x set bit y (y= 0..15)"]
        #[must_use]
        #[inline(always)]
        pub const fn bs(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Port x set bit y (y= 0..15)"]
        #[inline(always)]
        pub const fn set_bs(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Port x reset bit y (y= 0..15)"]
        #[must_use]
        #[inline(always)]
        pub const fn br(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Port x reset bit y (y= 0..15)"]
        #[inline(always)]
        pub const fn set_br(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Bsrr {
        #[inline(always)]
        fn default() -> Bsrr {
            Bsrr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bsrr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bsrr")
                .field("bs[0]", &self.bs(0usize))
                .field("bs[1]", &self.bs(1usize))
                .field("bs[2]", &self.bs(2usize))
                .field("bs[3]", &self.bs(3usize))
                .field("bs[4]", &self.bs(4usize))
                .field("bs[5]", &self.bs(5usize))
                .field("bs[6]", &self.bs(6usize))
                .field("bs[7]", &self.bs(7usize))
                .field("bs[8]", &self.bs(8usize))
                .field("bs[9]", &self.bs(9usize))
                .field("bs[10]", &self.bs(10usize))
                .field("bs[11]", &self.bs(11usize))
                .field("bs[12]", &self.bs(12usize))
                .field("bs[13]", &self.bs(13usize))
                .field("bs[14]", &self.bs(14usize))
                .field("bs[15]", &self.bs(15usize))
                .field("br[0]", &self.br(0usize))
                .field("br[1]", &self.br(1usize))
                .field("br[2]", &self.br(2usize))
                .field("br[3]", &self.br(3usize))
                .field("br[4]", &self.br(4usize))
                .field("br[5]", &self.br(5usize))
                .field("br[6]", &self.br(6usize))
                .field("br[7]", &self.br(7usize))
                .field("br[8]", &self.br(8usize))
                .field("br[9]", &self.br(9usize))
                .field("br[10]", &self.br(10usize))
                .field("br[11]", &self.br(11usize))
                .field("br[12]", &self.br(12usize))
                .field("br[13]", &self.br(13usize))
                .field("br[14]", &self.br(14usize))
                .field("br[15]", &self.br(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bsrr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bsrr {{ bs[0]: {=bool:?}, bs[1]: {=bool:?}, bs[2]: {=bool:?}, bs[3]: {=bool:?}, bs[4]: {=bool:?}, bs[5]: {=bool:?}, bs[6]: {=bool:?}, bs[7]: {=bool:?}, bs[8]: {=bool:?}, bs[9]: {=bool:?}, bs[10]: {=bool:?}, bs[11]: {=bool:?}, bs[12]: {=bool:?}, bs[13]: {=bool:?}, bs[14]: {=bool:?}, bs[15]: {=bool:?}, br[0]: {=bool:?}, br[1]: {=bool:?}, br[2]: {=bool:?}, br[3]: {=bool:?}, br[4]: {=bool:?}, br[5]: {=bool:?}, br[6]: {=bool:?}, br[7]: {=bool:?}, br[8]: {=bool:?}, br[9]: {=bool:?}, br[10]: {=bool:?}, br[11]: {=bool:?}, br[12]: {=bool:?}, br[13]: {=bool:?}, br[14]: {=bool:?}, br[15]: {=bool:?} }}",
                self.bs(0usize),
                self.bs(1usize),
                self.bs(2usize),
                self.bs(3usize),
                self.bs(4usize),
                self.bs(5usize),
                self.bs(6usize),
                self.bs(7usize),
                self.bs(8usize),
                self.bs(9usize),
                self.bs(10usize),
                self.bs(11usize),
                self.bs(12usize),
                self.bs(13usize),
                self.bs(14usize),
                self.bs(15usize),
                self.br(0usize),
                self.br(1usize),
                self.br(2usize),
                self.br(3usize),
                self.br(4usize),
                self.br(5usize),
                self.br(6usize),
                self.br(7usize),
                self.br(8usize),
                self.br(9usize),
                self.br(10usize),
                self.br(11usize),
                self.br(12usize),
                self.br(13usize),
                self.br(14usize),
                self.br(15usize)
            )
        }
    }
    #[doc = "GPIO delay register (only on STM32N6). Contains 8 fields, for pins 0-7 (DELAYRL) or pins 8-15 (DELAYRH)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Delayr(pub u32);
    impl Delayr {
        #[doc = "Delay setup: 0 = no delay, 1 = 0.3 ns, n (2..13) = n * 0.25 ns, 14-15 = 3.25 ns"]
        #[must_use]
        #[inline(always)]
        pub const fn dly(&self, n: usize) -> u8 {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            let val = (self.0 >> offs) & 0x0f;
            val as u8
        }
        #[doc = "Delay setup: 0 = no delay, 1 = 0.3 ns, n (2..13) = n * 0.25 ns, 14-15 = 3.25 ns"]
        #[inline(always)]
        pub const fn set_dly(&mut self, n: usize, val: u8) {
            assert!(n < 8usize);
            let offs = 0usize + n * 4usize;
            self.0 = (self.0 & !(0x0f << offs)) | (((val as u32) & 0x0f) << offs);
        }
    }
    impl Default for Delayr {
        #[inline(always)]
        fn default() -> Delayr {
            Delayr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Delayr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Delayr")
                .field("dly[0]", &self.dly(0usize))
                .field("dly[1]", &self.dly(1usize))
                .field("dly[2]", &self.dly(2usize))
                .field("dly[3]", &self.dly(3usize))
                .field("dly[4]", &self.dly(4usize))
                .field("dly[5]", &self.dly(5usize))
                .field("dly[6]", &self.dly(6usize))
                .field("dly[7]", &self.dly(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Delayr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Delayr {{ dly[0]: {=u8:?}, dly[1]: {=u8:?}, dly[2]: {=u8:?}, dly[3]: {=u8:?}, dly[4]: {=u8:?}, dly[5]: {=u8:?}, dly[6]: {=u8:?}, dly[7]: {=u8:?} }}",
                self.dly(0usize),
                self.dly(1usize),
                self.dly(2usize),
                self.dly(3usize),
                self.dly(4usize),
                self.dly(5usize),
                self.dly(6usize),
                self.dly(7usize)
            )
        }
    }
    #[doc = "GPIO high-speed low-voltage register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hslvr(pub u32);
    impl Hslvr {
        #[doc = "Port x high-speed low-voltage configuration (y = 0..15)"]
        #[must_use]
        #[inline(always)]
        pub const fn hslv(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Port x high-speed low-voltage configuration (y = 0..15)"]
        #[inline(always)]
        pub const fn set_hslv(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Hslvr {
        #[inline(always)]
        fn default() -> Hslvr {
            Hslvr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hslvr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hslvr")
                .field("hslv[0]", &self.hslv(0usize))
                .field("hslv[1]", &self.hslv(1usize))
                .field("hslv[2]", &self.hslv(2usize))
                .field("hslv[3]", &self.hslv(3usize))
                .field("hslv[4]", &self.hslv(4usize))
                .field("hslv[5]", &self.hslv(5usize))
                .field("hslv[6]", &self.hslv(6usize))
                .field("hslv[7]", &self.hslv(7usize))
                .field("hslv[8]", &self.hslv(8usize))
                .field("hslv[9]", &self.hslv(9usize))
                .field("hslv[10]", &self.hslv(10usize))
                .field("hslv[11]", &self.hslv(11usize))
                .field("hslv[12]", &self.hslv(12usize))
                .field("hslv[13]", &self.hslv(13usize))
                .field("hslv[14]", &self.hslv(14usize))
                .field("hslv[15]", &self.hslv(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hslvr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hslvr {{ hslv[0]: {=bool:?}, hslv[1]: {=bool:?}, hslv[2]: {=bool:?}, hslv[3]: {=bool:?}, hslv[4]: {=bool:?}, hslv[5]: {=bool:?}, hslv[6]: {=bool:?}, hslv[7]: {=bool:?}, hslv[8]: {=bool:?}, hslv[9]: {=bool:?}, hslv[10]: {=bool:?}, hslv[11]: {=bool:?}, hslv[12]: {=bool:?}, hslv[13]: {=bool:?}, hslv[14]: {=bool:?}, hslv[15]: {=bool:?} }}",
                self.hslv(0usize),
                self.hslv(1usize),
                self.hslv(2usize),
                self.hslv(3usize),
                self.hslv(4usize),
                self.hslv(5usize),
                self.hslv(6usize),
                self.hslv(7usize),
                self.hslv(8usize),
                self.hslv(9usize),
                self.hslv(10usize),
                self.hslv(11usize),
                self.hslv(12usize),
                self.hslv(13usize),
                self.hslv(14usize),
                self.hslv(15usize)
            )
        }
    }
    #[doc = "GPIO port input data register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Idr(pub u32);
    impl Idr {
        #[doc = "Port input data (y = 0..15)"]
        #[must_use]
        #[inline(always)]
        pub const fn idr(&self, n: usize) -> super::vals::Idr {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Idr::from_bits(val as u8)
        }
        #[doc = "Port input data (y = 0..15)"]
        #[inline(always)]
        pub const fn set_idr(&mut self, n: usize, val: super::vals::Idr) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
    }
    impl Default for Idr {
        #[inline(always)]
        fn default() -> Idr {
            Idr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Idr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Idr")
                .field("idr[0]", &self.idr(0usize))
                .field("idr[1]", &self.idr(1usize))
                .field("idr[2]", &self.idr(2usize))
                .field("idr[3]", &self.idr(3usize))
                .field("idr[4]", &self.idr(4usize))
                .field("idr[5]", &self.idr(5usize))
                .field("idr[6]", &self.idr(6usize))
                .field("idr[7]", &self.idr(7usize))
                .field("idr[8]", &self.idr(8usize))
                .field("idr[9]", &self.idr(9usize))
                .field("idr[10]", &self.idr(10usize))
                .field("idr[11]", &self.idr(11usize))
                .field("idr[12]", &self.idr(12usize))
                .field("idr[13]", &self.idr(13usize))
                .field("idr[14]", &self.idr(14usize))
                .field("idr[15]", &self.idr(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Idr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Idr {{ idr[0]: {:?}, idr[1]: {:?}, idr[2]: {:?}, idr[3]: {:?}, idr[4]: {:?}, idr[5]: {:?}, idr[6]: {:?}, idr[7]: {:?}, idr[8]: {:?}, idr[9]: {:?}, idr[10]: {:?}, idr[11]: {:?}, idr[12]: {:?}, idr[13]: {:?}, idr[14]: {:?}, idr[15]: {:?} }}",
                self.idr(0usize),
                self.idr(1usize),
                self.idr(2usize),
                self.idr(3usize),
                self.idr(4usize),
                self.idr(5usize),
                self.idr(6usize),
                self.idr(7usize),
                self.idr(8usize),
                self.idr(9usize),
                self.idr(10usize),
                self.idr(11usize),
                self.idr(12usize),
                self.idr(13usize),
                self.idr(14usize),
                self.idr(15usize)
            )
        }
    }
    #[doc = "GPIO port configuration lock register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lckr(pub u32);
    impl Lckr {
        #[doc = "Port configuration locked"]
        #[must_use]
        #[inline(always)]
        pub const fn lck(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Port configuration locked"]
        #[inline(always)]
        pub const fn set_lck(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Port configuration lock key active"]
        #[must_use]
        #[inline(always)]
        pub const fn lckk(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Port configuration lock key active"]
        #[inline(always)]
        pub const fn set_lckk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Lckr {
        #[inline(always)]
        fn default() -> Lckr {
            Lckr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Lckr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lckr")
                .field("lck[0]", &self.lck(0usize))
                .field("lck[1]", &self.lck(1usize))
                .field("lck[2]", &self.lck(2usize))
                .field("lck[3]", &self.lck(3usize))
                .field("lck[4]", &self.lck(4usize))
                .field("lck[5]", &self.lck(5usize))
                .field("lck[6]", &self.lck(6usize))
                .field("lck[7]", &self.lck(7usize))
                .field("lck[8]", &self.lck(8usize))
                .field("lck[9]", &self.lck(9usize))
                .field("lck[10]", &self.lck(10usize))
                .field("lck[11]", &self.lck(11usize))
                .field("lck[12]", &self.lck(12usize))
                .field("lck[13]", &self.lck(13usize))
                .field("lck[14]", &self.lck(14usize))
                .field("lck[15]", &self.lck(15usize))
                .field("lckk", &self.lckk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lckr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Lckr {{ lck[0]: {=bool:?}, lck[1]: {=bool:?}, lck[2]: {=bool:?}, lck[3]: {=bool:?}, lck[4]: {=bool:?}, lck[5]: {=bool:?}, lck[6]: {=bool:?}, lck[7]: {=bool:?}, lck[8]: {=bool:?}, lck[9]: {=bool:?}, lck[10]: {=bool:?}, lck[11]: {=bool:?}, lck[12]: {=bool:?}, lck[13]: {=bool:?}, lck[14]: {=bool:?}, lck[15]: {=bool:?}, lckk: {=bool:?} }}",
                self.lck(0usize),
                self.lck(1usize),
                self.lck(2usize),
                self.lck(3usize),
                self.lck(4usize),
                self.lck(5usize),
                self.lck(6usize),
                self.lck(7usize),
                self.lck(8usize),
                self.lck(9usize),
                self.lck(10usize),
                self.lck(11usize),
                self.lck(12usize),
                self.lck(13usize),
                self.lck(14usize),
                self.lck(15usize),
                self.lckk()
            )
        }
    }
    #[doc = "GPIO port mode register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Moder(pub u32);
    impl Moder {
        #[doc = "Port x configuration bits (y = 0..15)"]
        #[must_use]
        #[inline(always)]
        pub const fn moder(&self, n: usize) -> super::vals::Moder {
            assert!(n < 16usize);
            let offs = 0usize + n * 2usize;
            let val = (self.0 >> offs) & 0x03;
            super::vals::Moder::from_bits(val as u8)
        }
        #[doc = "Port x configuration bits (y = 0..15)"]
        #[inline(always)]
        pub const fn set_moder(&mut self, n: usize, val: super::vals::Moder) {
            assert!(n < 16usize);
            let offs = 0usize + n * 2usize;
            self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
        }
    }
    impl Default for Moder {
        #[inline(always)]
        fn default() -> Moder {
            Moder(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Moder {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Moder")
                .field("moder[0]", &self.moder(0usize))
                .field("moder[1]", &self.moder(1usize))
                .field("moder[2]", &self.moder(2usize))
                .field("moder[3]", &self.moder(3usize))
                .field("moder[4]", &self.moder(4usize))
                .field("moder[5]", &self.moder(5usize))
                .field("moder[6]", &self.moder(6usize))
                .field("moder[7]", &self.moder(7usize))
                .field("moder[8]", &self.moder(8usize))
                .field("moder[9]", &self.moder(9usize))
                .field("moder[10]", &self.moder(10usize))
                .field("moder[11]", &self.moder(11usize))
                .field("moder[12]", &self.moder(12usize))
                .field("moder[13]", &self.moder(13usize))
                .field("moder[14]", &self.moder(14usize))
                .field("moder[15]", &self.moder(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Moder {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Moder {{ moder[0]: {:?}, moder[1]: {:?}, moder[2]: {:?}, moder[3]: {:?}, moder[4]: {:?}, moder[5]: {:?}, moder[6]: {:?}, moder[7]: {:?}, moder[8]: {:?}, moder[9]: {:?}, moder[10]: {:?}, moder[11]: {:?}, moder[12]: {:?}, moder[13]: {:?}, moder[14]: {:?}, moder[15]: {:?} }}",
                self.moder(0usize),
                self.moder(1usize),
                self.moder(2usize),
                self.moder(3usize),
                self.moder(4usize),
                self.moder(5usize),
                self.moder(6usize),
                self.moder(7usize),
                self.moder(8usize),
                self.moder(9usize),
                self.moder(10usize),
                self.moder(11usize),
                self.moder(12usize),
                self.moder(13usize),
                self.moder(14usize),
                self.moder(15usize)
            )
        }
    }
    #[doc = "GPIO port output data register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Odr(pub u32);
    impl Odr {
        #[doc = "Port output data (y = 0..15)"]
        #[must_use]
        #[inline(always)]
        pub const fn odr(&self, n: usize) -> super::vals::Odr {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Odr::from_bits(val as u8)
        }
        #[doc = "Port output data (y = 0..15)"]
        #[inline(always)]
        pub const fn set_odr(&mut self, n: usize, val: super::vals::Odr) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
    }
    impl Default for Odr {
        #[inline(always)]
        fn default() -> Odr {
            Odr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Odr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Odr")
                .field("odr[0]", &self.odr(0usize))
                .field("odr[1]", &self.odr(1usize))
                .field("odr[2]", &self.odr(2usize))
                .field("odr[3]", &self.odr(3usize))
                .field("odr[4]", &self.odr(4usize))
                .field("odr[5]", &self.odr(5usize))
                .field("odr[6]", &self.odr(6usize))
                .field("odr[7]", &self.odr(7usize))
                .field("odr[8]", &self.odr(8usize))
                .field("odr[9]", &self.odr(9usize))
                .field("odr[10]", &self.odr(10usize))
                .field("odr[11]", &self.odr(11usize))
                .field("odr[12]", &self.odr(12usize))
                .field("odr[13]", &self.odr(13usize))
                .field("odr[14]", &self.odr(14usize))
                .field("odr[15]", &self.odr(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Odr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Odr {{ odr[0]: {:?}, odr[1]: {:?}, odr[2]: {:?}, odr[3]: {:?}, odr[4]: {:?}, odr[5]: {:?}, odr[6]: {:?}, odr[7]: {:?}, odr[8]: {:?}, odr[9]: {:?}, odr[10]: {:?}, odr[11]: {:?}, odr[12]: {:?}, odr[13]: {:?}, odr[14]: {:?}, odr[15]: {:?} }}",
                self.odr(0usize),
                self.odr(1usize),
                self.odr(2usize),
                self.odr(3usize),
                self.odr(4usize),
                self.odr(5usize),
                self.odr(6usize),
                self.odr(7usize),
                self.odr(8usize),
                self.odr(9usize),
                self.odr(10usize),
                self.odr(11usize),
                self.odr(12usize),
                self.odr(13usize),
                self.odr(14usize),
                self.odr(15usize)
            )
        }
    }
    #[doc = "GPIO port output speed register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ospeedr(pub u32);
    impl Ospeedr {
        #[doc = "Port x configuration bits (y = 0..15)"]
        #[must_use]
        #[inline(always)]
        pub const fn ospeedr(&self, n: usize) -> super::vals::Ospeedr {
            assert!(n < 16usize);
            let offs = 0usize + n * 2usize;
            let val = (self.0 >> offs) & 0x03;
            super::vals::Ospeedr::from_bits(val as u8)
        }
        #[doc = "Port x configuration bits (y = 0..15)"]
        #[inline(always)]
        pub const fn set_ospeedr(&mut self, n: usize, val: super::vals::Ospeedr) {
            assert!(n < 16usize);
            let offs = 0usize + n * 2usize;
            self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
        }
    }
    impl Default for Ospeedr {
        #[inline(always)]
        fn default() -> Ospeedr {
            Ospeedr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ospeedr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ospeedr")
                .field("ospeedr[0]", &self.ospeedr(0usize))
                .field("ospeedr[1]", &self.ospeedr(1usize))
                .field("ospeedr[2]", &self.ospeedr(2usize))
                .field("ospeedr[3]", &self.ospeedr(3usize))
                .field("ospeedr[4]", &self.ospeedr(4usize))
                .field("ospeedr[5]", &self.ospeedr(5usize))
                .field("ospeedr[6]", &self.ospeedr(6usize))
                .field("ospeedr[7]", &self.ospeedr(7usize))
                .field("ospeedr[8]", &self.ospeedr(8usize))
                .field("ospeedr[9]", &self.ospeedr(9usize))
                .field("ospeedr[10]", &self.ospeedr(10usize))
                .field("ospeedr[11]", &self.ospeedr(11usize))
                .field("ospeedr[12]", &self.ospeedr(12usize))
                .field("ospeedr[13]", &self.ospeedr(13usize))
                .field("ospeedr[14]", &self.ospeedr(14usize))
                .field("ospeedr[15]", &self.ospeedr(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ospeedr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ospeedr {{ ospeedr[0]: {:?}, ospeedr[1]: {:?}, ospeedr[2]: {:?}, ospeedr[3]: {:?}, ospeedr[4]: {:?}, ospeedr[5]: {:?}, ospeedr[6]: {:?}, ospeedr[7]: {:?}, ospeedr[8]: {:?}, ospeedr[9]: {:?}, ospeedr[10]: {:?}, ospeedr[11]: {:?}, ospeedr[12]: {:?}, ospeedr[13]: {:?}, ospeedr[14]: {:?}, ospeedr[15]: {:?} }}",
                self.ospeedr(0usize),
                self.ospeedr(1usize),
                self.ospeedr(2usize),
                self.ospeedr(3usize),
                self.ospeedr(4usize),
                self.ospeedr(5usize),
                self.ospeedr(6usize),
                self.ospeedr(7usize),
                self.ospeedr(8usize),
                self.ospeedr(9usize),
                self.ospeedr(10usize),
                self.ospeedr(11usize),
                self.ospeedr(12usize),
                self.ospeedr(13usize),
                self.ospeedr(14usize),
                self.ospeedr(15usize)
            )
        }
    }
    #[doc = "GPIO port output type register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Otyper(pub u32);
    impl Otyper {
        #[doc = "Port x configuration bits (y = 0..15)"]
        #[must_use]
        #[inline(always)]
        pub const fn ot(&self, n: usize) -> super::vals::Ot {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Ot::from_bits(val as u8)
        }
        #[doc = "Port x configuration bits (y = 0..15)"]
        #[inline(always)]
        pub const fn set_ot(&mut self, n: usize, val: super::vals::Ot) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
    }
    impl Default for Otyper {
        #[inline(always)]
        fn default() -> Otyper {
            Otyper(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Otyper {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Otyper")
                .field("ot[0]", &self.ot(0usize))
                .field("ot[1]", &self.ot(1usize))
                .field("ot[2]", &self.ot(2usize))
                .field("ot[3]", &self.ot(3usize))
                .field("ot[4]", &self.ot(4usize))
                .field("ot[5]", &self.ot(5usize))
                .field("ot[6]", &self.ot(6usize))
                .field("ot[7]", &self.ot(7usize))
                .field("ot[8]", &self.ot(8usize))
                .field("ot[9]", &self.ot(9usize))
                .field("ot[10]", &self.ot(10usize))
                .field("ot[11]", &self.ot(11usize))
                .field("ot[12]", &self.ot(12usize))
                .field("ot[13]", &self.ot(13usize))
                .field("ot[14]", &self.ot(14usize))
                .field("ot[15]", &self.ot(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Otyper {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Otyper {{ ot[0]: {:?}, ot[1]: {:?}, ot[2]: {:?}, ot[3]: {:?}, ot[4]: {:?}, ot[5]: {:?}, ot[6]: {:?}, ot[7]: {:?}, ot[8]: {:?}, ot[9]: {:?}, ot[10]: {:?}, ot[11]: {:?}, ot[12]: {:?}, ot[13]: {:?}, ot[14]: {:?}, ot[15]: {:?} }}",
                self.ot(0usize),
                self.ot(1usize),
                self.ot(2usize),
                self.ot(3usize),
                self.ot(4usize),
                self.ot(5usize),
                self.ot(6usize),
                self.ot(7usize),
                self.ot(8usize),
                self.ot(9usize),
                self.ot(10usize),
                self.ot(11usize),
                self.ot(12usize),
                self.ot(13usize),
                self.ot(14usize),
                self.ot(15usize)
            )
        }
    }
    #[doc = "GPIO privileged configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Privcfgr(pub u32);
    impl Privcfgr {
        #[doc = "I/O pin y privileged-only configuration (y = 0..15)"]
        #[must_use]
        #[inline(always)]
        pub const fn priv_(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "I/O pin y privileged-only configuration (y = 0..15)"]
        #[inline(always)]
        pub const fn set_priv_(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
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
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr {{ priv_[0]: {=bool:?}, priv_[1]: {=bool:?}, priv_[2]: {=bool:?}, priv_[3]: {=bool:?}, priv_[4]: {=bool:?}, priv_[5]: {=bool:?}, priv_[6]: {=bool:?}, priv_[7]: {=bool:?}, priv_[8]: {=bool:?}, priv_[9]: {=bool:?}, priv_[10]: {=bool:?}, priv_[11]: {=bool:?}, priv_[12]: {=bool:?}, priv_[13]: {=bool:?}, priv_[14]: {=bool:?}, priv_[15]: {=bool:?} }}",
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
                self.priv_(15usize)
            )
        }
    }
    #[doc = "GPIO port pull-up/pull-down register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pupdr(pub u32);
    impl Pupdr {
        #[doc = "Port x configuration bits (y = 0..15)"]
        #[must_use]
        #[inline(always)]
        pub const fn pupdr(&self, n: usize) -> super::vals::Pupdr {
            assert!(n < 16usize);
            let offs = 0usize + n * 2usize;
            let val = (self.0 >> offs) & 0x03;
            super::vals::Pupdr::from_bits(val as u8)
        }
        #[doc = "Port x configuration bits (y = 0..15)"]
        #[inline(always)]
        pub const fn set_pupdr(&mut self, n: usize, val: super::vals::Pupdr) {
            assert!(n < 16usize);
            let offs = 0usize + n * 2usize;
            self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
        }
    }
    impl Default for Pupdr {
        #[inline(always)]
        fn default() -> Pupdr {
            Pupdr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pupdr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pupdr")
                .field("pupdr[0]", &self.pupdr(0usize))
                .field("pupdr[1]", &self.pupdr(1usize))
                .field("pupdr[2]", &self.pupdr(2usize))
                .field("pupdr[3]", &self.pupdr(3usize))
                .field("pupdr[4]", &self.pupdr(4usize))
                .field("pupdr[5]", &self.pupdr(5usize))
                .field("pupdr[6]", &self.pupdr(6usize))
                .field("pupdr[7]", &self.pupdr(7usize))
                .field("pupdr[8]", &self.pupdr(8usize))
                .field("pupdr[9]", &self.pupdr(9usize))
                .field("pupdr[10]", &self.pupdr(10usize))
                .field("pupdr[11]", &self.pupdr(11usize))
                .field("pupdr[12]", &self.pupdr(12usize))
                .field("pupdr[13]", &self.pupdr(13usize))
                .field("pupdr[14]", &self.pupdr(14usize))
                .field("pupdr[15]", &self.pupdr(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pupdr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pupdr {{ pupdr[0]: {:?}, pupdr[1]: {:?}, pupdr[2]: {:?}, pupdr[3]: {:?}, pupdr[4]: {:?}, pupdr[5]: {:?}, pupdr[6]: {:?}, pupdr[7]: {:?}, pupdr[8]: {:?}, pupdr[9]: {:?}, pupdr[10]: {:?}, pupdr[11]: {:?}, pupdr[12]: {:?}, pupdr[13]: {:?}, pupdr[14]: {:?}, pupdr[15]: {:?} }}",
                self.pupdr(0usize),
                self.pupdr(1usize),
                self.pupdr(2usize),
                self.pupdr(3usize),
                self.pupdr(4usize),
                self.pupdr(5usize),
                self.pupdr(6usize),
                self.pupdr(7usize),
                self.pupdr(8usize),
                self.pupdr(9usize),
                self.pupdr(10usize),
                self.pupdr(11usize),
                self.pupdr(12usize),
                self.pupdr(13usize),
                self.pupdr(14usize),
                self.pupdr(15usize)
            )
        }
    }
    #[doc = "GPIO resource configuration lock register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rcfglockr(pub u32);
    impl Rcfglockr {
        #[doc = "I/O pin y resource lock, locks SECy and PRIVy until reset (y = 0..15)"]
        #[must_use]
        #[inline(always)]
        pub const fn rlock(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "I/O pin y resource lock, locks SECy and PRIVy until reset (y = 0..15)"]
        #[inline(always)]
        pub const fn set_rlock(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Rcfglockr {
        #[inline(always)]
        fn default() -> Rcfglockr {
            Rcfglockr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rcfglockr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rcfglockr")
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
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rcfglockr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rcfglockr {{ rlock[0]: {=bool:?}, rlock[1]: {=bool:?}, rlock[2]: {=bool:?}, rlock[3]: {=bool:?}, rlock[4]: {=bool:?}, rlock[5]: {=bool:?}, rlock[6]: {=bool:?}, rlock[7]: {=bool:?}, rlock[8]: {=bool:?}, rlock[9]: {=bool:?}, rlock[10]: {=bool:?}, rlock[11]: {=bool:?}, rlock[12]: {=bool:?}, rlock[13]: {=bool:?}, rlock[14]: {=bool:?}, rlock[15]: {=bool:?} }}",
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
                self.rlock(15usize)
            )
        }
    }
    #[doc = "GPIO secure configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Seccfgr(pub u32);
    impl Seccfgr {
        #[doc = "I/O pin y secure configuration (y = 0..15)"]
        #[must_use]
        #[inline(always)]
        pub const fn sec(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "I/O pin y secure configuration (y = 0..15)"]
        #[inline(always)]
        pub const fn set_sec(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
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
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seccfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seccfgr {{ sec[0]: {=bool:?}, sec[1]: {=bool:?}, sec[2]: {=bool:?}, sec[3]: {=bool:?}, sec[4]: {=bool:?}, sec[5]: {=bool:?}, sec[6]: {=bool:?}, sec[7]: {=bool:?}, sec[8]: {=bool:?}, sec[9]: {=bool:?}, sec[10]: {=bool:?}, sec[11]: {=bool:?}, sec[12]: {=bool:?}, sec[13]: {=bool:?}, sec[14]: {=bool:?}, sec[15]: {=bool:?} }}",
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
                self.sec(15usize)
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Idr {
        #[doc = "Input is logic low"]
        Low = 0x0,
        #[doc = "Input is logic high"]
        High = 0x01,
    }
    impl Idr {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Idr {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Idr {
        #[inline(always)]
        fn from(val: u8) -> Idr {
            Idr::from_bits(val)
        }
    }
    impl From<Idr> for u8 {
        #[inline(always)]
        fn from(val: Idr) -> u8 {
            Idr::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Moder {
        #[doc = "Input mode (reset state)"]
        Input = 0x0,
        #[doc = "General purpose output mode"]
        Output = 0x01,
        #[doc = "Alternate function mode"]
        Alternate = 0x02,
        #[doc = "Analog mode"]
        Analog = 0x03,
    }
    impl Moder {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Moder {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Moder {
        #[inline(always)]
        fn from(val: u8) -> Moder {
            Moder::from_bits(val)
        }
    }
    impl From<Moder> for u8 {
        #[inline(always)]
        fn from(val: Moder) -> u8 {
            Moder::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Odr {
        #[doc = "Set output to logic low"]
        Low = 0x0,
        #[doc = "Set output to logic high"]
        High = 0x01,
    }
    impl Odr {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Odr {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Odr {
        #[inline(always)]
        fn from(val: u8) -> Odr {
            Odr::from_bits(val)
        }
    }
    impl From<Odr> for u8 {
        #[inline(always)]
        fn from(val: Odr) -> u8 {
            Odr::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ospeedr {
        #[doc = "Low speed"]
        LowSpeed = 0x0,
        #[doc = "Medium speed"]
        MediumSpeed = 0x01,
        #[doc = "High speed (low speed on STM32F0/F3, which only have 3 speeds)"]
        HighSpeed = 0x02,
        #[doc = "Very high speed (high speed on STM32F0/F3; reserved on STM32WBA)"]
        VeryHighSpeed = 0x03,
    }
    impl Ospeedr {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ospeedr {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ospeedr {
        #[inline(always)]
        fn from(val: u8) -> Ospeedr {
            Ospeedr::from_bits(val)
        }
    }
    impl From<Ospeedr> for u8 {
        #[inline(always)]
        fn from(val: Ospeedr) -> u8 {
            Ospeedr::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ot {
        #[doc = "Output push-pull (reset state)"]
        PushPull = 0x0,
        #[doc = "Output open-drain"]
        OpenDrain = 0x01,
    }
    impl Ot {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ot {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ot {
        #[inline(always)]
        fn from(val: u8) -> Ot {
            Ot::from_bits(val)
        }
    }
    impl From<Ot> for u8 {
        #[inline(always)]
        fn from(val: Ot) -> u8 {
            Ot::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pupdr {
        #[doc = "No pull-up, pull-down"]
        Floating = 0x0,
        #[doc = "Pull-up"]
        PullUp = 0x01,
        #[doc = "Pull-down"]
        PullDown = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Pupdr {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pupdr {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pupdr {
        #[inline(always)]
        fn from(val: u8) -> Pupdr {
            Pupdr::from_bits(val)
        }
    }
    impl From<Pupdr> for u8 {
        #[inline(always)]
        fn from(val: Pupdr) -> u8 {
            Pupdr::to_bits(val)
        }
    }
}
