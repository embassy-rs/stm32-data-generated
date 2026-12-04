#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Microcontroller debug unit."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dbgmcu {
    ptr: *mut u8,
}
unsafe impl Send for Dbgmcu {}
unsafe impl Sync for Dbgmcu {}
impl Dbgmcu {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "DBGMCU identity code register."]
    #[inline(always)]
    pub const fn idcode(self) -> crate::common::Reg<regs::Idcode, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "DBGMCU configuration register."]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "DBGMCU APB1L peripheral freeze register."]
    #[inline(always)]
    pub const fn apb1lfzr(self) -> crate::common::Reg<regs::Apb1lfzr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "DBGMCU APB1H peripheral freeze register."]
    #[inline(always)]
    pub const fn apb1hfzr(self) -> crate::common::Reg<regs::Apb1hfzr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "DBGMCU APB2 peripheral freeze register."]
    #[inline(always)]
    pub const fn apb2fzr(self) -> crate::common::Reg<regs::Apb2fzr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "DBGMCU APB4 peripheral freeze register."]
    #[inline(always)]
    pub const fn apb4fzr(self) -> crate::common::Reg<regs::Apb4fzr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "DBGMCU APB5 peripheral freeze register."]
    #[inline(always)]
    pub const fn apb5fzr(self) -> crate::common::Reg<regs::Apb5fzr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "DBGMCU AHB1 peripheral freeze register."]
    #[inline(always)]
    pub const fn ahb1fzr(self) -> crate::common::Reg<regs::Ahb1fzr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "DBGMCU AHB5 peripheral freeze register."]
    #[inline(always)]
    pub const fn ahb5fzr(self) -> crate::common::Reg<regs::Ahb5fzr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "DBGMCU status register."]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xfcusize) as _) }
    }
    #[doc = "DBGMCU host authentication register."]
    #[inline(always)]
    pub const fn auth_host(self) -> crate::common::Reg<regs::AuthHost, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize) as _) }
    }
    #[doc = "DBGMCU device authentication register."]
    #[inline(always)]
    pub const fn auth_device(self) -> crate::common::Reg<regs::AuthDevice, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0104usize) as _) }
    }
    #[doc = "DBGMCU message read acknowledge authentication register."]
    #[inline(always)]
    pub const fn auth_ack(self) -> crate::common::Reg<regs::AuthAck, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0108usize) as _) }
    }
}
pub mod regs {
    #[doc = "DBGMCU AHB1 peripheral freeze register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ahb1fzr(pub u32);
    impl Ahb1fzr {
        #[doc = "GPDMA1_CHn suspend in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn gpdma1(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "GPDMA1_CHn suspend in debug."]
        #[inline(always)]
        pub const fn set_gpdma1(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Ahb1fzr {
        #[inline(always)]
        fn default() -> Ahb1fzr {
            Ahb1fzr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ahb1fzr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ahb1fzr")
                .field("gpdma1[0]", &self.gpdma1(0usize))
                .field("gpdma1[1]", &self.gpdma1(1usize))
                .field("gpdma1[2]", &self.gpdma1(2usize))
                .field("gpdma1[3]", &self.gpdma1(3usize))
                .field("gpdma1[4]", &self.gpdma1(4usize))
                .field("gpdma1[5]", &self.gpdma1(5usize))
                .field("gpdma1[6]", &self.gpdma1(6usize))
                .field("gpdma1[7]", &self.gpdma1(7usize))
                .field("gpdma1[8]", &self.gpdma1(8usize))
                .field("gpdma1[9]", &self.gpdma1(9usize))
                .field("gpdma1[10]", &self.gpdma1(10usize))
                .field("gpdma1[11]", &self.gpdma1(11usize))
                .field("gpdma1[12]", &self.gpdma1(12usize))
                .field("gpdma1[13]", &self.gpdma1(13usize))
                .field("gpdma1[14]", &self.gpdma1(14usize))
                .field("gpdma1[15]", &self.gpdma1(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ahb1fzr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ahb1fzr {{ gpdma1[0]: {=bool:?}, gpdma1[1]: {=bool:?}, gpdma1[2]: {=bool:?}, gpdma1[3]: {=bool:?}, gpdma1[4]: {=bool:?}, gpdma1[5]: {=bool:?}, gpdma1[6]: {=bool:?}, gpdma1[7]: {=bool:?}, gpdma1[8]: {=bool:?}, gpdma1[9]: {=bool:?}, gpdma1[10]: {=bool:?}, gpdma1[11]: {=bool:?}, gpdma1[12]: {=bool:?}, gpdma1[13]: {=bool:?}, gpdma1[14]: {=bool:?}, gpdma1[15]: {=bool:?} }}",
                self.gpdma1(0usize),
                self.gpdma1(1usize),
                self.gpdma1(2usize),
                self.gpdma1(3usize),
                self.gpdma1(4usize),
                self.gpdma1(5usize),
                self.gpdma1(6usize),
                self.gpdma1(7usize),
                self.gpdma1(8usize),
                self.gpdma1(9usize),
                self.gpdma1(10usize),
                self.gpdma1(11usize),
                self.gpdma1(12usize),
                self.gpdma1(13usize),
                self.gpdma1(14usize),
                self.gpdma1(15usize)
            )
        }
    }
    #[doc = "DBGMCU AHB5 peripheral freeze register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ahb5fzr(pub u32);
    impl Ahb5fzr {
        #[doc = "HPDMA1_CHn suspend in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn hpdma1(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "HPDMA1_CHn suspend in debug."]
        #[inline(always)]
        pub const fn set_hpdma1(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "NPU stop in debug mode."]
        #[must_use]
        #[inline(always)]
        pub const fn npu(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "NPU stop in debug mode."]
        #[inline(always)]
        pub const fn set_npu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Ahb5fzr {
        #[inline(always)]
        fn default() -> Ahb5fzr {
            Ahb5fzr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ahb5fzr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ahb5fzr")
                .field("hpdma1[0]", &self.hpdma1(0usize))
                .field("hpdma1[1]", &self.hpdma1(1usize))
                .field("hpdma1[2]", &self.hpdma1(2usize))
                .field("hpdma1[3]", &self.hpdma1(3usize))
                .field("hpdma1[4]", &self.hpdma1(4usize))
                .field("hpdma1[5]", &self.hpdma1(5usize))
                .field("hpdma1[6]", &self.hpdma1(6usize))
                .field("hpdma1[7]", &self.hpdma1(7usize))
                .field("hpdma1[8]", &self.hpdma1(8usize))
                .field("hpdma1[9]", &self.hpdma1(9usize))
                .field("hpdma1[10]", &self.hpdma1(10usize))
                .field("hpdma1[11]", &self.hpdma1(11usize))
                .field("hpdma1[12]", &self.hpdma1(12usize))
                .field("hpdma1[13]", &self.hpdma1(13usize))
                .field("hpdma1[14]", &self.hpdma1(14usize))
                .field("hpdma1[15]", &self.hpdma1(15usize))
                .field("npu", &self.npu())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ahb5fzr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ahb5fzr {{ hpdma1[0]: {=bool:?}, hpdma1[1]: {=bool:?}, hpdma1[2]: {=bool:?}, hpdma1[3]: {=bool:?}, hpdma1[4]: {=bool:?}, hpdma1[5]: {=bool:?}, hpdma1[6]: {=bool:?}, hpdma1[7]: {=bool:?}, hpdma1[8]: {=bool:?}, hpdma1[9]: {=bool:?}, hpdma1[10]: {=bool:?}, hpdma1[11]: {=bool:?}, hpdma1[12]: {=bool:?}, hpdma1[13]: {=bool:?}, hpdma1[14]: {=bool:?}, hpdma1[15]: {=bool:?}, npu: {=bool:?} }}",
                self.hpdma1(0usize),
                self.hpdma1(1usize),
                self.hpdma1(2usize),
                self.hpdma1(3usize),
                self.hpdma1(4usize),
                self.hpdma1(5usize),
                self.hpdma1(6usize),
                self.hpdma1(7usize),
                self.hpdma1(8usize),
                self.hpdma1(9usize),
                self.hpdma1(10usize),
                self.hpdma1(11usize),
                self.hpdma1(12usize),
                self.hpdma1(13usize),
                self.hpdma1(14usize),
                self.hpdma1(15usize),
                self.npu()
            )
        }
    }
    #[doc = "DBGMCU APB1H peripheral freeze register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb1hfzr(pub u32);
    impl Apb1hfzr {
        #[doc = "FDCAN stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn fdcan(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "FDCAN stop in debug."]
        #[inline(always)]
        pub const fn set_fdcan(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for Apb1hfzr {
        #[inline(always)]
        fn default() -> Apb1hfzr {
            Apb1hfzr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb1hfzr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb1hfzr").field("fdcan", &self.fdcan()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb1hfzr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Apb1hfzr {{ fdcan: {=bool:?} }}", self.fdcan())
        }
    }
    #[doc = "DBGMCU APB1L peripheral freeze register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb1lfzr(pub u32);
    impl Apb1lfzr {
        #[doc = "TIM2 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim2(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TIM2 stop in debug."]
        #[inline(always)]
        pub const fn set_tim2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "TIM3 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim3(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "TIM3 stop in debug."]
        #[inline(always)]
        pub const fn set_tim3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "TIM4 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim4(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "TIM4 stop in debug."]
        #[inline(always)]
        pub const fn set_tim4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "TIM5 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim5(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "TIM5 stop in debug."]
        #[inline(always)]
        pub const fn set_tim5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "TIM6 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim6(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "TIM6 stop in debug."]
        #[inline(always)]
        pub const fn set_tim6(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "TIM7 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim7(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "TIM7 stop in debug."]
        #[inline(always)]
        pub const fn set_tim7(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "TIM12 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim12(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "TIM12 stop in debug."]
        #[inline(always)]
        pub const fn set_tim12(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "TIM13 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim13(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "TIM13 stop in debug."]
        #[inline(always)]
        pub const fn set_tim13(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "TIM14 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim14(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "TIM14 stop in debug."]
        #[inline(always)]
        pub const fn set_tim14(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "LPTIM1 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim1(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "LPTIM1 stop in debug."]
        #[inline(always)]
        pub const fn set_lptim1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "WWDG stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn wwdg(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "WWDG stop in debug."]
        #[inline(always)]
        pub const fn set_wwdg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "TIM10 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim10(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "TIM10 stop in debug."]
        #[inline(always)]
        pub const fn set_tim10(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "TIM11 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim11(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "TIM11 stop in debug."]
        #[inline(always)]
        pub const fn set_tim11(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "I2C1 SMBUS timeout stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "I2C1 SMBUS timeout stop in debug."]
        #[inline(always)]
        pub const fn set_i2c1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "I2C2 SMBUS timeout stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c2(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "I2C2 SMBUS timeout stop in debug."]
        #[inline(always)]
        pub const fn set_i2c2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "I2C3 SMBUS timeout stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c3(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "I2C3 SMBUS timeout stop in debug."]
        #[inline(always)]
        pub const fn set_i2c3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "I3C1 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn i3c1(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "I3C1 stop in debug."]
        #[inline(always)]
        pub const fn set_i3c1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "I3C2 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn i3c2(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "I3C2 stop in debug."]
        #[inline(always)]
        pub const fn set_i3c2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
    }
    impl Default for Apb1lfzr {
        #[inline(always)]
        fn default() -> Apb1lfzr {
            Apb1lfzr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb1lfzr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb1lfzr")
                .field("tim2", &self.tim2())
                .field("tim3", &self.tim3())
                .field("tim4", &self.tim4())
                .field("tim5", &self.tim5())
                .field("tim6", &self.tim6())
                .field("tim7", &self.tim7())
                .field("tim12", &self.tim12())
                .field("tim13", &self.tim13())
                .field("tim14", &self.tim14())
                .field("lptim1", &self.lptim1())
                .field("wwdg", &self.wwdg())
                .field("tim10", &self.tim10())
                .field("tim11", &self.tim11())
                .field("i2c1", &self.i2c1())
                .field("i2c2", &self.i2c2())
                .field("i2c3", &self.i2c3())
                .field("i3c1", &self.i3c1())
                .field("i3c2", &self.i3c2())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb1lfzr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb1lfzr {{ tim2: {=bool:?}, tim3: {=bool:?}, tim4: {=bool:?}, tim5: {=bool:?}, tim6: {=bool:?}, tim7: {=bool:?}, tim12: {=bool:?}, tim13: {=bool:?}, tim14: {=bool:?}, lptim1: {=bool:?}, wwdg: {=bool:?}, tim10: {=bool:?}, tim11: {=bool:?}, i2c1: {=bool:?}, i2c2: {=bool:?}, i2c3: {=bool:?}, i3c1: {=bool:?}, i3c2: {=bool:?} }}",
                self.tim2(),
                self.tim3(),
                self.tim4(),
                self.tim5(),
                self.tim6(),
                self.tim7(),
                self.tim12(),
                self.tim13(),
                self.tim14(),
                self.lptim1(),
                self.wwdg(),
                self.tim10(),
                self.tim11(),
                self.i2c1(),
                self.i2c2(),
                self.i2c3(),
                self.i3c1(),
                self.i3c2()
            )
        }
    }
    #[doc = "DBGMCU APB2 peripheral freeze register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb2fzr(pub u32);
    impl Apb2fzr {
        #[doc = "TIM1 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim1(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TIM1 stop in debug."]
        #[inline(always)]
        pub const fn set_tim1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "TIM8 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim8(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "TIM8 stop in debug."]
        #[inline(always)]
        pub const fn set_tim8(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "TIM18 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim18(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "TIM18 stop in debug."]
        #[inline(always)]
        pub const fn set_tim18(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "TIM15 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim15(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "TIM15 stop in debug."]
        #[inline(always)]
        pub const fn set_tim15(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "TIM16 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim16(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "TIM16 stop in debug."]
        #[inline(always)]
        pub const fn set_tim16(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "TIM17 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim17(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "TIM17 stop in debug."]
        #[inline(always)]
        pub const fn set_tim17(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "TIM9 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn tim9(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "TIM9 stop in debug."]
        #[inline(always)]
        pub const fn set_tim9(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Apb2fzr {
        #[inline(always)]
        fn default() -> Apb2fzr {
            Apb2fzr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb2fzr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb2fzr")
                .field("tim1", &self.tim1())
                .field("tim8", &self.tim8())
                .field("tim18", &self.tim18())
                .field("tim15", &self.tim15())
                .field("tim16", &self.tim16())
                .field("tim17", &self.tim17())
                .field("tim9", &self.tim9())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb2fzr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb2fzr {{ tim1: {=bool:?}, tim8: {=bool:?}, tim18: {=bool:?}, tim15: {=bool:?}, tim16: {=bool:?}, tim17: {=bool:?}, tim9: {=bool:?} }}",
                self.tim1(),
                self.tim8(),
                self.tim18(),
                self.tim15(),
                self.tim16(),
                self.tim17(),
                self.tim9()
            )
        }
    }
    #[doc = "DBGMCU APB4 peripheral freeze register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb4fzr(pub u32);
    impl Apb4fzr {
        #[doc = "I2C4 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c4(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "I2C4 stop in debug."]
        #[inline(always)]
        pub const fn set_i2c4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "LPTIM2 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim2(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "LPTIM2 stop in debug."]
        #[inline(always)]
        pub const fn set_lptim2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "LPTIM3 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim3(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "LPTIM3 stop in debug."]
        #[inline(always)]
        pub const fn set_lptim3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "LPTIM4 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim4(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "LPTIM4 stop in debug."]
        #[inline(always)]
        pub const fn set_lptim4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "LPTIM5 stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim5(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "LPTIM5 stop in debug."]
        #[inline(always)]
        pub const fn set_lptim5(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "RTC clock is suspended in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn rtc(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "RTC clock is suspended in debug."]
        #[inline(always)]
        pub const fn set_rtc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "IWDG stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdg(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "IWDG stop in debug."]
        #[inline(always)]
        pub const fn set_iwdg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for Apb4fzr {
        #[inline(always)]
        fn default() -> Apb4fzr {
            Apb4fzr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb4fzr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb4fzr")
                .field("i2c4", &self.i2c4())
                .field("lptim2", &self.lptim2())
                .field("lptim3", &self.lptim3())
                .field("lptim4", &self.lptim4())
                .field("lptim5", &self.lptim5())
                .field("rtc", &self.rtc())
                .field("iwdg", &self.iwdg())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb4fzr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb4fzr {{ i2c4: {=bool:?}, lptim2: {=bool:?}, lptim3: {=bool:?}, lptim4: {=bool:?}, lptim5: {=bool:?}, rtc: {=bool:?}, iwdg: {=bool:?} }}",
                self.i2c4(),
                self.lptim2(),
                self.lptim3(),
                self.lptim4(),
                self.lptim5(),
                self.rtc(),
                self.iwdg()
            )
        }
    }
    #[doc = "DBGMCU APB5 peripheral freeze register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb5fzr(pub u32);
    impl Apb5fzr {
        #[doc = "GFXTIM stop in debug."]
        #[must_use]
        #[inline(always)]
        pub const fn gfxtim(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "GFXTIM stop in debug."]
        #[inline(always)]
        pub const fn set_gfxtim(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for Apb5fzr {
        #[inline(always)]
        fn default() -> Apb5fzr {
            Apb5fzr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb5fzr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb5fzr").field("gfxtim", &self.gfxtim()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb5fzr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Apb5fzr {{ gfxtim: {=bool:?} }}", self.gfxtim())
        }
    }
    #[doc = "DBGMCU message read acknowledge authentication register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AuthAck(pub u32);
    impl AuthAck {
        #[doc = "Access status to DBG_AUTH_HOST register. 0: processor has read DBG_AUTH_HOST. 1: debugger has written DBG_AUTH_HOST."]
        #[must_use]
        #[inline(always)]
        pub const fn host_ack(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Access status to DBG_AUTH_HOST register. 0: processor has read DBG_AUTH_HOST. 1: debugger has written DBG_AUTH_HOST."]
        #[inline(always)]
        pub const fn set_host_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Access status to DBG_AUTH_DEV register. 0: debugger has read DBG_AUTH_DEV. 1: processor has written DBG_AUTH_DEV."]
        #[must_use]
        #[inline(always)]
        pub const fn dev_ack(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Access status to DBG_AUTH_DEV register. 0: debugger has read DBG_AUTH_DEV. 1: processor has written DBG_AUTH_DEV."]
        #[inline(always)]
        pub const fn set_dev_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for AuthAck {
        #[inline(always)]
        fn default() -> AuthAck {
            AuthAck(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for AuthAck {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("AuthAck")
                .field("host_ack", &self.host_ack())
                .field("dev_ack", &self.dev_ack())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for AuthAck {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "AuthAck {{ host_ack: {=bool:?}, dev_ack: {=bool:?} }}",
                self.host_ack(),
                self.dev_ack()
            )
        }
    }
    #[doc = "DBGMCU device authentication register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AuthDevice(pub u32);
    impl AuthDevice {
        #[doc = "Mailbox between debugger and processor."]
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Mailbox between debugger and processor."]
        #[inline(always)]
        pub const fn set_message(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for AuthDevice {
        #[inline(always)]
        fn default() -> AuthDevice {
            AuthDevice(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for AuthDevice {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("AuthDevice").field("message", &self.message()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for AuthDevice {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "AuthDevice {{ message: {=u32:?} }}", self.message())
        }
    }
    #[doc = "DBGMCU host authentication register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AuthHost(pub u32);
    impl AuthHost {
        #[doc = "Mailbox between debugger and processor."]
        #[must_use]
        #[inline(always)]
        pub const fn message(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Mailbox between debugger and processor."]
        #[inline(always)]
        pub const fn set_message(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for AuthHost {
        #[inline(always)]
        fn default() -> AuthHost {
            AuthHost(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for AuthHost {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("AuthHost").field("message", &self.message()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for AuthHost {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "AuthHost {{ message: {=u32:?} }}", self.message())
        }
    }
    #[doc = "DBGMCU configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Allow debug in Sleep mode."]
        #[must_use]
        #[inline(always)]
        pub const fn dbg_sleep(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Allow debug in Sleep mode."]
        #[inline(always)]
        pub const fn set_dbg_sleep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Allow debug in Stop mode."]
        #[must_use]
        #[inline(always)]
        pub const fn dbg_stop(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Allow debug in Stop mode."]
        #[inline(always)]
        pub const fn set_dbg_stop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Allow debug in Standby mode."]
        #[must_use]
        #[inline(always)]
        pub const fn dbg_standby(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Allow debug in Standby mode."]
        #[inline(always)]
        pub const fn set_dbg_standby(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Debug clock enable through software."]
        #[must_use]
        #[inline(always)]
        pub const fn dbgclken(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Debug clock enable through software."]
        #[inline(always)]
        pub const fn set_dbgclken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "TPIU export clock enable through software."]
        #[must_use]
        #[inline(always)]
        pub const fn traceclken(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "TPIU export clock enable through software."]
        #[inline(always)]
        pub const fn set_traceclken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "DBTRGIO connection control. 0: DBTRGIO connected to DBTRGIN (input). 1: DBTRGIO connected to DBTRGOUT (output)."]
        #[must_use]
        #[inline(always)]
        pub const fn dbtrgoen(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "DBTRGIO connection control. 0: DBTRGIO connected to DBTRGIN (input). 1: DBTRGIO connected to DBTRGOUT (output)."]
        #[inline(always)]
        pub const fn set_dbtrgoen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "TSGEN halt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn hlt_tsgen_en(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "TSGEN halt enable."]
        #[inline(always)]
        pub const fn set_hlt_tsgen_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
                .field("dbg_sleep", &self.dbg_sleep())
                .field("dbg_stop", &self.dbg_stop())
                .field("dbg_standby", &self.dbg_standby())
                .field("dbgclken", &self.dbgclken())
                .field("traceclken", &self.traceclken())
                .field("dbtrgoen", &self.dbtrgoen())
                .field("hlt_tsgen_en", &self.hlt_tsgen_en())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ dbg_sleep: {=bool:?}, dbg_stop: {=bool:?}, dbg_standby: {=bool:?}, dbgclken: {=bool:?}, traceclken: {=bool:?}, dbtrgoen: {=bool:?}, hlt_tsgen_en: {=bool:?} }}",
                self.dbg_sleep(),
                self.dbg_stop(),
                self.dbg_standby(),
                self.dbgclken(),
                self.traceclken(),
                self.dbtrgoen(),
                self.hlt_tsgen_en()
            )
        }
    }
    #[doc = "DBGMCU identity code register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Idcode(pub u32);
    impl Idcode {
        #[doc = "Device ID."]
        #[must_use]
        #[inline(always)]
        pub const fn dev_id(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Device ID."]
        #[inline(always)]
        pub const fn set_dev_id(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Revision."]
        #[must_use]
        #[inline(always)]
        pub const fn rev_id(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Revision."]
        #[inline(always)]
        pub const fn set_rev_id(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Idcode {
        #[inline(always)]
        fn default() -> Idcode {
            Idcode(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Idcode {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Idcode")
                .field("dev_id", &self.dev_id())
                .field("rev_id", &self.rev_id())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Idcode {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Idcode {{ dev_id: {=u16:?}, rev_id: {=u16:?} }}",
                self.dev_id(),
                self.rev_id()
            )
        }
    }
    #[doc = "DBGMCU status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "Access point 0 presence."]
        #[must_use]
        #[inline(always)]
        pub const fn ap0_present(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Access point 0 presence."]
        #[inline(always)]
        pub const fn set_ap0_present(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Access point 1 presence."]
        #[must_use]
        #[inline(always)]
        pub const fn ap1_present(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Access point 1 presence."]
        #[inline(always)]
        pub const fn set_ap1_present(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Access point 0 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ap0_enable(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Access point 0 enable."]
        #[inline(always)]
        pub const fn set_ap0_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Access point 1 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ap1_enable(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Access point 1 enable."]
        #[inline(always)]
        pub const fn set_ap1_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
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
            f.debug_struct("Sr")
                .field("ap0_present", &self.ap0_present())
                .field("ap1_present", &self.ap1_present())
                .field("ap0_enable", &self.ap0_enable())
                .field("ap1_enable", &self.ap1_enable())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ ap0_present: {=bool:?}, ap1_present: {=bool:?}, ap0_enable: {=bool:?}, ap1_enable: {=bool:?} }}",
                self.ap0_present(),
                self.ap1_present(),
                self.ap0_enable(),
                self.ap1_enable()
            )
        }
    }
}
