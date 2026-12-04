#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "OctoSPI I/O manager."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Octospim {
    ptr: *mut u8,
}
unsafe impl Send for Octospim {}
unsafe impl Sync for Octospim {}
impl Octospim {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "control register"]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Port n configuration register (PCR\\[0\\]
is Port 1, PCR\\[1\\]
is Port 2)."]
    #[inline(always)]
    pub const fn pcr(self, n: usize) -> crate::common::Reg<regs::Pcr, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize + n * 4usize) as _) }
    }
}
pub mod regs {
    #[doc = "control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Multiplexed mode enable. This bit enables the multiplexing of the two OCTOSPIs over the same bus. Time-multiplexed mode is not supported on STM32L4R/L4S."]
        #[must_use]
        #[inline(always)]
        pub const fn muxen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Multiplexed mode enable. This bit enables the multiplexing of the two OCTOSPIs over the same bus. Time-multiplexed mode is not supported on STM32L4R/L4S."]
        #[inline(always)]
        pub const fn set_muxen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "REQ to ACK time. In multiplexed mode (MUXEN = 1), this field defines the time between two transactions. The value is the number of OCTOSPI clock cycles - 1."]
        #[must_use]
        #[inline(always)]
        pub const fn req2ack_time(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "REQ to ACK time. In multiplexed mode (MUXEN = 1), this field defines the time between two transactions. The value is the number of OCTOSPI clock cycles - 1."]
        #[inline(always)]
        pub const fn set_req2ack_time(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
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
                .field("muxen", &self.muxen())
                .field("req2ack_time", &self.req2ack_time())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ muxen: {=bool:?}, req2ack_time: {=u8:?} }}",
                self.muxen(),
                self.req2ack_time()
            )
        }
    }
    #[doc = "Port n configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pcr(pub u32);
    impl Pcr {
        #[doc = "CLK/NCLK enable for Port n"]
        #[must_use]
        #[inline(always)]
        pub const fn clken(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CLK/NCLK enable for Port n"]
        #[inline(always)]
        pub const fn set_clken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "CLK/NCLK source for Port n. 0: OCTOSPI1_CLK/NCLK (multiplexed CLK/NCLK in multiplexed mode), 1: OCTOSPI2_CLK/NCLK."]
        #[must_use]
        #[inline(always)]
        pub const fn clksrc(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "CLK/NCLK source for Port n. 0: OCTOSPI1_CLK/NCLK (multiplexed CLK/NCLK in multiplexed mode), 1: OCTOSPI2_CLK/NCLK."]
        #[inline(always)]
        pub const fn set_clksrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DQS enable for Port n"]
        #[must_use]
        #[inline(always)]
        pub const fn dqsen(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "DQS enable for Port n"]
        #[inline(always)]
        pub const fn set_dqsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "DQS source for Port n. 0: OCTOSPI1_DQS (multiplexed DQS in multiplexed mode), 1: OCTOSPI2_DQS."]
        #[must_use]
        #[inline(always)]
        pub const fn dqssrc(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "DQS source for Port n. 0: OCTOSPI1_DQS (multiplexed DQS in multiplexed mode), 1: OCTOSPI2_DQS."]
        #[inline(always)]
        pub const fn set_dqssrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "NCS enable for Port n"]
        #[must_use]
        #[inline(always)]
        pub const fn ncsen(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "NCS enable for Port n"]
        #[inline(always)]
        pub const fn set_ncsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "NCS source for Port n. 0: OCTOSPI1_NCS, 1: OCTOSPI2_NCS."]
        #[must_use]
        #[inline(always)]
        pub const fn ncssrc(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "NCS source for Port n. 0: OCTOSPI1_NCS, 1: OCTOSPI2_NCS."]
        #[inline(always)]
        pub const fn set_ncssrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "IO\\[3:0\\]
