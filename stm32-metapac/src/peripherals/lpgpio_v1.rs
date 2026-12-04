#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Low-power general-purpose I/Os"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lpgpio {
    ptr: *mut u8,
}
unsafe impl Send for Lpgpio {}
unsafe impl Sync for Lpgpio {}
impl Lpgpio {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "LPGPIO port mode register"]
    #[inline(always)]
    pub const fn moder(self) -> crate::common::Reg<regs::Moder, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "LPGPIO port input data register"]
    #[inline(always)]
    pub const fn idr(self) -> crate::common::Reg<regs::Idr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "LPGPIO port output data register"]
    #[inline(always)]
    pub const fn odr(self) -> crate::common::Reg<regs::Odr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "LPGPIO port bit set/reset register"]
    #[inline(always)]
    pub const fn bsrr(self) -> crate::common::Reg<regs::Bsrr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "LPGPIO port bit reset register"]
    #[inline(always)]
    pub const fn brr(self) -> crate::common::Reg<regs::Brr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
}
pub mod regs {
    #[doc = "LPGPIO port bit reset register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Brr(pub u32);
    impl Brr {
        #[doc = "Reset I/O pin y (resets ODy)"]
        #[must_use]
        #[inline(always)]
        pub const fn br(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Reset I/O pin y (resets ODy)"]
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
    #[doc = "LPGPIO port bit set/reset register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bsrr(pub u32);
    impl Bsrr {
        #[doc = "Set I/O pin y (sets ODy)"]
        #[must_use]
        #[inline(always)]
        pub const fn bs(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Set I/O pin y (sets ODy)"]
        #[inline(always)]
        pub const fn set_bs(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Reset I/O pin y (resets ODy)"]
        #[must_use]
        #[inline(always)]
        pub const fn br(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Reset I/O pin y (resets ODy)"]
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
    #[doc = "LPGPIO port input data register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Idr(pub u32);
    impl Idr {
        #[doc = "Input data I/O pin y"]
        #[must_use]
        #[inline(always)]
        pub const fn id(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Input data I/O pin y"]
        #[inline(always)]
        pub const fn set_id(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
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
                .field("id[0]", &self.id(0usize))
                .field("id[1]", &self.id(1usize))
                .field("id[2]", &self.id(2usize))
                .field("id[3]", &self.id(3usize))
                .field("id[4]", &self.id(4usize))
                .field("id[5]", &self.id(5usize))
                .field("id[6]", &self.id(6usize))
                .field("id[7]", &self.id(7usize))
                .field("id[8]", &self.id(8usize))
                .field("id[9]", &self.id(9usize))
                .field("id[10]", &self.id(10usize))
                .field("id[11]", &self.id(11usize))
                .field("id[12]", &self.id(12usize))
                .field("id[13]", &self.id(13usize))
                .field("id[14]", &self.id(14usize))
                .field("id[15]", &self.id(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Idr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Idr {{ id[0]: {=bool:?}, id[1]: {=bool:?}, id[2]: {=bool:?}, id[3]: {=bool:?}, id[4]: {=bool:?}, id[5]: {=bool:?}, id[6]: {=bool:?}, id[7]: {=bool:?}, id[8]: {=bool:?}, id[9]: {=bool:?}, id[10]: {=bool:?}, id[11]: {=bool:?}, id[12]: {=bool:?}, id[13]: {=bool:?}, id[14]: {=bool:?}, id[15]: {=bool:?} }}",
                self.id(0usize),
                self.id(1usize),
                self.id(2usize),
                self.id(3usize),
                self.id(4usize),
                self.id(5usize),
                self.id(6usize),
                self.id(7usize),
                self.id(8usize),
                self.id(9usize),
                self.id(10usize),
                self.id(11usize),
                self.id(12usize),
                self.id(13usize),
                self.id(14usize),
                self.id(15usize)
            )
        }
    }
    #[doc = "LPGPIO port mode register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Moder(pub u32);
    impl Moder {
        #[doc = "Configuration I/O pin y"]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self, n: usize) -> super::vals::Mode {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Mode::from_bits(val as u8)
        }
        #[doc = "Configuration I/O pin y"]
        #[inline(always)]
        pub const fn set_mode(&mut self, n: usize, val: super::vals::Mode) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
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
                .field("mode[0]", &self.mode(0usize))
                .field("mode[1]", &self.mode(1usize))
                .field("mode[2]", &self.mode(2usize))
                .field("mode[3]", &self.mode(3usize))
                .field("mode[4]", &self.mode(4usize))
                .field("mode[5]", &self.mode(5usize))
                .field("mode[6]", &self.mode(6usize))
                .field("mode[7]", &self.mode(7usize))
                .field("mode[8]", &self.mode(8usize))
                .field("mode[9]", &self.mode(9usize))
                .field("mode[10]", &self.mode(10usize))
                .field("mode[11]", &self.mode(11usize))
                .field("mode[12]", &self.mode(12usize))
                .field("mode[13]", &self.mode(13usize))
                .field("mode[14]", &self.mode(14usize))
                .field("mode[15]", &self.mode(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Moder {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Moder {{ mode[0]: {:?}, mode[1]: {:?}, mode[2]: {:?}, mode[3]: {:?}, mode[4]: {:?}, mode[5]: {:?}, mode[6]: {:?}, mode[7]: {:?}, mode[8]: {:?}, mode[9]: {:?}, mode[10]: {:?}, mode[11]: {:?}, mode[12]: {:?}, mode[13]: {:?}, mode[14]: {:?}, mode[15]: {:?} }}",
                self.mode(0usize),
                self.mode(1usize),
                self.mode(2usize),
                self.mode(3usize),
                self.mode(4usize),
                self.mode(5usize),
                self.mode(6usize),
                self.mode(7usize),
                self.mode(8usize),
                self.mode(9usize),
                self.mode(10usize),
                self.mode(11usize),
                self.mode(12usize),
                self.mode(13usize),
                self.mode(14usize),
                self.mode(15usize)
            )
        }
    }
    #[doc = "LPGPIO port output data register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Odr(pub u32);
    impl Odr {
        #[doc = "Output data I/O pin y"]
        #[must_use]
        #[inline(always)]
        pub const fn od(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Output data I/O pin y"]
        #[inline(always)]
        pub const fn set_od(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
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
                .field("od[0]", &self.od(0usize))
                .field("od[1]", &self.od(1usize))
                .field("od[2]", &self.od(2usize))
                .field("od[3]", &self.od(3usize))
                .field("od[4]", &self.od(4usize))
                .field("od[5]", &self.od(5usize))
                .field("od[6]", &self.od(6usize))
                .field("od[7]", &self.od(7usize))
                .field("od[8]", &self.od(8usize))
                .field("od[9]", &self.od(9usize))
                .field("od[10]", &self.od(10usize))
                .field("od[11]", &self.od(11usize))
                .field("od[12]", &self.od(12usize))
                .field("od[13]", &self.od(13usize))
                .field("od[14]", &self.od(14usize))
                .field("od[15]", &self.od(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Odr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Odr {{ od[0]: {=bool:?}, od[1]: {=bool:?}, od[2]: {=bool:?}, od[3]: {=bool:?}, od[4]: {=bool:?}, od[5]: {=bool:?}, od[6]: {=bool:?}, od[7]: {=bool:?}, od[8]: {=bool:?}, od[9]: {=bool:?}, od[10]: {=bool:?}, od[11]: {=bool:?}, od[12]: {=bool:?}, od[13]: {=bool:?}, od[14]: {=bool:?}, od[15]: {=bool:?} }}",
                self.od(0usize),
                self.od(1usize),
                self.od(2usize),
                self.od(3usize),
                self.od(4usize),
                self.od(5usize),
                self.od(6usize),
                self.od(7usize),
                self.od(8usize),
                self.od(9usize),
                self.od(10usize),
                self.od(11usize),
                self.od(12usize),
                self.od(13usize),
                self.od(14usize),
                self.od(15usize)
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mode {
        #[doc = "Input mode"]
        Input = 0x0,
        #[doc = "Output mode"]
        Output = 0x01,
    }
    impl Mode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mode {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Mode {
        #[inline(always)]
        fn from(val: u8) -> Mode {
            Mode::from_bits(val)
        }
    }
    impl From<Mode> for u8 {
        #[inline(always)]
        fn from(val: Mode) -> u8 {
            Mode::to_bits(val)
        }
    }
}
