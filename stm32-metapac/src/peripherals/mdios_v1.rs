#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Management data input/output slave"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mdios {
    ptr: *mut u8,
}
unsafe impl Send for Mdios {}
unsafe impl Sync for Mdios {}
impl Mdios {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "MDIOS configuration register"]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "MDIOS write flag register"]
    #[inline(always)]
    pub const fn wrfr(self) -> crate::common::Reg<regs::Wrfr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "MDIOS clear write flag register"]
    #[inline(always)]
    pub const fn cwrfr(self) -> crate::common::Reg<regs::Cwrfr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "MDIOS read flag register"]
    #[inline(always)]
    pub const fn rdfr(self) -> crate::common::Reg<regs::Rdfr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "MDIOS clear read flag register"]
    #[inline(always)]
    pub const fn crdfr(self) -> crate::common::Reg<regs::Crdfr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "MDIOS status register"]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "MDIOS clear flag register"]
    #[inline(always)]
    pub const fn clrfr(self) -> crate::common::Reg<regs::Clrfr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "MDIOS input data register %s"]
    #[inline(always)]
    pub const fn dinr(self, n: usize) -> crate::common::Reg<regs::Dinr, crate::common::R> {
        assert!(n < 32usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize + n * 4usize) as _) }
    }
    #[doc = "MDIOS output data register %s"]
    #[inline(always)]
    pub const fn doutr(self, n: usize) -> crate::common::Reg<regs::Doutr, crate::common::RW> {
        assert!(n < 32usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0180usize + n * 4usize) as _) }
    }
}
pub mod regs {
    #[doc = "MDIOS clear flag register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Clrfr(pub u32);
    impl Clrfr {
        #[doc = "Clear the preamble error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn cperf(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Clear the preamble error flag"]
        #[inline(always)]
        pub const fn set_cperf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Clear the start error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn cserf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Clear the start error flag"]
        #[inline(always)]
        pub const fn set_cserf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Clear the turnaround error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn cterf(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Clear the turnaround error flag"]
        #[inline(always)]
        pub const fn set_cterf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Clrfr {
        #[inline(always)]
        fn default() -> Clrfr {
            Clrfr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Clrfr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Clrfr")
                .field("cperf", &self.cperf())
                .field("cserf", &self.cserf())
                .field("cterf", &self.cterf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Clrfr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Clrfr {{ cperf: {=bool:?}, cserf: {=bool:?}, cterf: {=bool:?} }}",
                self.cperf(),
                self.cserf(),
                self.cterf()
            )
        }
    }
    #[doc = "MDIOS configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Peripheral enable"]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Peripheral enable"]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Register write interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn wrie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Register write interrupt enable"]
        #[inline(always)]
        pub const fn set_wrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Register Read Interrupt Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn rdie(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Register Read Interrupt Enable"]
        #[inline(always)]
        pub const fn set_rdie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Error interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn eie(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Error interrupt enable"]
        #[inline(always)]
        pub const fn set_eie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Disable Preamble Check"]
        #[must_use]
        #[inline(always)]
        pub const fn dpc(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Disable Preamble Check"]
        #[inline(always)]
        pub const fn set_dpc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Slave address"]
        #[must_use]
        #[inline(always)]
        pub const fn port_address(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x1f;
            val as u8
        }
        #[doc = "Slave address"]
        #[inline(always)]
        pub const fn set_port_address(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 8usize)) | (((val as u32) & 0x1f) << 8usize);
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
                .field("en", &self.en())
                .field("wrie", &self.wrie())
                .field("rdie", &self.rdie())
                .field("eie", &self.eie())
                .field("dpc", &self.dpc())
                .field("port_address", &self.port_address())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ en: {=bool:?}, wrie: {=bool:?}, rdie: {=bool:?}, eie: {=bool:?}, dpc: {=bool:?}, port_address: {=u8:?} }}",
                self.en(),
                self.wrie(),
                self.rdie(),
                self.eie(),
                self.dpc(),
                self.port_address()
            )
        }
    }
    #[doc = "MDIOS clear read flag register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Crdfr(pub u32);
    impl Crdfr {
        #[doc = "Clear the read flag for MDIOS register x"]
        #[must_use]
        #[inline(always)]
        pub const fn crdf(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear the read flag for MDIOS register x"]
        #[inline(always)]
        pub const fn set_crdf(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Crdfr {
        #[inline(always)]
        fn default() -> Crdfr {
            Crdfr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Crdfr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Crdfr")
                .field("crdf[0]", &self.crdf(0usize))
                .field("crdf[1]", &self.crdf(1usize))
                .field("crdf[2]", &self.crdf(2usize))
                .field("crdf[3]", &self.crdf(3usize))
                .field("crdf[4]", &self.crdf(4usize))
                .field("crdf[5]", &self.crdf(5usize))
                .field("crdf[6]", &self.crdf(6usize))
                .field("crdf[7]", &self.crdf(7usize))
                .field("crdf[8]", &self.crdf(8usize))
                .field("crdf[9]", &self.crdf(9usize))
                .field("crdf[10]", &self.crdf(10usize))
                .field("crdf[11]", &self.crdf(11usize))
                .field("crdf[12]", &self.crdf(12usize))
                .field("crdf[13]", &self.crdf(13usize))
                .field("crdf[14]", &self.crdf(14usize))
                .field("crdf[15]", &self.crdf(15usize))
                .field("crdf[16]", &self.crdf(16usize))
                .field("crdf[17]", &self.crdf(17usize))
                .field("crdf[18]", &self.crdf(18usize))
                .field("crdf[19]", &self.crdf(19usize))
                .field("crdf[20]", &self.crdf(20usize))
                .field("crdf[21]", &self.crdf(21usize))
                .field("crdf[22]", &self.crdf(22usize))
                .field("crdf[23]", &self.crdf(23usize))
                .field("crdf[24]", &self.crdf(24usize))
                .field("crdf[25]", &self.crdf(25usize))
                .field("crdf[26]", &self.crdf(26usize))
                .field("crdf[27]", &self.crdf(27usize))
                .field("crdf[28]", &self.crdf(28usize))
                .field("crdf[29]", &self.crdf(29usize))
                .field("crdf[30]", &self.crdf(30usize))
                .field("crdf[31]", &self.crdf(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Crdfr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Crdfr {{ crdf[0]: {=bool:?}, crdf[1]: {=bool:?}, crdf[2]: {=bool:?}, crdf[3]: {=bool:?}, crdf[4]: {=bool:?}, crdf[5]: {=bool:?}, crdf[6]: {=bool:?}, crdf[7]: {=bool:?}, crdf[8]: {=bool:?}, crdf[9]: {=bool:?}, crdf[10]: {=bool:?}, crdf[11]: {=bool:?}, crdf[12]: {=bool:?}, crdf[13]: {=bool:?}, crdf[14]: {=bool:?}, crdf[15]: {=bool:?}, crdf[16]: {=bool:?}, crdf[17]: {=bool:?}, crdf[18]: {=bool:?}, crdf[19]: {=bool:?}, crdf[20]: {=bool:?}, crdf[21]: {=bool:?}, crdf[22]: {=bool:?}, crdf[23]: {=bool:?}, crdf[24]: {=bool:?}, crdf[25]: {=bool:?}, crdf[26]: {=bool:?}, crdf[27]: {=bool:?}, crdf[28]: {=bool:?}, crdf[29]: {=bool:?}, crdf[30]: {=bool:?}, crdf[31]: {=bool:?} }}",
                self.crdf(0usize),
                self.crdf(1usize),
                self.crdf(2usize),
                self.crdf(3usize),
                self.crdf(4usize),
                self.crdf(5usize),
                self.crdf(6usize),
                self.crdf(7usize),
                self.crdf(8usize),
                self.crdf(9usize),
                self.crdf(10usize),
                self.crdf(11usize),
                self.crdf(12usize),
                self.crdf(13usize),
                self.crdf(14usize),
                self.crdf(15usize),
                self.crdf(16usize),
                self.crdf(17usize),
                self.crdf(18usize),
                self.crdf(19usize),
                self.crdf(20usize),
                self.crdf(21usize),
                self.crdf(22usize),
                self.crdf(23usize),
                self.crdf(24usize),
                self.crdf(25usize),
                self.crdf(26usize),
                self.crdf(27usize),
                self.crdf(28usize),
                self.crdf(29usize),
                self.crdf(30usize),
                self.crdf(31usize)
            )
        }
    }
    #[doc = "MDIOS clear write flag register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cwrfr(pub u32);
    impl Cwrfr {
        #[doc = "Clear the write flag for MDIOS register x"]
        #[must_use]
        #[inline(always)]
        pub const fn cwrf(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear the write flag for MDIOS register x"]
        #[inline(always)]
        pub const fn set_cwrf(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Cwrfr {
        #[inline(always)]
        fn default() -> Cwrfr {
            Cwrfr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cwrfr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cwrfr")
                .field("cwrf[0]", &self.cwrf(0usize))
                .field("cwrf[1]", &self.cwrf(1usize))
                .field("cwrf[2]", &self.cwrf(2usize))
                .field("cwrf[3]", &self.cwrf(3usize))
                .field("cwrf[4]", &self.cwrf(4usize))
                .field("cwrf[5]", &self.cwrf(5usize))
                .field("cwrf[6]", &self.cwrf(6usize))
                .field("cwrf[7]", &self.cwrf(7usize))
                .field("cwrf[8]", &self.cwrf(8usize))
                .field("cwrf[9]", &self.cwrf(9usize))
                .field("cwrf[10]", &self.cwrf(10usize))
                .field("cwrf[11]", &self.cwrf(11usize))
                .field("cwrf[12]", &self.cwrf(12usize))
                .field("cwrf[13]", &self.cwrf(13usize))
                .field("cwrf[14]", &self.cwrf(14usize))
                .field("cwrf[15]", &self.cwrf(15usize))
                .field("cwrf[16]", &self.cwrf(16usize))
                .field("cwrf[17]", &self.cwrf(17usize))
                .field("cwrf[18]", &self.cwrf(18usize))
                .field("cwrf[19]", &self.cwrf(19usize))
                .field("cwrf[20]", &self.cwrf(20usize))
                .field("cwrf[21]", &self.cwrf(21usize))
                .field("cwrf[22]", &self.cwrf(22usize))
                .field("cwrf[23]", &self.cwrf(23usize))
                .field("cwrf[24]", &self.cwrf(24usize))
                .field("cwrf[25]", &self.cwrf(25usize))
                .field("cwrf[26]", &self.cwrf(26usize))
                .field("cwrf[27]", &self.cwrf(27usize))
                .field("cwrf[28]", &self.cwrf(28usize))
                .field("cwrf[29]", &self.cwrf(29usize))
                .field("cwrf[30]", &self.cwrf(30usize))
                .field("cwrf[31]", &self.cwrf(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cwrfr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cwrfr {{ cwrf[0]: {=bool:?}, cwrf[1]: {=bool:?}, cwrf[2]: {=bool:?}, cwrf[3]: {=bool:?}, cwrf[4]: {=bool:?}, cwrf[5]: {=bool:?}, cwrf[6]: {=bool:?}, cwrf[7]: {=bool:?}, cwrf[8]: {=bool:?}, cwrf[9]: {=bool:?}, cwrf[10]: {=bool:?}, cwrf[11]: {=bool:?}, cwrf[12]: {=bool:?}, cwrf[13]: {=bool:?}, cwrf[14]: {=bool:?}, cwrf[15]: {=bool:?}, cwrf[16]: {=bool:?}, cwrf[17]: {=bool:?}, cwrf[18]: {=bool:?}, cwrf[19]: {=bool:?}, cwrf[20]: {=bool:?}, cwrf[21]: {=bool:?}, cwrf[22]: {=bool:?}, cwrf[23]: {=bool:?}, cwrf[24]: {=bool:?}, cwrf[25]: {=bool:?}, cwrf[26]: {=bool:?}, cwrf[27]: {=bool:?}, cwrf[28]: {=bool:?}, cwrf[29]: {=bool:?}, cwrf[30]: {=bool:?}, cwrf[31]: {=bool:?} }}",
                self.cwrf(0usize),
                self.cwrf(1usize),
                self.cwrf(2usize),
                self.cwrf(3usize),
                self.cwrf(4usize),
                self.cwrf(5usize),
                self.cwrf(6usize),
                self.cwrf(7usize),
                self.cwrf(8usize),
                self.cwrf(9usize),
                self.cwrf(10usize),
                self.cwrf(11usize),
                self.cwrf(12usize),
                self.cwrf(13usize),
                self.cwrf(14usize),
                self.cwrf(15usize),
                self.cwrf(16usize),
                self.cwrf(17usize),
                self.cwrf(18usize),
                self.cwrf(19usize),
                self.cwrf(20usize),
                self.cwrf(21usize),
                self.cwrf(22usize),
                self.cwrf(23usize),
                self.cwrf(24usize),
                self.cwrf(25usize),
                self.cwrf(26usize),
                self.cwrf(27usize),
                self.cwrf(28usize),
                self.cwrf(29usize),
                self.cwrf(30usize),
                self.cwrf(31usize)
            )
        }
    }
    #[doc = "MDIOS input data register %s"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dinr(pub u32);
    impl Dinr {
        #[doc = "Input data received from MDIO Master during write frames"]
        #[must_use]
        #[inline(always)]
        pub const fn din(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Input data received from MDIO Master during write frames"]
        #[inline(always)]
        pub const fn set_din(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Dinr {
        #[inline(always)]
        fn default() -> Dinr {
            Dinr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dinr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dinr").field("din", &self.din()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dinr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dinr {{ din: {=u16:?} }}", self.din())
        }
    }
    #[doc = "MDIOS output data register %s"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doutr(pub u32);
    impl Doutr {
        #[doc = "Output data sent to MDIO Master during read frames"]
        #[must_use]
        #[inline(always)]
        pub const fn dout(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Output data sent to MDIO Master during read frames"]
        #[inline(always)]
        pub const fn set_dout(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Doutr {
        #[inline(always)]
        fn default() -> Doutr {
            Doutr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Doutr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doutr").field("dout", &self.dout()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doutr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Doutr {{ dout: {=u16:?} }}", self.dout())
        }
    }
    #[doc = "MDIOS read flag register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rdfr(pub u32);
    impl Rdfr {
        #[doc = "Read flag for MDIOS register x"]
        #[must_use]
        #[inline(always)]
        pub const fn rdf(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Read flag for MDIOS register x"]
        #[inline(always)]
        pub const fn set_rdf(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Rdfr {
        #[inline(always)]
        fn default() -> Rdfr {
            Rdfr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rdfr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rdfr")
                .field("rdf[0]", &self.rdf(0usize))
                .field("rdf[1]", &self.rdf(1usize))
                .field("rdf[2]", &self.rdf(2usize))
                .field("rdf[3]", &self.rdf(3usize))
                .field("rdf[4]", &self.rdf(4usize))
                .field("rdf[5]", &self.rdf(5usize))
                .field("rdf[6]", &self.rdf(6usize))
                .field("rdf[7]", &self.rdf(7usize))
                .field("rdf[8]", &self.rdf(8usize))
                .field("rdf[9]", &self.rdf(9usize))
                .field("rdf[10]", &self.rdf(10usize))
                .field("rdf[11]", &self.rdf(11usize))
                .field("rdf[12]", &self.rdf(12usize))
                .field("rdf[13]", &self.rdf(13usize))
                .field("rdf[14]", &self.rdf(14usize))
                .field("rdf[15]", &self.rdf(15usize))
                .field("rdf[16]", &self.rdf(16usize))
                .field("rdf[17]", &self.rdf(17usize))
                .field("rdf[18]", &self.rdf(18usize))
                .field("rdf[19]", &self.rdf(19usize))
                .field("rdf[20]", &self.rdf(20usize))
                .field("rdf[21]", &self.rdf(21usize))
                .field("rdf[22]", &self.rdf(22usize))
                .field("rdf[23]", &self.rdf(23usize))
                .field("rdf[24]", &self.rdf(24usize))
                .field("rdf[25]", &self.rdf(25usize))
                .field("rdf[26]", &self.rdf(26usize))
                .field("rdf[27]", &self.rdf(27usize))
                .field("rdf[28]", &self.rdf(28usize))
                .field("rdf[29]", &self.rdf(29usize))
                .field("rdf[30]", &self.rdf(30usize))
                .field("rdf[31]", &self.rdf(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rdfr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rdfr {{ rdf[0]: {=bool:?}, rdf[1]: {=bool:?}, rdf[2]: {=bool:?}, rdf[3]: {=bool:?}, rdf[4]: {=bool:?}, rdf[5]: {=bool:?}, rdf[6]: {=bool:?}, rdf[7]: {=bool:?}, rdf[8]: {=bool:?}, rdf[9]: {=bool:?}, rdf[10]: {=bool:?}, rdf[11]: {=bool:?}, rdf[12]: {=bool:?}, rdf[13]: {=bool:?}, rdf[14]: {=bool:?}, rdf[15]: {=bool:?}, rdf[16]: {=bool:?}, rdf[17]: {=bool:?}, rdf[18]: {=bool:?}, rdf[19]: {=bool:?}, rdf[20]: {=bool:?}, rdf[21]: {=bool:?}, rdf[22]: {=bool:?}, rdf[23]: {=bool:?}, rdf[24]: {=bool:?}, rdf[25]: {=bool:?}, rdf[26]: {=bool:?}, rdf[27]: {=bool:?}, rdf[28]: {=bool:?}, rdf[29]: {=bool:?}, rdf[30]: {=bool:?}, rdf[31]: {=bool:?} }}",
                self.rdf(0usize),
                self.rdf(1usize),
                self.rdf(2usize),
                self.rdf(3usize),
                self.rdf(4usize),
                self.rdf(5usize),
                self.rdf(6usize),
                self.rdf(7usize),
                self.rdf(8usize),
                self.rdf(9usize),
                self.rdf(10usize),
                self.rdf(11usize),
                self.rdf(12usize),
                self.rdf(13usize),
                self.rdf(14usize),
                self.rdf(15usize),
                self.rdf(16usize),
                self.rdf(17usize),
                self.rdf(18usize),
                self.rdf(19usize),
                self.rdf(20usize),
                self.rdf(21usize),
                self.rdf(22usize),
                self.rdf(23usize),
                self.rdf(24usize),
                self.rdf(25usize),
                self.rdf(26usize),
                self.rdf(27usize),
                self.rdf(28usize),
                self.rdf(29usize),
                self.rdf(30usize),
                self.rdf(31usize)
            )
        }
    }
    #[doc = "MDIOS status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "Preamble error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn perf(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Preamble error flag"]
        #[inline(always)]
        pub const fn set_perf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Start error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn serf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Start error flag"]
        #[inline(always)]
        pub const fn set_serf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Turnaround error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn terf(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Turnaround error flag"]
        #[inline(always)]
        pub const fn set_terf(&mut self, val: bool) {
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
                .field("perf", &self.perf())
                .field("serf", &self.serf())
                .field("terf", &self.terf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ perf: {=bool:?}, serf: {=bool:?}, terf: {=bool:?} }}",
                self.perf(),
                self.serf(),
                self.terf()
            )
        }
    }
    #[doc = "MDIOS write flag register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wrfr(pub u32);
    impl Wrfr {
        #[doc = "Write flag for MDIOS register x"]
        #[must_use]
        #[inline(always)]
        pub const fn wrf(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Write flag for MDIOS register x"]
        #[inline(always)]
        pub const fn set_wrf(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Wrfr {
        #[inline(always)]
        fn default() -> Wrfr {
            Wrfr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wrfr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wrfr")
                .field("wrf[0]", &self.wrf(0usize))
                .field("wrf[1]", &self.wrf(1usize))
                .field("wrf[2]", &self.wrf(2usize))
                .field("wrf[3]", &self.wrf(3usize))
                .field("wrf[4]", &self.wrf(4usize))
                .field("wrf[5]", &self.wrf(5usize))
                .field("wrf[6]", &self.wrf(6usize))
                .field("wrf[7]", &self.wrf(7usize))
                .field("wrf[8]", &self.wrf(8usize))
                .field("wrf[9]", &self.wrf(9usize))
                .field("wrf[10]", &self.wrf(10usize))
                .field("wrf[11]", &self.wrf(11usize))
                .field("wrf[12]", &self.wrf(12usize))
                .field("wrf[13]", &self.wrf(13usize))
                .field("wrf[14]", &self.wrf(14usize))
                .field("wrf[15]", &self.wrf(15usize))
                .field("wrf[16]", &self.wrf(16usize))
                .field("wrf[17]", &self.wrf(17usize))
                .field("wrf[18]", &self.wrf(18usize))
                .field("wrf[19]", &self.wrf(19usize))
                .field("wrf[20]", &self.wrf(20usize))
                .field("wrf[21]", &self.wrf(21usize))
                .field("wrf[22]", &self.wrf(22usize))
                .field("wrf[23]", &self.wrf(23usize))
                .field("wrf[24]", &self.wrf(24usize))
                .field("wrf[25]", &self.wrf(25usize))
                .field("wrf[26]", &self.wrf(26usize))
                .field("wrf[27]", &self.wrf(27usize))
                .field("wrf[28]", &self.wrf(28usize))
                .field("wrf[29]", &self.wrf(29usize))
                .field("wrf[30]", &self.wrf(30usize))
                .field("wrf[31]", &self.wrf(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wrfr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wrfr {{ wrf[0]: {=bool:?}, wrf[1]: {=bool:?}, wrf[2]: {=bool:?}, wrf[3]: {=bool:?}, wrf[4]: {=bool:?}, wrf[5]: {=bool:?}, wrf[6]: {=bool:?}, wrf[7]: {=bool:?}, wrf[8]: {=bool:?}, wrf[9]: {=bool:?}, wrf[10]: {=bool:?}, wrf[11]: {=bool:?}, wrf[12]: {=bool:?}, wrf[13]: {=bool:?}, wrf[14]: {=bool:?}, wrf[15]: {=bool:?}, wrf[16]: {=bool:?}, wrf[17]: {=bool:?}, wrf[18]: {=bool:?}, wrf[19]: {=bool:?}, wrf[20]: {=bool:?}, wrf[21]: {=bool:?}, wrf[22]: {=bool:?}, wrf[23]: {=bool:?}, wrf[24]: {=bool:?}, wrf[25]: {=bool:?}, wrf[26]: {=bool:?}, wrf[27]: {=bool:?}, wrf[28]: {=bool:?}, wrf[29]: {=bool:?}, wrf[30]: {=bool:?}, wrf[31]: {=bool:?} }}",
                self.wrf(0usize),
                self.wrf(1usize),
                self.wrf(2usize),
                self.wrf(3usize),
                self.wrf(4usize),
                self.wrf(5usize),
                self.wrf(6usize),
                self.wrf(7usize),
                self.wrf(8usize),
                self.wrf(9usize),
                self.wrf(10usize),
                self.wrf(11usize),
                self.wrf(12usize),
                self.wrf(13usize),
                self.wrf(14usize),
                self.wrf(15usize),
                self.wrf(16usize),
                self.wrf(17usize),
                self.wrf(18usize),
                self.wrf(19usize),
                self.wrf(20usize),
                self.wrf(21usize),
                self.wrf(22usize),
                self.wrf(23usize),
                self.wrf(24usize),
                self.wrf(25usize),
                self.wrf(26usize),
                self.wrf(27usize),
                self.wrf(28usize),
                self.wrf(29usize),
                self.wrf(30usize),
                self.wrf(31usize)
            )
        }
    }
}
