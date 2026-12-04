#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Touch sensing controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tsc {
    ptr: *mut u8,
}
unsafe impl Send for Tsc {}
unsafe impl Sync for Tsc {}
impl Tsc {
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
    #[doc = "interrupt enable register."]
    #[inline(always)]
    pub const fn ier(self) -> crate::common::Reg<regs::Ier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "interrupt clear register."]
    #[inline(always)]
    pub const fn icr(self) -> crate::common::Reg<regs::Icr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "interrupt status register."]
    #[inline(always)]
    pub const fn isr(self) -> crate::common::Reg<regs::Isr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "I/O hysteresis control register."]
    #[inline(always)]
    pub const fn iohcr(self) -> crate::common::Reg<regs::Iohcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "I/O analog switch control register."]
    #[inline(always)]
    pub const fn ioascr(self) -> crate::common::Reg<regs::Ioascr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "I/O sampling control register."]
    #[inline(always)]
    pub const fn ioscr(self) -> crate::common::Reg<regs::Ioscr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "I/O channel control register."]
    #[inline(always)]
    pub const fn ioccr(self) -> crate::common::Reg<regs::Ioccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "I/O group control status register."]
    #[inline(always)]
    pub const fn iogcsr(self) -> crate::common::Reg<regs::Iogcsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "I/O group x counter register."]
    #[inline(always)]
    pub const fn iogcr(self, n: usize) -> crate::common::Reg<regs::Iogcr, crate::common::R> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize + n * 4usize) as _) }
    }
}
pub mod regs {
    #[doc = "control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Touch sensing controller enable."]
        #[must_use]
        #[inline(always)]
        pub const fn tsce(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Touch sensing controller enable."]
        #[inline(always)]
        pub const fn set_tsce(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Start a new acquisition."]
        #[must_use]
        #[inline(always)]
        pub const fn start(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Start a new acquisition."]
        #[inline(always)]
        pub const fn set_start(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Acquisition mode."]
        #[must_use]
        #[inline(always)]
        pub const fn am(&self) -> super::vals::Am {
            let val = (self.0 >> 2usize) & 0x01;
            super::vals::Am::from_bits(val as u8)
        }
        #[doc = "Acquisition mode."]
        #[inline(always)]
        pub const fn set_am(&mut self, val: super::vals::Am) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
        }
        #[doc = "Synchronization pin polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn syncpol(&self) -> super::vals::Syncpol {
            let val = (self.0 >> 3usize) & 0x01;
            super::vals::Syncpol::from_bits(val as u8)
        }
        #[doc = "Synchronization pin polarity."]
        #[inline(always)]
        pub const fn set_syncpol(&mut self, val: super::vals::Syncpol) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
        }
        #[doc = "I/O Default mode."]
        #[must_use]
        #[inline(always)]
        pub const fn iodef(&self) -> super::vals::Iodef {
            let val = (self.0 >> 4usize) & 0x01;
            super::vals::Iodef::from_bits(val as u8)
        }
        #[doc = "I/O Default mode."]
        #[inline(always)]
        pub const fn set_iodef(&mut self, val: super::vals::Iodef) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val.to_bits() as u32) & 0x01) << 4usize);
        }
        #[doc = "Max count value."]
        #[must_use]
        #[inline(always)]
        pub const fn mcv(&self) -> super::vals::Mcv {
            let val = (self.0 >> 5usize) & 0x07;
            super::vals::Mcv::from_bits(val as u8)
        }
        #[doc = "Max count value."]
        #[inline(always)]
        pub const fn set_mcv(&mut self, val: super::vals::Mcv) {
            self.0 = (self.0 & !(0x07 << 5usize)) | (((val.to_bits() as u32) & 0x07) << 5usize);
        }
        #[doc = "Pulse generator prescaler."]
        #[must_use]
        #[inline(always)]
        pub const fn pgpsc(&self) -> super::vals::Pgpsc {
            let val = (self.0 >> 12usize) & 0x07;
            super::vals::Pgpsc::from_bits(val as u8)
        }
        #[doc = "Pulse generator prescaler."]
        #[inline(always)]
        pub const fn set_pgpsc(&mut self, val: super::vals::Pgpsc) {
            self.0 = (self.0 & !(0x07 << 12usize)) | (((val.to_bits() as u32) & 0x07) << 12usize);
        }
        #[doc = "Spread spectrum prescaler."]
        #[must_use]
        #[inline(always)]
        pub const fn sspsc(&self) -> super::vals::Sspsc {
            let val = (self.0 >> 15usize) & 0x01;
            super::vals::Sspsc::from_bits(val as u8)
        }
        #[doc = "Spread spectrum prescaler."]
        #[inline(always)]
        pub const fn set_sspsc(&mut self, val: super::vals::Sspsc) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val.to_bits() as u32) & 0x01) << 15usize);
        }
        #[doc = "Spread spectrum enable."]
        #[must_use]
        #[inline(always)]
        pub const fn sse(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Spread spectrum enable."]
        #[inline(always)]
        pub const fn set_sse(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Spread spectrum deviation."]
        #[must_use]
        #[inline(always)]
        pub const fn ssd(&self) -> u8 {
            let val = (self.0 >> 17usize) & 0x7f;
            val as u8
        }
        #[doc = "Spread spectrum deviation."]
        #[inline(always)]
        pub const fn set_ssd(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 17usize)) | (((val as u32) & 0x7f) << 17usize);
        }
        #[doc = "Charge transfer pulse low."]
        #[must_use]
        #[inline(always)]
        pub const fn ctpl(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x0f;
            val as u8
        }
        #[doc = "Charge transfer pulse low."]
        #[inline(always)]
        pub const fn set_ctpl(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 24usize)) | (((val as u32) & 0x0f) << 24usize);
        }
        #[doc = "Charge transfer pulse high."]
        #[must_use]
        #[inline(always)]
        pub const fn ctph(&self) -> u8 {
            let val = (self.0 >> 28usize) & 0x0f;
            val as u8
        }
        #[doc = "Charge transfer pulse high."]
        #[inline(always)]
        pub const fn set_ctph(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 28usize)) | (((val as u32) & 0x0f) << 28usize);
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
                .field("tsce", &self.tsce())
                .field("start", &self.start())
                .field("am", &self.am())
                .field("syncpol", &self.syncpol())
                .field("iodef", &self.iodef())
                .field("mcv", &self.mcv())
                .field("pgpsc", &self.pgpsc())
                .field("sspsc", &self.sspsc())
                .field("sse", &self.sse())
                .field("ssd", &self.ssd())
                .field("ctpl", &self.ctpl())
                .field("ctph", &self.ctph())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ tsce: {=bool:?}, start: {=bool:?}, am: {:?}, syncpol: {:?}, iodef: {:?}, mcv: {:?}, pgpsc: {:?}, sspsc: {:?}, sse: {=bool:?}, ssd: {=u8:?}, ctpl: {=u8:?}, ctph: {=u8:?} }}",
                self.tsce(),
                self.start(),
                self.am(),
                self.syncpol(),
                self.iodef(),
                self.mcv(),
                self.pgpsc(),
                self.sspsc(),
                self.sse(),
                self.ssd(),
                self.ctpl(),
                self.ctph()
            )
        }
    }
    #[doc = "interrupt clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Icr(pub u32);
    impl Icr {
        #[doc = "End of acquisition interrupt clear."]
        #[must_use]
        #[inline(always)]
        pub const fn eoaic(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "End of acquisition interrupt clear."]
        #[inline(always)]
        pub const fn set_eoaic(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Max count error interrupt clear."]
        #[must_use]
        #[inline(always)]
        pub const fn mceic(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Max count error interrupt clear."]
        #[inline(always)]
        pub const fn set_mceic(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Icr {
        #[inline(always)]
        fn default() -> Icr {
            Icr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Icr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Icr")
                .field("eoaic", &self.eoaic())
                .field("mceic", &self.mceic())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Icr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Icr {{ eoaic: {=bool:?}, mceic: {=bool:?} }}",
                self.eoaic(),
                self.mceic()
            )
        }
    }
    #[doc = "interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ier(pub u32);
    impl Ier {
        #[doc = "End of acquisition interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn eoaie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "End of acquisition interrupt enable."]
        #[inline(always)]
        pub const fn set_eoaie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Max count error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn mceie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Max count error interrupt enable."]
        #[inline(always)]
        pub const fn set_mceie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Ier {
        #[inline(always)]
        fn default() -> Ier {
            Ier(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ier {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ier")
                .field("eoaie", &self.eoaie())
                .field("mceie", &self.mceie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ier {{ eoaie: {=bool:?}, mceie: {=bool:?} }}",
                self.eoaie(),
                self.mceie()
            )
        }
    }
    #[doc = "I/O analog switch control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ioascr(pub u32);
    impl Ioascr {
        #[doc = "Gx_IOy analog switch enable. Index is 4*(x-1) + (y-1) for group x = 1..8, I/O y = 1..4."]
        #[must_use]
        #[inline(always)]
        pub const fn io(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Gx_IOy analog switch enable. Index is 4*(x-1) + (y-1) for group x = 1..8, I/O y = 1..4."]
        #[inline(always)]
        pub const fn set_io(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Ioascr {
        #[inline(always)]
        fn default() -> Ioascr {
            Ioascr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ioascr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ioascr")
                .field("io[0]", &self.io(0usize))
                .field("io[1]", &self.io(1usize))
                .field("io[2]", &self.io(2usize))
                .field("io[3]", &self.io(3usize))
                .field("io[4]", &self.io(4usize))
                .field("io[5]", &self.io(5usize))
                .field("io[6]", &self.io(6usize))
                .field("io[7]", &self.io(7usize))
                .field("io[8]", &self.io(8usize))
                .field("io[9]", &self.io(9usize))
                .field("io[10]", &self.io(10usize))
                .field("io[11]", &self.io(11usize))
                .field("io[12]", &self.io(12usize))
                .field("io[13]", &self.io(13usize))
                .field("io[14]", &self.io(14usize))
                .field("io[15]", &self.io(15usize))
                .field("io[16]", &self.io(16usize))
                .field("io[17]", &self.io(17usize))
                .field("io[18]", &self.io(18usize))
                .field("io[19]", &self.io(19usize))
                .field("io[20]", &self.io(20usize))
                .field("io[21]", &self.io(21usize))
                .field("io[22]", &self.io(22usize))
                .field("io[23]", &self.io(23usize))
                .field("io[24]", &self.io(24usize))
                .field("io[25]", &self.io(25usize))
                .field("io[26]", &self.io(26usize))
                .field("io[27]", &self.io(27usize))
                .field("io[28]", &self.io(28usize))
                .field("io[29]", &self.io(29usize))
                .field("io[30]", &self.io(30usize))
                .field("io[31]", &self.io(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ioascr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ioascr {{ io[0]: {=bool:?}, io[1]: {=bool:?}, io[2]: {=bool:?}, io[3]: {=bool:?}, io[4]: {=bool:?}, io[5]: {=bool:?}, io[6]: {=bool:?}, io[7]: {=bool:?}, io[8]: {=bool:?}, io[9]: {=bool:?}, io[10]: {=bool:?}, io[11]: {=bool:?}, io[12]: {=bool:?}, io[13]: {=bool:?}, io[14]: {=bool:?}, io[15]: {=bool:?}, io[16]: {=bool:?}, io[17]: {=bool:?}, io[18]: {=bool:?}, io[19]: {=bool:?}, io[20]: {=bool:?}, io[21]: {=bool:?}, io[22]: {=bool:?}, io[23]: {=bool:?}, io[24]: {=bool:?}, io[25]: {=bool:?}, io[26]: {=bool:?}, io[27]: {=bool:?}, io[28]: {=bool:?}, io[29]: {=bool:?}, io[30]: {=bool:?}, io[31]: {=bool:?} }}",
                self.io(0usize),
                self.io(1usize),
                self.io(2usize),
                self.io(3usize),
                self.io(4usize),
                self.io(5usize),
                self.io(6usize),
                self.io(7usize),
                self.io(8usize),
                self.io(9usize),
                self.io(10usize),
                self.io(11usize),
                self.io(12usize),
                self.io(13usize),
                self.io(14usize),
                self.io(15usize),
                self.io(16usize),
                self.io(17usize),
                self.io(18usize),
                self.io(19usize),
                self.io(20usize),
                self.io(21usize),
                self.io(22usize),
                self.io(23usize),
                self.io(24usize),
                self.io(25usize),
                self.io(26usize),
                self.io(27usize),
                self.io(28usize),
                self.io(29usize),
                self.io(30usize),
                self.io(31usize)
            )
        }
    }
    #[doc = "I/O channel control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ioccr(pub u32);
    impl Ioccr {
        #[doc = "Gx_IOy channel mode. Index is 4*(x-1) + (y-1) for group x = 1..8, I/O y = 1..4."]
        #[must_use]
        #[inline(always)]
        pub const fn io(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Gx_IOy channel mode. Index is 4*(x-1) + (y-1) for group x = 1..8, I/O y = 1..4."]
        #[inline(always)]
        pub const fn set_io(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Ioccr {
        #[inline(always)]
        fn default() -> Ioccr {
            Ioccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ioccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ioccr")
                .field("io[0]", &self.io(0usize))
                .field("io[1]", &self.io(1usize))
                .field("io[2]", &self.io(2usize))
                .field("io[3]", &self.io(3usize))
                .field("io[4]", &self.io(4usize))
                .field("io[5]", &self.io(5usize))
                .field("io[6]", &self.io(6usize))
                .field("io[7]", &self.io(7usize))
                .field("io[8]", &self.io(8usize))
                .field("io[9]", &self.io(9usize))
                .field("io[10]", &self.io(10usize))
                .field("io[11]", &self.io(11usize))
                .field("io[12]", &self.io(12usize))
                .field("io[13]", &self.io(13usize))
                .field("io[14]", &self.io(14usize))
                .field("io[15]", &self.io(15usize))
                .field("io[16]", &self.io(16usize))
                .field("io[17]", &self.io(17usize))
                .field("io[18]", &self.io(18usize))
                .field("io[19]", &self.io(19usize))
                .field("io[20]", &self.io(20usize))
                .field("io[21]", &self.io(21usize))
                .field("io[22]", &self.io(22usize))
                .field("io[23]", &self.io(23usize))
                .field("io[24]", &self.io(24usize))
                .field("io[25]", &self.io(25usize))
                .field("io[26]", &self.io(26usize))
                .field("io[27]", &self.io(27usize))
                .field("io[28]", &self.io(28usize))
                .field("io[29]", &self.io(29usize))
                .field("io[30]", &self.io(30usize))
                .field("io[31]", &self.io(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ioccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ioccr {{ io[0]: {=bool:?}, io[1]: {=bool:?}, io[2]: {=bool:?}, io[3]: {=bool:?}, io[4]: {=bool:?}, io[5]: {=bool:?}, io[6]: {=bool:?}, io[7]: {=bool:?}, io[8]: {=bool:?}, io[9]: {=bool:?}, io[10]: {=bool:?}, io[11]: {=bool:?}, io[12]: {=bool:?}, io[13]: {=bool:?}, io[14]: {=bool:?}, io[15]: {=bool:?}, io[16]: {=bool:?}, io[17]: {=bool:?}, io[18]: {=bool:?}, io[19]: {=bool:?}, io[20]: {=bool:?}, io[21]: {=bool:?}, io[22]: {=bool:?}, io[23]: {=bool:?}, io[24]: {=bool:?}, io[25]: {=bool:?}, io[26]: {=bool:?}, io[27]: {=bool:?}, io[28]: {=bool:?}, io[29]: {=bool:?}, io[30]: {=bool:?}, io[31]: {=bool:?} }}",
                self.io(0usize),
                self.io(1usize),
                self.io(2usize),
                self.io(3usize),
                self.io(4usize),
                self.io(5usize),
                self.io(6usize),
                self.io(7usize),
                self.io(8usize),
                self.io(9usize),
                self.io(10usize),
                self.io(11usize),
                self.io(12usize),
                self.io(13usize),
                self.io(14usize),
                self.io(15usize),
                self.io(16usize),
                self.io(17usize),
                self.io(18usize),
                self.io(19usize),
                self.io(20usize),
                self.io(21usize),
                self.io(22usize),
                self.io(23usize),
                self.io(24usize),
                self.io(25usize),
                self.io(26usize),
                self.io(27usize),
                self.io(28usize),
                self.io(29usize),
                self.io(30usize),
                self.io(31usize)
            )
        }
    }
    #[doc = "I/O group x counter register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Iogcr(pub u32);
    impl Iogcr {
        #[doc = "Counter value."]
        #[must_use]
        #[inline(always)]
        pub const fn cnt(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x3fff;
            val as u16
        }
        #[doc = "Counter value."]
        #[inline(always)]
        pub const fn set_cnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 0usize)) | (((val as u32) & 0x3fff) << 0usize);
        }
    }
    impl Default for Iogcr {
        #[inline(always)]
        fn default() -> Iogcr {
            Iogcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Iogcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Iogcr").field("cnt", &self.cnt()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Iogcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Iogcr {{ cnt: {=u16:?} }}", self.cnt())
        }
    }
    #[doc = "I/O group control status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Iogcsr(pub u32);
    impl Iogcsr {
        #[doc = "Analog I/O group x enable. Index is x-1 for group x = 1..8."]
        #[must_use]
        #[inline(always)]
        pub const fn ge(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Analog I/O group x enable. Index is x-1 for group x = 1..8."]
        #[inline(always)]
        pub const fn set_ge(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Analog I/O group x status. Index is x-1 for group x = 1..8."]
        #[must_use]
        #[inline(always)]
        pub const fn gs(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Analog I/O group x status. Index is x-1 for group x = 1..8."]
        #[inline(always)]
        pub const fn set_gs(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Iogcsr {
        #[inline(always)]
        fn default() -> Iogcsr {
            Iogcsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Iogcsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Iogcsr")
                .field("ge[0]", &self.ge(0usize))
                .field("ge[1]", &self.ge(1usize))
                .field("ge[2]", &self.ge(2usize))
                .field("ge[3]", &self.ge(3usize))
                .field("ge[4]", &self.ge(4usize))
                .field("ge[5]", &self.ge(5usize))
                .field("ge[6]", &self.ge(6usize))
                .field("ge[7]", &self.ge(7usize))
                .field("gs[0]", &self.gs(0usize))
                .field("gs[1]", &self.gs(1usize))
                .field("gs[2]", &self.gs(2usize))
                .field("gs[3]", &self.gs(3usize))
                .field("gs[4]", &self.gs(4usize))
                .field("gs[5]", &self.gs(5usize))
                .field("gs[6]", &self.gs(6usize))
                .field("gs[7]", &self.gs(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Iogcsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Iogcsr {{ ge[0]: {=bool:?}, ge[1]: {=bool:?}, ge[2]: {=bool:?}, ge[3]: {=bool:?}, ge[4]: {=bool:?}, ge[5]: {=bool:?}, ge[6]: {=bool:?}, ge[7]: {=bool:?}, gs[0]: {=bool:?}, gs[1]: {=bool:?}, gs[2]: {=bool:?}, gs[3]: {=bool:?}, gs[4]: {=bool:?}, gs[5]: {=bool:?}, gs[6]: {=bool:?}, gs[7]: {=bool:?} }}",
                self.ge(0usize),
                self.ge(1usize),
                self.ge(2usize),
                self.ge(3usize),
                self.ge(4usize),
                self.ge(5usize),
                self.ge(6usize),
                self.ge(7usize),
                self.gs(0usize),
                self.gs(1usize),
                self.gs(2usize),
                self.gs(3usize),
                self.gs(4usize),
                self.gs(5usize),
                self.gs(6usize),
                self.gs(7usize)
            )
        }
    }
    #[doc = "I/O hysteresis control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Iohcr(pub u32);
    impl Iohcr {
        #[doc = "Gx_IOy Schmitt trigger hysteresis mode. Index is 4*(x-1) + (y-1) for group x = 1..8, I/O y = 1..4."]
        #[must_use]
        #[inline(always)]
        pub const fn io(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Gx_IOy Schmitt trigger hysteresis mode. Index is 4*(x-1) + (y-1) for group x = 1..8, I/O y = 1..4."]
        #[inline(always)]
        pub const fn set_io(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Iohcr {
        #[inline(always)]
        fn default() -> Iohcr {
            Iohcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Iohcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Iohcr")
                .field("io[0]", &self.io(0usize))
                .field("io[1]", &self.io(1usize))
                .field("io[2]", &self.io(2usize))
                .field("io[3]", &self.io(3usize))
                .field("io[4]", &self.io(4usize))
                .field("io[5]", &self.io(5usize))
                .field("io[6]", &self.io(6usize))
                .field("io[7]", &self.io(7usize))
                .field("io[8]", &self.io(8usize))
                .field("io[9]", &self.io(9usize))
                .field("io[10]", &self.io(10usize))
                .field("io[11]", &self.io(11usize))
                .field("io[12]", &self.io(12usize))
                .field("io[13]", &self.io(13usize))
                .field("io[14]", &self.io(14usize))
                .field("io[15]", &self.io(15usize))
                .field("io[16]", &self.io(16usize))
                .field("io[17]", &self.io(17usize))
                .field("io[18]", &self.io(18usize))
                .field("io[19]", &self.io(19usize))
                .field("io[20]", &self.io(20usize))
                .field("io[21]", &self.io(21usize))
                .field("io[22]", &self.io(22usize))
                .field("io[23]", &self.io(23usize))
                .field("io[24]", &self.io(24usize))
                .field("io[25]", &self.io(25usize))
                .field("io[26]", &self.io(26usize))
                .field("io[27]", &self.io(27usize))
                .field("io[28]", &self.io(28usize))
                .field("io[29]", &self.io(29usize))
                .field("io[30]", &self.io(30usize))
                .field("io[31]", &self.io(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Iohcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Iohcr {{ io[0]: {=bool:?}, io[1]: {=bool:?}, io[2]: {=bool:?}, io[3]: {=bool:?}, io[4]: {=bool:?}, io[5]: {=bool:?}, io[6]: {=bool:?}, io[7]: {=bool:?}, io[8]: {=bool:?}, io[9]: {=bool:?}, io[10]: {=bool:?}, io[11]: {=bool:?}, io[12]: {=bool:?}, io[13]: {=bool:?}, io[14]: {=bool:?}, io[15]: {=bool:?}, io[16]: {=bool:?}, io[17]: {=bool:?}, io[18]: {=bool:?}, io[19]: {=bool:?}, io[20]: {=bool:?}, io[21]: {=bool:?}, io[22]: {=bool:?}, io[23]: {=bool:?}, io[24]: {=bool:?}, io[25]: {=bool:?}, io[26]: {=bool:?}, io[27]: {=bool:?}, io[28]: {=bool:?}, io[29]: {=bool:?}, io[30]: {=bool:?}, io[31]: {=bool:?} }}",
                self.io(0usize),
                self.io(1usize),
                self.io(2usize),
                self.io(3usize),
                self.io(4usize),
                self.io(5usize),
                self.io(6usize),
                self.io(7usize),
                self.io(8usize),
                self.io(9usize),
                self.io(10usize),
                self.io(11usize),
                self.io(12usize),
                self.io(13usize),
                self.io(14usize),
                self.io(15usize),
                self.io(16usize),
                self.io(17usize),
                self.io(18usize),
                self.io(19usize),
                self.io(20usize),
                self.io(21usize),
                self.io(22usize),
                self.io(23usize),
                self.io(24usize),
                self.io(25usize),
                self.io(26usize),
                self.io(27usize),
                self.io(28usize),
                self.io(29usize),
                self.io(30usize),
                self.io(31usize)
            )
        }
    }
    #[doc = "I/O sampling control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ioscr(pub u32);
    impl Ioscr {
        #[doc = "Gx_IOy sampling mode. Index is 4*(x-1) + (y-1) for group x = 1..8, I/O y = 1..4."]
        #[must_use]
        #[inline(always)]
        pub const fn io(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Gx_IOy sampling mode. Index is 4*(x-1) + (y-1) for group x = 1..8, I/O y = 1..4."]
        #[inline(always)]
        pub const fn set_io(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Ioscr {
        #[inline(always)]
        fn default() -> Ioscr {
            Ioscr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ioscr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ioscr")
                .field("io[0]", &self.io(0usize))
                .field("io[1]", &self.io(1usize))
                .field("io[2]", &self.io(2usize))
                .field("io[3]", &self.io(3usize))
                .field("io[4]", &self.io(4usize))
                .field("io[5]", &self.io(5usize))
                .field("io[6]", &self.io(6usize))
                .field("io[7]", &self.io(7usize))
                .field("io[8]", &self.io(8usize))
                .field("io[9]", &self.io(9usize))
                .field("io[10]", &self.io(10usize))
                .field("io[11]", &self.io(11usize))
                .field("io[12]", &self.io(12usize))
                .field("io[13]", &self.io(13usize))
                .field("io[14]", &self.io(14usize))
                .field("io[15]", &self.io(15usize))
                .field("io[16]", &self.io(16usize))
                .field("io[17]", &self.io(17usize))
                .field("io[18]", &self.io(18usize))
                .field("io[19]", &self.io(19usize))
                .field("io[20]", &self.io(20usize))
                .field("io[21]", &self.io(21usize))
                .field("io[22]", &self.io(22usize))
                .field("io[23]", &self.io(23usize))
                .field("io[24]", &self.io(24usize))
                .field("io[25]", &self.io(25usize))
                .field("io[26]", &self.io(26usize))
                .field("io[27]", &self.io(27usize))
                .field("io[28]", &self.io(28usize))
                .field("io[29]", &self.io(29usize))
                .field("io[30]", &self.io(30usize))
                .field("io[31]", &self.io(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ioscr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ioscr {{ io[0]: {=bool:?}, io[1]: {=bool:?}, io[2]: {=bool:?}, io[3]: {=bool:?}, io[4]: {=bool:?}, io[5]: {=bool:?}, io[6]: {=bool:?}, io[7]: {=bool:?}, io[8]: {=bool:?}, io[9]: {=bool:?}, io[10]: {=bool:?}, io[11]: {=bool:?}, io[12]: {=bool:?}, io[13]: {=bool:?}, io[14]: {=bool:?}, io[15]: {=bool:?}, io[16]: {=bool:?}, io[17]: {=bool:?}, io[18]: {=bool:?}, io[19]: {=bool:?}, io[20]: {=bool:?}, io[21]: {=bool:?}, io[22]: {=bool:?}, io[23]: {=bool:?}, io[24]: {=bool:?}, io[25]: {=bool:?}, io[26]: {=bool:?}, io[27]: {=bool:?}, io[28]: {=bool:?}, io[29]: {=bool:?}, io[30]: {=bool:?}, io[31]: {=bool:?} }}",
                self.io(0usize),
                self.io(1usize),
                self.io(2usize),
                self.io(3usize),
                self.io(4usize),
                self.io(5usize),
                self.io(6usize),
                self.io(7usize),
                self.io(8usize),
                self.io(9usize),
                self.io(10usize),
                self.io(11usize),
                self.io(12usize),
                self.io(13usize),
                self.io(14usize),
                self.io(15usize),
                self.io(16usize),
                self.io(17usize),
                self.io(18usize),
                self.io(19usize),
                self.io(20usize),
                self.io(21usize),
                self.io(22usize),
                self.io(23usize),
                self.io(24usize),
                self.io(25usize),
                self.io(26usize),
                self.io(27usize),
                self.io(28usize),
                self.io(29usize),
                self.io(30usize),
                self.io(31usize)
            )
        }
    }
    #[doc = "interrupt status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Isr(pub u32);
    impl Isr {
        #[doc = "End of acquisition flag."]
        #[must_use]
        #[inline(always)]
        pub const fn eoaf(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "End of acquisition flag."]
        #[inline(always)]
        pub const fn set_eoaf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Max count error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn mcef(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Max count error flag."]
        #[inline(always)]
        pub const fn set_mcef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Isr {
        #[inline(always)]
        fn default() -> Isr {
            Isr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Isr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Isr")
                .field("eoaf", &self.eoaf())
                .field("mcef", &self.mcef())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Isr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Isr {{ eoaf: {=bool:?}, mcef: {=bool:?} }}",
                self.eoaf(),
                self.mcef()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Am {
        #[doc = "Normal acquisition mode (acquisition starts as soon as START bit is set)."]
        Normal = 0x0,
        #[doc = "Synchronized acquisition mode (acquisition starts if START bit is set and when the selected signal is detected on the SYNC input pin)."]
        Synchronized = 0x01,
    }
    impl Am {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Am {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Am {
        #[inline(always)]
        fn from(val: u8) -> Am {
            Am::from_bits(val)
        }
    }
    impl From<Am> for u8 {
        #[inline(always)]
        fn from(val: Am) -> u8 {
            Am::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Iodef {
        #[doc = "I/Os are forced to output push-pull low."]
        OutputPushPullLow = 0x0,
        #[doc = "I/Os are in input floating."]
        InputFloating = 0x01,
    }
    impl Iodef {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Iodef {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Iodef {
        #[inline(always)]
        fn from(val: u8) -> Iodef {
            Iodef::from_bits(val)
        }
    }
    impl From<Iodef> for u8 {
        #[inline(always)]
        fn from(val: Iodef) -> u8 {
            Iodef::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mcv {
        #[doc = "255 charge transfer pulses."]
        Max255 = 0x0,
        #[doc = "511 charge transfer pulses."]
        Max511 = 0x01,
        #[doc = "1023 charge transfer pulses."]
        Max1023 = 0x02,
        #[doc = "2047 charge transfer pulses."]
        Max2047 = 0x03,
        #[doc = "4095 charge transfer pulses."]
        Max4095 = 0x04,
        #[doc = "8191 charge transfer pulses."]
        Max8191 = 0x05,
        #[doc = "16383 charge transfer pulses."]
        Max16383 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Mcv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mcv {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Mcv {
        #[inline(always)]
        fn from(val: u8) -> Mcv {
            Mcv::from_bits(val)
        }
    }
    impl From<Mcv> for u8 {
        #[inline(always)]
        fn from(val: Mcv) -> u8 {
            Mcv::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pgpsc {
        #[doc = "fHCLK"]
        Div1 = 0x0,
        #[doc = "fHCLK / 2"]
        Div2 = 0x01,
        #[doc = "fHCLK / 4"]
        Div4 = 0x02,
        #[doc = "fHCLK / 8"]
        Div8 = 0x03,
        #[doc = "fHCLK / 16"]
        Div16 = 0x04,
        #[doc = "fHCLK / 32"]
        Div32 = 0x05,
        #[doc = "fHCLK / 64"]
        Div64 = 0x06,
        #[doc = "fHCLK / 128"]
        Div128 = 0x07,
    }
    impl Pgpsc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pgpsc {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pgpsc {
        #[inline(always)]
        fn from(val: u8) -> Pgpsc {
            Pgpsc::from_bits(val)
        }
    }
    impl From<Pgpsc> for u8 {
        #[inline(always)]
        fn from(val: Pgpsc) -> u8 {
            Pgpsc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Sspsc {
        #[doc = "fHCLK"]
        Div1 = 0x0,
        #[doc = "fHCLK / 2"]
        Div2 = 0x01,
    }
    impl Sspsc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Sspsc {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Sspsc {
        #[inline(always)]
        fn from(val: u8) -> Sspsc {
            Sspsc::from_bits(val)
        }
    }
    impl From<Sspsc> for u8 {
        #[inline(always)]
        fn from(val: Sspsc) -> u8 {
            Sspsc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Syncpol {
        #[doc = "Falling edge only."]
        FallingEdge = 0x0,
        #[doc = "Rising edge and high level."]
        RisingEdgeHighLevel = 0x01,
    }
    impl Syncpol {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Syncpol {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Syncpol {
        #[inline(always)]
        fn from(val: u8) -> Syncpol {
            Syncpol::from_bits(val)
        }
    }
    impl From<Syncpol> for u8 {
        #[inline(always)]
        fn from(val: Syncpol) -> u8 {
            Syncpol::to_bits(val)
        }
    }
}
