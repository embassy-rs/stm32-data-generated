#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "OCTOSPI I/O manager."]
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
}
pub mod regs {
    #[doc = "control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Multiplexed mode enable. This bit enables the multiplexing of the two OCTOSPIs over the same bus."]
        #[must_use]
        #[inline(always)]
        pub const fn muxen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Multiplexed mode enable. This bit enables the multiplexing of the two OCTOSPIs over the same bus."]
        #[inline(always)]
        pub const fn set_muxen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Multiplexing mode. 0: if MUXEN = 0 direct mode, if MUXEN = 1 arbitration mode to output Port 1. 1: if MUXEN = 0 swapped mode, if MUXEN = 1 arbitration mode to output Port 2."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Multiplexing mode. 0: if MUXEN = 0 direct mode, if MUXEN = 1 arbitration mode to output Port 1. 1: if MUXEN = 0 swapped mode, if MUXEN = 1 arbitration mode to output Port 2."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Chip select selector override enable. When set, CSSEL_OVR_O overwrites the CSSEL signal values coming from OCTOSPI1 and OCTOSPI2."]
        #[must_use]
        #[inline(always)]
        pub const fn cssel_ovr_en(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Chip select selector override enable. When set, CSSEL_OVR_O overwrites the CSSEL signal values coming from OCTOSPI1 and OCTOSPI2."]
        #[inline(always)]
        pub const fn set_cssel_ovr_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Chip select selector override setting for OCTOSPIn (CSSEL_OVR_O\\[0\\]
is OCTOSPI1, CSSEL_OVR_O\\[1\\]
is OCTOSPI2)."]
        #[must_use]
        #[inline(always)]
        pub const fn cssel_ovr_o(&self, n: usize) -> super::vals::Cssel {
            assert!(n < 2usize);
            let offs = 5usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Cssel::from_bits(val as u8)
        }
        #[doc = "Chip select selector override setting for OCTOSPIn (CSSEL_OVR_O\\[0\\]
is OCTOSPI1, CSSEL_OVR_O\\[1\\]
is OCTOSPI2)."]
        #[inline(always)]
        pub const fn set_cssel_ovr_o(&mut self, n: usize, val: super::vals::Cssel) {
            assert!(n < 2usize);
            let offs = 5usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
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
                .field("mode", &self.mode())
                .field("cssel_ovr_en", &self.cssel_ovr_en())
                .field("cssel_ovr_o[0]", &self.cssel_ovr_o(0usize))
                .field("cssel_ovr_o[1]", &self.cssel_ovr_o(1usize))
                .field("req2ack_time", &self.req2ack_time())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ muxen: {=bool:?}, mode: {=bool:?}, cssel_ovr_en: {=bool:?}, cssel_ovr_o[0]: {:?}, cssel_ovr_o[1]: {:?}, req2ack_time: {=u8:?} }}",
                self.muxen(),
                self.mode(),
                self.cssel_ovr_en(),
                self.cssel_ovr_o(0usize),
                self.cssel_ovr_o(1usize),
                self.req2ack_time()
            )
        }
    }
}
pub mod vals {
    #[doc = "Chip select selector"]
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cssel {
        #[doc = "Chip select is sent to NCS1"]
        Ncs1 = 0x0,
        #[doc = "Chip select is sent to NCS2"]
        Ncs2 = 0x01,
    }
    impl Cssel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cssel {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cssel {
        #[inline(always)]
        fn from(val: u8) -> Cssel {
            Cssel::from_bits(val)
        }
    }
    impl From<Cssel> for u8 {
        #[inline(always)]
        fn from(val: Cssel) -> u8 {
            Cssel::to_bits(val)
        }
    }
}
