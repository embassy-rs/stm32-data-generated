#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Cryptographic processor."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cryp {
    ptr: *mut u8,
}
unsafe impl Send for Cryp {}
unsafe impl Sync for Cryp {}
impl Cryp {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "control register."]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "status register."]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "data input register."]
    #[inline(always)]
    pub const fn din(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "data output register."]
    #[inline(always)]
    pub const fn dout(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "DMA control register."]
    #[inline(always)]
    pub const fn dmacr(self) -> crate::common::Reg<regs::Dmacr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "interrupt mask set/clear register."]
    #[inline(always)]
    pub const fn imscr(self) -> crate::common::Reg<regs::Imscr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "raw interrupt status register."]
    #[inline(always)]
    pub const fn risr(self) -> crate::common::Reg<regs::Risr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "masked interrupt status register."]
    #[inline(always)]
    pub const fn misr(self) -> crate::common::Reg<regs::Misr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Key registers (KxLR/KxRR)."]
    #[inline(always)]
    pub const fn key(self, n: usize) -> Key {
        assert!(n < 4usize);
        unsafe { Key::from_ptr(self.ptr.wrapping_add(0x20usize + n * 8usize) as _) }
    }
    #[doc = "Initialization vector registers (IVxLR/IVxRR)."]
    #[inline(always)]
    pub const fn init(self, n: usize) -> Init {
        assert!(n < 2usize);
        unsafe { Init::from_ptr(self.ptr.wrapping_add(0x40usize + n * 8usize) as _) }
    }
    #[doc = "context swap register."]
    #[inline(always)]
    pub const fn csgcmccmr(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize + n * 4usize) as _) }
    }
    #[doc = "context swap register."]
    #[inline(always)]
    pub const fn csgcmr(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize + n * 4usize) as _) }
    }
}
#[doc = "Initialization vector registers (IVxLR/IVxRR)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Init {
    ptr: *mut u8,
}
unsafe impl Send for Init {}
unsafe impl Sync for Init {}
impl Init {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "initialization vector registers."]
    #[inline(always)]
    pub const fn ivlr(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "initialization vector registers."]
    #[inline(always)]
    pub const fn ivrr(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
}
#[doc = "Key registers (KxLR/KxRR)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Key {
    ptr: *mut u8,
}
unsafe impl Send for Key {}
unsafe impl Sync for Key {}
impl Key {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "key registers."]
    #[inline(always)]
    pub const fn klr(self) -> crate::common::Reg<u32, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "key registers."]
    #[inline(always)]
    pub const fn krr(self) -> crate::common::Reg<u32, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
}
pub mod regs {
    #[doc = "control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Algorithm direction."]
        #[must_use]
        #[inline(always)]
        pub const fn algodir(&self) -> super::vals::Algodir {
            let val = (self.0 >> 2usize) & 0x01;
            super::vals::Algodir::from_bits(val as u8)
        }
        #[doc = "Algorithm direction."]
        #[inline(always)]
        pub const fn set_algodir(&mut self, val: super::vals::Algodir) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
        }
        #[doc = "Algorithm mode (ALGOMODE\\[2:0\\]
in bits 5:3, ALGOMODE\\[3\\]
in bit 19)."]
        #[must_use]
        #[inline(always)]
        pub const fn algomode(&self) -> super::vals::Algomode {
            let mut val = 0;
            val += (((self.0 >> 3usize) & 0x07) << 0usize);
            val += (((self.0 >> 19usize) & 0x01) << 3usize);
            super::vals::Algomode::from_bits(val as u8)
        }
        #[doc = "Algorithm mode (ALGOMODE\\[2:0\\]
