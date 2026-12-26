#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Microcontroller Debug Unit"]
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
    #[doc = "Configuration Register"]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Debug APB0 freeze register"]
    #[inline(always)]
    pub const fn apb0_fz(self) -> crate::common::Reg<regs::Apb0Fz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Debug APB1 freeze register"]
    #[inline(always)]
    pub const fn apb1_fz(self) -> crate::common::Reg<regs::Apb1Fz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
}
pub mod regs {
    #[doc = "Debug APB0 freeze register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb0Fz(pub u32);
    impl Apb0Fz {
        #[doc = "TIM2 counter stopped when core is halted"]
        #[must_use]
        #[inline(always)]
        pub const fn tim2(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TIM2 counter stopped when core is halted"]
        #[inline(always)]
        pub const fn set_tim2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "TIM16 counter stopped when core is halted"]
        #[must_use]
        #[inline(always)]
        pub const fn tim16(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "TIM16 counter stopped when core is halted"]
        #[inline(always)]
        pub const fn set_tim16(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "RTC counter stopped when core is halted"]
        #[must_use]
        #[inline(always)]
        pub const fn rtc(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "RTC counter stopped when core is halted"]
        #[inline(always)]
        pub const fn set_rtc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "IWDG counter stopped when core is halted"]
        #[must_use]
        #[inline(always)]
        pub const fn iwdg(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "IWDG counter stopped when core is halted"]
        #[inline(always)]
        pub const fn set_iwdg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
    }
    impl Default for Apb0Fz {
        #[inline(always)]
        fn default() -> Apb0Fz {
            Apb0Fz(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb0Fz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb0Fz")
                .field("tim2", &self.tim2())
                .field("tim16", &self.tim16())
                .field("rtc", &self.rtc())
                .field("iwdg", &self.iwdg())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb0Fz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb0Fz {{ tim2: {=bool:?}, tim16: {=bool:?}, rtc: {=bool:?}, iwdg: {=bool:?} }}",
                self.tim2(),
                self.tim16(),
                self.rtc(),
                self.iwdg()
            )
        }
    }
    #[doc = "Debug APB1 freeze register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb1Fz(pub u32);
    impl Apb1Fz {
        #[doc = "I2C1 SMBUS timeout stopped when core is halted"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "I2C1 SMBUS timeout stopped when core is halted"]
        #[inline(always)]
        pub const fn set_i2c1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "I2C2 SMBUS timeout stopped when core is halted"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c2(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "I2C2 SMBUS timeout stopped when core is halted"]
        #[inline(always)]
        pub const fn set_i2c2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
    }
    impl Default for Apb1Fz {
        #[inline(always)]
        fn default() -> Apb1Fz {
            Apb1Fz(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb1Fz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb1Fz")
                .field("i2c1", &self.i2c1())
                .field("i2c2", &self.i2c2())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb1Fz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb1Fz {{ i2c1: {=bool:?}, i2c2: {=bool:?} }}",
                self.i2c1(),
                self.i2c2()
            )
        }
    }
    #[doc = "Configuration Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Allow debug of the CPU in SLEEP mode"]
        #[must_use]
        #[inline(always)]
        pub const fn dbg_sleep(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Allow debug of the CPU in SLEEP mode"]
        #[inline(always)]
        pub const fn set_dbg_sleep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Allow debug of the CPU in DEEPSTOP mode"]
        #[must_use]
        #[inline(always)]
        pub const fn dbg_stop(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Allow debug of the CPU in DEEPSTOP mode"]
        #[inline(always)]
        pub const fn set_dbg_stop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ dbg_sleep: {=bool:?}, dbg_stop: {=bool:?} }}",
                self.dbg_sleep(),
                self.dbg_stop()
            )
        }
    }
}
