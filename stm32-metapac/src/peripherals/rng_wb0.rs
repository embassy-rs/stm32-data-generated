#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Random number generator"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rng {
    ptr: *mut u8,
}
unsafe impl Send for Rng {}
unsafe impl Sync for Rng {}
impl Rng {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "configuration register"]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "status flag register"]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "value register (RNG_VAL). Bits 15:0 hold a 16-bit random value, bits 31:16 are reserved"]
    #[inline(always)]
    pub const fn dr(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
}
pub mod regs {
    #[doc = "configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "RNG disable. 0 = RNG enabled (reset value), 1 = RNG disabled and its oscillators powered down"]
        #[must_use]
        #[inline(always)]
        pub const fn rng_dis(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "RNG disable. 0 = RNG enabled (reset value), 1 = RNG disabled and its oscillators powered down"]
        #[inline(always)]
        pub const fn set_rng_dis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "RNG test clock. Writing 1 starts the detection of the RNG clock, check REVCLK afterwards. Auto-cleared, always reads as 0"]
        #[must_use]
        #[inline(always)]
        pub const fn tst_clk(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "RNG test clock. Writing 1 starts the detection of the RNG clock, check REVCLK afterwards. Auto-cleared, always reads as 0"]
        #[inline(always)]
        pub const fn set_tst_clk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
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
                .field("rng_dis", &self.rng_dis())
                .field("tst_clk", &self.tst_clk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ rng_dis: {=bool:?}, tst_clk: {=bool:?} }}",
                self.rng_dis(),
                self.tst_clk()
            )
        }
    }
    #[doc = "status flag register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "New random value ready (RNGRDY)"]
        #[must_use]
        #[inline(always)]
        pub const fn drdy(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "New random value ready (RNGRDY)"]
        #[inline(always)]
        pub const fn set_drdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "RNG clock reveal. Set 4 RNG clock cycles after TST_CLK is written if the RNG clock is present"]
        #[must_use]
        #[inline(always)]
        pub const fn revclk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "RNG clock reveal. Set 4 RNG clock cycles after TST_CLK is written if the RNG clock is present"]
        #[inline(always)]
        pub const fn set_revclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Fault reveal. Set when a faulty bit sequence occurs. Write 1 to clear"]
        #[must_use]
        #[inline(always)]
        pub const fn fault(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Fault reveal. Set when a faulty bit sequence occurs. Write 1 to clear"]
        #[inline(always)]
        pub const fn set_fault(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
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
                .field("drdy", &self.drdy())
                .field("revclk", &self.revclk())
                .field("fault", &self.fault())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ drdy: {=bool:?}, revclk: {=bool:?}, fault: {=bool:?} }}",
                self.drdy(),
                self.revclk(),
                self.fault()
            )
        }
    }
}
