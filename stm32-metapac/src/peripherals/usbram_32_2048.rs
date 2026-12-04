#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "USB packet memory (PMA), 2048 bytes, 32-bit word access only"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Usbram {
    ptr: *mut u8,
}
unsafe impl Send for Usbram {}
unsafe impl Sync for Usbram {}
impl Usbram {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "USB packet memory (PMA), 2048 bytes, 32-bit word access only"]
    #[inline(always)]
    pub const fn mem(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 512usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
    #[doc = "Channel/endpoint transmit buffer descriptor (CHEP_TXRXBD_n). When the channel/endpoint is double-buffered in receive mode, this word holds the receive buffer descriptor instead (RXBD layout)."]
    #[inline(always)]
    pub const fn txrxbd(self, n: usize) -> crate::common::Reg<regs::Txbd, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 8usize) as _) }
    }
    #[doc = "Channel/endpoint receive buffer descriptor (CHEP_RXTXBD_n). When the channel/endpoint is double-buffered in transmit mode, this word holds the transmit buffer descriptor instead (TXBD layout)."]
    #[inline(always)]
    pub const fn rxtxbd(self, n: usize) -> crate::common::Reg<regs::Rxbd, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize + n * 8usize) as _) }
    }
}
pub mod regs {
    #[doc = "Channel/endpoint receive buffer descriptor"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rxbd(pub u32);
    impl Rxbd {
        #[doc = "Reception buffer address (bits 1:0 must be 0)"]
        #[must_use]
        #[inline(always)]
        pub const fn addr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Reception buffer address (bits 1:0 must be 0)"]
        #[inline(always)]
        pub const fn set_addr(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Reception byte count"]
        #[must_use]
        #[inline(always)]
        pub const fn count(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "Reception byte count"]
        #[inline(always)]
        pub const fn set_count(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
        #[doc = "Number of memory blocks allocated to this packet buffer"]
        #[must_use]
        #[inline(always)]
        pub const fn num_block(&self) -> u8 {
            let val = (self.0 >> 26usize) & 0x1f;
            val as u8
        }
        #[doc = "Number of memory blocks allocated to this packet buffer"]
        #[inline(always)]
        pub const fn set_num_block(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 26usize)) | (((val as u32) & 0x1f) << 26usize);
        }
        #[doc = "Block size"]
        #[must_use]
        #[inline(always)]
        pub const fn blsize(&self) -> super::vals::Blsize {
            let val = (self.0 >> 31usize) & 0x01;
            super::vals::Blsize::from_bits(val as u8)
        }
        #[doc = "Block size"]
        #[inline(always)]
        pub const fn set_blsize(&mut self, val: super::vals::Blsize) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val.to_bits() as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Rxbd {
        #[inline(always)]
        fn default() -> Rxbd {
            Rxbd(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rxbd {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rxbd")
                .field("addr", &self.addr())
                .field("count", &self.count())
                .field("num_block", &self.num_block())
                .field("blsize", &self.blsize())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rxbd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rxbd {{ addr: {=u16:?}, count: {=u16:?}, num_block: {=u8:?}, blsize: {:?} }}",
                self.addr(),
                self.count(),
                self.num_block(),
                self.blsize()
            )
        }
    }
    #[doc = "Channel/endpoint transmit buffer descriptor"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Txbd(pub u32);
    impl Txbd {
        #[doc = "Transmission buffer address (bits 1:0 must be 0)"]
        #[must_use]
        #[inline(always)]
        pub const fn addr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Transmission buffer address (bits 1:0 must be 0)"]
        #[inline(always)]
        pub const fn set_addr(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Transmission byte count"]
        #[must_use]
        #[inline(always)]
        pub const fn count(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "Transmission byte count"]
        #[inline(always)]
        pub const fn set_count(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for Txbd {
        #[inline(always)]
        fn default() -> Txbd {
            Txbd(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Txbd {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Txbd")
                .field("addr", &self.addr())
                .field("count", &self.count())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Txbd {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Txbd {{ addr: {=u16:?}, count: {=u16:?} }}",
                self.addr(),
                self.count()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Blsize {
        #[doc = "2-byte memory blocks (buffer size 2 to 62 bytes)"]
        Bytes2 = 0x0,
        #[doc = "32-byte memory blocks (buffer size 32 to 1024 bytes)"]
        Bytes32 = 0x01,
    }
    impl Blsize {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Blsize {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Blsize {
        #[inline(always)]
        fn from(val: u8) -> Blsize {
            Blsize::from_bits(val)
        }
    }
    impl From<Blsize> for u8 {
        #[inline(always)]
        fn from(val: Blsize) -> u8 {
            Blsize::to_bits(val)
        }
    }
}