in bits 5:3, ALGOMODE\\[3\\]
in bit 19)."]
        #[inline(always)]
        pub const fn set_algomode(&mut self, val: super::vals::Algomode) {
            self.0 = (self.0 & !(0x07 << 3usize)) | (((val.to_bits() as u32 >> 0usize) & 0x07) << 3usize);
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val.to_bits() as u32 >> 3usize) & 0x01) << 19usize);
        }
        #[doc = "Data type selection."]
        #[must_use]
        #[inline(always)]
        pub const fn datatype(&self) -> super::vals::Datatype {
            let val = (self.0 >> 6usize) & 0x03;
            super::vals::Datatype::from_bits(val as u8)
        }
        #[doc = "Data type selection."]
        #[inline(always)]
        pub const fn set_datatype(&mut self, val: super::vals::Datatype) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
        }
        #[doc = "Key size selection (AES mode only)."]
        #[must_use]
        #[inline(always)]
        pub const fn keysize(&self) -> super::vals::Keysize {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Keysize::from_bits(val as u8)
        }
        #[doc = "Key size selection (AES mode only)."]
        #[inline(always)]
        pub const fn set_keysize(&mut self, val: super::vals::Keysize) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "FIFO flush."]
        #[must_use]
        #[inline(always)]
        pub const fn fflush(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "FIFO flush."]
        #[inline(always)]
        pub const fn set_fflush(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Cryptographic processor enable."]
        #[must_use]
        #[inline(always)]
        pub const fn crypen(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Cryptographic processor enable."]
        #[inline(always)]
        pub const fn set_crypen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "GCM or CCM phase selection."]
        #[must_use]
        #[inline(always)]
        pub const fn gcm_ccmph(&self) -> super::vals::GcmCcmph {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::GcmCcmph::from_bits(val as u8)
        }
        #[doc = "GCM or CCM phase selection."]
        #[inline(always)]
        pub const fn set_gcm_ccmph(&mut self, val: super::vals::GcmCcmph) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "Number of Padding Bytes in Last Block of payload. RM0433 (STM32H742/743/750/753) documents these bits as reserved; RM0399/RM0455/RM0468 document them."]
        #[must_use]
        #[inline(always)]
        pub const fn npblb(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x0f;
            val as u8
        }
        #[doc = "Number of Padding Bytes in Last Block of payload. RM0433 (STM32H742/743/750/753) documents these bits as reserved; RM0399/RM0455/RM0468 document them."]
        #[inline(always)]
        pub const fn set_npblb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 20usize)) | (((val as u32) & 0x0f) << 20usize);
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
                .field("algodir", &self.algodir())
                .field("algomode", &self.algomode())
                .field("datatype", &self.datatype())
                .field("keysize", &self.keysize())
                .field("fflush", &self.fflush())
                .field("crypen", &self.crypen())
                .field("gcm_ccmph", &self.gcm_ccmph())
                .field("npblb", &self.npblb())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ algodir: {:?}, algomode: {:?}, datatype: {:?}, keysize: {:?}, fflush: {=bool:?}, crypen: {=bool:?}, gcm_ccmph: {:?}, npblb: {=u8:?} }}",
                self.algodir(),
                self.algomode(),
                self.datatype(),
                self.keysize(),
                self.fflush(),
                self.crypen(),
                self.gcm_ccmph(),
                self.npblb()
            )
        }
    }
    #[doc = "DMA control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dmacr(pub u32);
    impl Dmacr {
        #[doc = "DMA input enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dien(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DMA input enable."]
        #[inline(always)]
        pub const fn set_dien(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "DMA output enable."]
        #[must_use]
        #[inline(always)]
        pub const fn doen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "DMA output enable."]
        #[inline(always)]
        pub const fn set_doen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Dmacr {
        #[inline(always)]
        fn default() -> Dmacr {
            Dmacr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dmacr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dmacr")
                .field("dien", &self.dien())
                .field("doen", &self.doen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dmacr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dmacr {{ dien: {=bool:?}, doen: {=bool:?} }}",
                self.dien(),
                self.doen()
            )
        }
    }
    #[doc = "interrupt mask set/clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Imscr(pub u32);
    impl Imscr {
        #[doc = "Input FIFO service interrupt mask."]
        #[must_use]
        #[inline(always)]
        pub const fn inim(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Input FIFO service interrupt mask."]
        #[inline(always)]
        pub const fn set_inim(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Output FIFO service interrupt mask."]
        #[must_use]
        #[inline(always)]
        pub const fn outim(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Output FIFO service interrupt mask."]
        #[inline(always)]
        pub const fn set_outim(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Imscr {
        #[inline(always)]
        fn default() -> Imscr {
            Imscr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Imscr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Imscr")
                .field("inim", &self.inim())
                .field("outim", &self.outim())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Imscr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Imscr {{ inim: {=bool:?}, outim: {=bool:?} }}",
                self.inim(),
                self.outim()
            )
        }
    }
    #[doc = "masked interrupt status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Misr(pub u32);
    impl Misr {
        #[doc = "Input FIFO service masked interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn inmis(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Input FIFO service masked interrupt status."]
        #[inline(always)]
        pub const fn set_inmis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Output FIFO service masked interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn outmis(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Output FIFO service masked interrupt status."]
        #[inline(always)]
        pub const fn set_outmis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Misr {
        #[inline(always)]
        fn default() -> Misr {
            Misr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Misr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Misr")
                .field("inmis", &self.inmis())
                .field("outmis", &self.outmis())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Misr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Misr {{ inmis: {=bool:?}, outmis: {=bool:?} }}",
                self.inmis(),
                self.outmis()
            )
        }
    }
    #[doc = "raw interrupt status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Risr(pub u32);
    impl Risr {
        #[doc = "Input FIFO service raw interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn inris(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Input FIFO service raw interrupt status."]
        #[inline(always)]
        pub const fn set_inris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Output FIFO service raw interrupt status."]
        #[must_use]
        #[inline(always)]
        pub const fn outris(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Output FIFO service raw interrupt status."]
        #[inline(always)]
        pub const fn set_outris(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Risr {
        #[inline(always)]
        fn default() -> Risr {
            Risr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Risr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Risr")
                .field("inris", &self.inris())
                .field("outris", &self.outris())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Risr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Risr {{ inris: {=bool:?}, outris: {=bool:?} }}",
                self.inris(),
                self.outris()
            )
        }
    }
    #[doc = "status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "Input FIFO empty."]
        #[must_use]
        #[inline(always)]
        pub const fn ifem(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Input FIFO empty."]
        #[inline(always)]
        pub const fn set_ifem(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Input FIFO not full."]
        #[must_use]
        #[inline(always)]
        pub const fn ifnf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Input FIFO not full."]
        #[inline(always)]
        pub const fn set_ifnf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Output FIFO not empty."]
        #[must_use]
        #[inline(always)]
        pub const fn ofne(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Output FIFO not empty."]
        #[inline(always)]
        pub const fn set_ofne(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Output FIFO full."]
        #[must_use]
        #[inline(always)]
        pub const fn offu(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Output FIFO full."]
        #[inline(always)]
        pub const fn set_offu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Busy bit."]
        #[must_use]
        #[inline(always)]
        pub const fn busy(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Busy bit."]
        #[inline(always)]
        pub const fn set_busy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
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
                .field("ifem", &self.ifem())
                .field("ifnf", &self.ifnf())
                .field("ofne", &self.ofne())
                .field("offu", &self.offu())
                .field("busy", &self.busy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ ifem: {=bool:?}, ifnf: {=bool:?}, ofne: {=bool:?}, offu: {=bool:?}, busy: {=bool:?} }}",
                self.ifem(),
                self.ifnf(),
                self.ofne(),
                self.offu(),
                self.busy()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Algodir {
        #[doc = "Encryption."]
        Encryption = 0x0,
        #[doc = "Decryption."]
        Decryption = 0x01,
    }
    impl Algodir {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Algodir {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Algodir {
        #[inline(always)]
        fn from(val: u8) -> Algodir {
            Algodir::from_bits(val)
        }
    }
    impl From<Algodir> for u8 {
        #[inline(always)]
        fn from(val: Algodir) -> u8 {
            Algodir::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Algomode {
        #[doc = "Triple-DES electronic codebook."]
        TdesEcb = 0x0,
        #[doc = "Triple-DES cipher block chaining."]
        TdesCbc = 0x01,
        #[doc = "Simple DES electronic codebook."]
        DesEcb = 0x02,
        #[doc = "Simple DES cipher block chaining."]
        DesCbc = 0x03,
        #[doc = "AES electronic codebook."]
        AesEcb = 0x04,
        #[doc = "AES cipher block chaining."]
        AesCbc = 0x05,
        #[doc = "AES counter mode."]
        AesCtr = 0x06,
        #[doc = "AES key preparation for ECB or CBC decryption."]
        AesKey = 0x07,
        #[doc = "AES Galois counter mode (GCM) and Galois message authentication code (GMAC)."]
        AesGcm = 0x08,
        #[doc = "AES counter with CBC-MAC (CCM)."]
        AesCcm = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Algomode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Algomode {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Algomode {
        #[inline(always)]
        fn from(val: u8) -> Algomode {
            Algomode::from_bits(val)
        }
    }
    impl From<Algomode> for u8 {
        #[inline(always)]
        fn from(val: Algomode) -> u8 {
            Algomode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Datatype {
        #[doc = "No swapping (32-bit data)."]
        None = 0x0,
        #[doc = "Half-word swapping (16-bit data)."]
        HalfWord = 0x01,
        #[doc = "Byte swapping (8-bit data)."]
        Byte = 0x02,
        #[doc = "Bit-level swapping."]
        Bit = 0x03,
    }
    impl Datatype {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Datatype {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Datatype {
        #[inline(always)]
        fn from(val: u8) -> Datatype {
            Datatype::from_bits(val)
        }
    }
    impl From<Datatype> for u8 {
        #[inline(always)]
        fn from(val: Datatype) -> u8 {
            Datatype::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum GcmCcmph {
        #[doc = "Initialization phase."]
        InitPhase = 0x0,
        #[doc = "Header phase."]
        HeaderPhase = 0x01,
        #[doc = "Payload phase."]
        PayloadPhase = 0x02,
        #[doc = "Final phase."]
        FinalPhase = 0x03,
    }
    impl GcmCcmph {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> GcmCcmph {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for GcmCcmph {
        #[inline(always)]
        fn from(val: u8) -> GcmCcmph {
            GcmCcmph::from_bits(val)
        }
    }
    impl From<GcmCcmph> for u8 {
        #[inline(always)]
        fn from(val: GcmCcmph) -> u8 {
            GcmCcmph::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Keysize {
        #[doc = "128-bit key."]
        Bits128 = 0x0,
        #[doc = "192-bit key."]
        Bits192 = 0x01,
        #[doc = "256-bit key."]
        Bits256 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Keysize {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Keysize {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Keysize {
        #[inline(always)]
        fn from(val: u8) -> Keysize {
            Keysize::from_bits(val)
        }
    }
    impl From<Keysize> for u8 {
        #[inline(always)]
        fn from(val: Keysize) -> u8 {
            Keysize::to_bits(val)
        }
    }
}