enable for Port n"]
        #[must_use]
        #[inline(always)]
        pub const fn iolen(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "IO\\[3:0\\]
enable for Port n"]
        #[inline(always)]
        pub const fn set_iolen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "IO\\[3:0\\]
source for Port n"]
        #[must_use]
        #[inline(always)]
        pub const fn iolsrc(&self) -> super::vals::Iosrc {
            let val = (self.0 >> 17usize) & 0x03;
            super::vals::Iosrc::from_bits(val as u8)
        }
        #[doc = "IO\\[3:0\\]
source for Port n"]
        #[inline(always)]
        pub const fn set_iolsrc(&mut self, val: super::vals::Iosrc) {
            self.0 = (self.0 & !(0x03 << 17usize)) | (((val.to_bits() as u32) & 0x03) << 17usize);
        }
        #[doc = "IO\\[7:4\\]
enable for Port n"]
        #[must_use]
        #[inline(always)]
        pub const fn iohen(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "IO\\[7:4\\]
enable for Port n"]
        #[inline(always)]
        pub const fn set_iohen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "IO\\[7:4\\]
source for Port n"]
        #[must_use]
        #[inline(always)]
        pub const fn iohsrc(&self) -> super::vals::Iosrc {
            let val = (self.0 >> 25usize) & 0x03;
            super::vals::Iosrc::from_bits(val as u8)
        }
        #[doc = "IO\\[7:4\\]
source for Port n"]
        #[inline(always)]
        pub const fn set_iohsrc(&mut self, val: super::vals::Iosrc) {
            self.0 = (self.0 & !(0x03 << 25usize)) | (((val.to_bits() as u32) & 0x03) << 25usize);
        }
    }
    impl Default for Pcr {
        #[inline(always)]
        fn default() -> Pcr {
            Pcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pcr")
                .field("clken", &self.clken())
                .field("clksrc", &self.clksrc())
                .field("dqsen", &self.dqsen())
                .field("dqssrc", &self.dqssrc())
                .field("ncsen", &self.ncsen())
                .field("ncssrc", &self.ncssrc())
                .field("iolen", &self.iolen())
                .field("iolsrc", &self.iolsrc())
                .field("iohen", &self.iohen())
                .field("iohsrc", &self.iohsrc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pcr {{ clken: {=bool:?}, clksrc: {=bool:?}, dqsen: {=bool:?}, dqssrc: {=bool:?}, ncsen: {=bool:?}, ncssrc: {=bool:?}, iolen: {=bool:?}, iolsrc: {:?}, iohen: {=bool:?}, iohsrc: {:?} }}",
                self.clken(),
                self.clksrc(),
                self.dqsen(),
                self.dqssrc(),
                self.ncsen(),
                self.ncssrc(),
                self.iolen(),
                self.iolsrc(),
                self.iohen(),
                self.iohsrc()
            )
        }
    }
}
pub mod vals {
    #[doc = "IO source for a 4-bit IO group of Port n"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Iosrc {
        #[doc = "OCTOSPI1_IO\\[3:0\\]
(multiplexed IO\\[3:0\\]
in multiplexed mode)"]
        Octospi1IoLow = 0x0,
        #[doc = "OCTOSPI1_IO\\[7:4\\]
(multiplexed IO\\[7:4\\]
in multiplexed mode)"]
        Octospi1IoHigh = 0x01,
        #[doc = "OCTOSPI2_IO\\[3:0\\]
(unused in multiplexed mode)"]
        Octospi2IoLow = 0x02,
        #[doc = "OCTOSPI2_IO\\[7:4\\]
(unused in multiplexed mode)"]
        Octospi2IoHigh = 0x03,
    }
    impl Iosrc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Iosrc {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Iosrc {
        #[inline(always)]
        fn from(val: u8) -> Iosrc {
            Iosrc::from_bits(val)
        }
    }
    impl From<Iosrc> for u8 {
        #[inline(always)]
        fn from(val: Iosrc) -> u8 {
            Iosrc::to_bits(val)
        }
    }
}
