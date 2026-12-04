#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "CSI-2 Host."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Csi {
    ptr: *mut u8,
}
unsafe impl Send for Csi {}
unsafe impl Sync for Csi {}
impl Csi {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "CSI-2 Host control register."]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "CSI-2 Host DPHY_RX control register."]
    #[inline(always)]
    pub const fn pcr(self) -> crate::common::Reg<regs::Pcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "CSI-2 Host virtual channel x configuration registers"]
    #[inline(always)]
    pub const fn vc(self, n: usize) -> Vc {
        assert!(n < 4usize);
        unsafe { Vc::from_ptr(self.ptr.wrapping_add(0x10usize + n * 16usize) as _) }
    }
    #[doc = "CSI-2 Host line/byte counter x configuration register."]
    #[inline(always)]
    pub const fn lbcfgr(self, n: usize) -> crate::common::Reg<regs::Lbcfgr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize + n * 4usize) as _) }
    }
    #[doc = "CSI-2 Host timer x configuration register."]
    #[inline(always)]
    pub const fn timcfgr(self, n: usize) -> crate::common::Reg<regs::Timcfgr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize + n * 4usize) as _) }
    }
    #[doc = "CSI-2 Host lane merger configuration register."]
    #[inline(always)]
    pub const fn lmcfgr(self) -> crate::common::Reg<regs::Lmcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "CSI-2 Host program interrupt register."]
    #[inline(always)]
    pub const fn prgitr(self) -> crate::common::Reg<regs::Prgitr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x74usize) as _) }
    }
    #[doc = "CSI-2 Host watchdog register."]
    #[inline(always)]
    pub const fn wdr(self) -> crate::common::Reg<regs::Wdr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x78usize) as _) }
    }
    #[doc = "CSI-2 Host interrupt enable register 0."]
    #[inline(always)]
    pub const fn ier0(self) -> crate::common::Reg<regs::Ier0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "CSI-2 Host interrupt enable register 1."]
    #[inline(always)]
    pub const fn ier1(self) -> crate::common::Reg<regs::Ier1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
    #[doc = "CSI-2 Host status register 0."]
    #[inline(always)]
    pub const fn sr0(self) -> crate::common::Reg<regs::Sr0, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x90usize) as _) }
    }
    #[doc = "CSI-2 Host status register 1."]
    #[inline(always)]
    pub const fn sr1(self) -> crate::common::Reg<regs::Sr1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x94usize) as _) }
    }
    #[doc = "CSI-2 Host flag clear register 0."]
    #[inline(always)]
    pub const fn fcr0(self) -> crate::common::Reg<regs::Fcr0, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize) as _) }
    }
    #[doc = "CSI-2 Host flag clear register 1."]
    #[inline(always)]
    pub const fn fcr1(self) -> crate::common::Reg<regs::Fcr1, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0104usize) as _) }
    }
    #[doc = "CSI-2 Host short packet data field register."]
    #[inline(always)]
    pub const fn spdfr(self) -> crate::common::Reg<regs::Spdfr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0110usize) as _) }
    }
    #[doc = "CSI-2 Host error register 1."]
    #[inline(always)]
    pub const fn err1(self) -> crate::common::Reg<regs::Err1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0114usize) as _) }
    }
    #[doc = "CSI-2 Host error register 2."]
    #[inline(always)]
    pub const fn err2(self) -> crate::common::Reg<regs::Err2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0118usize) as _) }
    }
    #[doc = "CSI PHY reset control register."]
    #[inline(always)]
    pub const fn prcr(self) -> crate::common::Reg<regs::Prcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1000usize) as _) }
    }
    #[doc = "CSI PHY mode control register."]
    #[inline(always)]
    pub const fn pmcr(self) -> crate::common::Reg<regs::Pmcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1004usize) as _) }
    }
    #[doc = "CSI PHY frequency control register."]
    #[inline(always)]
    pub const fn pfcr(self) -> crate::common::Reg<regs::Pfcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1008usize) as _) }
    }
    #[doc = "CSI PHY test control register 0."]
    #[inline(always)]
    pub const fn ptcr0(self) -> crate::common::Reg<regs::Ptcr0, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1010usize) as _) }
    }
    #[doc = "CSI PHY test control register 1."]
    #[inline(always)]
    pub const fn ptcr1(self) -> crate::common::Reg<regs::Ptcr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1014usize) as _) }
    }
    #[doc = "CSI PHY test status register."]
    #[inline(always)]
    pub const fn ptsr(self) -> crate::common::Reg<regs::Ptsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1018usize) as _) }
    }
}
#[doc = "CSI-2 Host virtual channel x configuration registers"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Vc {
    ptr: *mut u8,
}
unsafe impl Send for Vc {}
unsafe impl Sync for Vc {}
impl Vc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "CSI-2 Host virtual channel x configuration register 1"]
    #[inline(always)]
    pub const fn cfgr1(self) -> crate::common::Reg<regs::Vccfgr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "CSI-2 Host virtual channel x configuration register 2"]
    #[inline(always)]
    pub const fn cfgr2(self) -> crate::common::Reg<regs::Vccfgr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "CSI-2 Host virtual channel x configuration register 3"]
    #[inline(always)]
    pub const fn cfgr3(self) -> crate::common::Reg<regs::Vccfgr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "CSI-2 Host virtual channel x configuration register 4"]
    #[inline(always)]
    pub const fn cfgr4(self) -> crate::common::Reg<regs::Vccfgr4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
}
pub mod regs {
    #[doc = "CSI-2 Host control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "CSI-2 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn csien(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CSI-2 enable."]
        #[inline(always)]
        pub const fn set_csien(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Start virtual channel n"]
        #[must_use]
        #[inline(always)]
        pub const fn vcstart(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 2usize + n * 4usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Start virtual channel n"]
        #[inline(always)]
        pub const fn set_vcstart(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 2usize + n * 4usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Stop virtual channel n"]
        #[must_use]
        #[inline(always)]
        pub const fn vcstop(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 3usize + n * 4usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Stop virtual channel n"]
        #[inline(always)]
        pub const fn set_vcstop(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 3usize + n * 4usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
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
                .field("csien", &self.csien())
                .field("vcstart[0]", &self.vcstart(0usize))
                .field("vcstart[1]", &self.vcstart(1usize))
                .field("vcstart[2]", &self.vcstart(2usize))
                .field("vcstart[3]", &self.vcstart(3usize))
                .field("vcstop[0]", &self.vcstop(0usize))
                .field("vcstop[1]", &self.vcstop(1usize))
                .field("vcstop[2]", &self.vcstop(2usize))
                .field("vcstop[3]", &self.vcstop(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ csien: {=bool:?}, vcstart[0]: {=bool:?}, vcstart[1]: {=bool:?}, vcstart[2]: {=bool:?}, vcstart[3]: {=bool:?}, vcstop[0]: {=bool:?}, vcstop[1]: {=bool:?}, vcstop[2]: {=bool:?}, vcstop[3]: {=bool:?} }}",
                self.csien(),
                self.vcstart(0usize),
                self.vcstart(1usize),
                self.vcstart(2usize),
                self.vcstart(3usize),
                self.vcstop(0usize),
                self.vcstop(1usize),
                self.vcstop(2usize),
                self.vcstop(3usize)
            )
        }
    }
    #[doc = "CSI-2 Host error register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Err1(pub u32);
    impl Err1 {
        #[doc = "Data type having a CRC error."]
        #[must_use]
        #[inline(always)]
        pub const fn crcdterr(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type having a CRC error."]
        #[inline(always)]
        pub const fn set_crcdterr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Virtual channel having a CRC error."]
        #[must_use]
        #[inline(always)]
        pub const fn crcvcerr(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x03;
            val as u8
        }
        #[doc = "Virtual channel having a CRC error."]
        #[inline(always)]
        pub const fn set_crcvcerr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val as u32) & 0x03) << 6usize);
        }
        #[doc = "Data type having a corrected ECC error."]
        #[must_use]
        #[inline(always)]
        pub const fn ceccdterr(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type having a corrected ECC error."]
        #[inline(always)]
        pub const fn set_ceccdterr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Virtual channel having a corrected ECC error."]
        #[must_use]
        #[inline(always)]
        pub const fn ceccvcerr(&self) -> u8 {
            let val = (self.0 >> 14usize) & 0x03;
            val as u8
        }
        #[doc = "Virtual channel having a corrected ECC error."]
        #[inline(always)]
        pub const fn set_ceccvcerr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val as u32) & 0x03) << 14usize);
        }
        #[doc = "Data type in error."]
        #[must_use]
        #[inline(always)]
        pub const fn iddterr(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type in error."]
        #[inline(always)]
        pub const fn set_iddterr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val as u32) & 0x3f) << 16usize);
        }
        #[doc = "Virtual channel having ID error."]
        #[must_use]
        #[inline(always)]
        pub const fn idvcerr(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x03;
            val as u8
        }
        #[doc = "Virtual channel having ID error."]
        #[inline(always)]
        pub const fn set_idvcerr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 22usize)) | (((val as u32) & 0x03) << 22usize);
        }
    }
    impl Default for Err1 {
        #[inline(always)]
        fn default() -> Err1 {
            Err1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Err1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Err1")
                .field("crcdterr", &self.crcdterr())
                .field("crcvcerr", &self.crcvcerr())
                .field("ceccdterr", &self.ceccdterr())
                .field("ceccvcerr", &self.ceccvcerr())
                .field("iddterr", &self.iddterr())
                .field("idvcerr", &self.idvcerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Err1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Err1 {{ crcdterr: {=u8:?}, crcvcerr: {=u8:?}, ceccdterr: {=u8:?}, ceccvcerr: {=u8:?}, iddterr: {=u8:?}, idvcerr: {=u8:?} }}",
                self.crcdterr(),
                self.crcvcerr(),
                self.ceccdterr(),
                self.ceccvcerr(),
                self.iddterr(),
                self.idvcerr()
            )
        }
    }
    #[doc = "CSI-2 Host error register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Err2(pub u32);
    impl Err2 {
        #[doc = "Data type having a short packet error."]
        #[must_use]
        #[inline(always)]
        pub const fn spktdterr(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type having a short packet error."]
        #[inline(always)]
        pub const fn set_spktdterr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Virtual channel having a short packet error."]
        #[must_use]
        #[inline(always)]
        pub const fn spktvcerr(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x03;
            val as u8
        }
        #[doc = "Virtual channel having a short packet error."]
        #[inline(always)]
        pub const fn set_spktvcerr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val as u32) & 0x03) << 6usize);
        }
        #[doc = "Virtual channel having a watchdog error."]
        #[must_use]
        #[inline(always)]
        pub const fn wdvcerr(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x03;
            val as u8
        }
        #[doc = "Virtual channel having a watchdog error."]
        #[inline(always)]
        pub const fn set_wdvcerr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val as u32) & 0x03) << 16usize);
        }
        #[doc = "Virtual channel having synchronization error."]
        #[must_use]
        #[inline(always)]
        pub const fn syncvcerr(&self) -> u8 {
            let val = (self.0 >> 18usize) & 0x03;
            val as u8
        }
        #[doc = "Virtual channel having synchronization error."]
        #[inline(always)]
        pub const fn set_syncvcerr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val as u32) & 0x03) << 18usize);
        }
    }
    impl Default for Err2 {
        #[inline(always)]
        fn default() -> Err2 {
            Err2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Err2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Err2")
                .field("spktdterr", &self.spktdterr())
                .field("spktvcerr", &self.spktvcerr())
                .field("wdvcerr", &self.wdvcerr())
                .field("syncvcerr", &self.syncvcerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Err2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Err2 {{ spktdterr: {=u8:?}, spktvcerr: {=u8:?}, wdvcerr: {=u8:?}, syncvcerr: {=u8:?} }}",
                self.spktdterr(),
                self.spktvcerr(),
                self.wdvcerr(),
                self.syncvcerr()
            )
        }
    }
    #[doc = "CSI-2 Host flag clear register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fcr0(pub u32);
    impl Fcr0 {
        #[doc = "Clear line/byte counter n flag."]
        #[must_use]
        #[inline(always)]
        pub const fn clbf(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear line/byte counter n flag."]
        #[inline(always)]
        pub const fn set_clbf(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Clear timer n flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ctimf(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 4usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear timer n flag."]
        #[inline(always)]
        pub const fn set_ctimf(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 4usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Clear SOF flag for virtual channel n."]
        #[must_use]
        #[inline(always)]
        pub const fn csoff(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 8usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear SOF flag for virtual channel n."]
        #[inline(always)]
        pub const fn set_csoff(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 8usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Clear EOF flag for virtual channel n."]
        #[must_use]
        #[inline(always)]
        pub const fn ceoff(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear EOF flag for virtual channel n."]
        #[inline(always)]
        pub const fn set_ceoff(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Clear short packet flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cspktf(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Clear short packet flag."]
        #[inline(always)]
        pub const fn set_cspktf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Clear clock changer FIFO full flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cccfifoff(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Clear clock changer FIFO full flag."]
        #[inline(always)]
        pub const fn set_cccfifoff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Clear CRC error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ccrcerrf(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Clear CRC error flag."]
        #[inline(always)]
        pub const fn set_ccrcerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Clear ECC error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ceccerrf(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Clear ECC error flag."]
        #[inline(always)]
        pub const fn set_ceccerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Clear corrected ECC error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cceccerrf(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Clear corrected ECC error flag."]
        #[inline(always)]
        pub const fn set_cceccerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Clear data type ID error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ciderrf(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Clear data type ID error flag."]
        #[inline(always)]
        pub const fn set_ciderrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Clear short packet error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cspkterrf(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Clear short packet error flag."]
        #[inline(always)]
        pub const fn set_cspkterrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Clear watchdog error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cwderrf(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Clear watchdog error flag."]
        #[inline(always)]
        pub const fn set_cwderrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Clear invalid synchronization error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn csyncerrf(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Clear invalid synchronization error flag."]
        #[inline(always)]
        pub const fn set_csyncerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Fcr0 {
        #[inline(always)]
        fn default() -> Fcr0 {
            Fcr0(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fcr0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fcr0")
                .field("clbf[0]", &self.clbf(0usize))
                .field("clbf[1]", &self.clbf(1usize))
                .field("clbf[2]", &self.clbf(2usize))
                .field("clbf[3]", &self.clbf(3usize))
                .field("ctimf[0]", &self.ctimf(0usize))
                .field("ctimf[1]", &self.ctimf(1usize))
                .field("ctimf[2]", &self.ctimf(2usize))
                .field("ctimf[3]", &self.ctimf(3usize))
                .field("csoff[0]", &self.csoff(0usize))
                .field("csoff[1]", &self.csoff(1usize))
                .field("csoff[2]", &self.csoff(2usize))
                .field("csoff[3]", &self.csoff(3usize))
                .field("ceoff[0]", &self.ceoff(0usize))
                .field("ceoff[1]", &self.ceoff(1usize))
                .field("ceoff[2]", &self.ceoff(2usize))
                .field("ceoff[3]", &self.ceoff(3usize))
                .field("cspktf", &self.cspktf())
                .field("cccfifoff", &self.cccfifoff())
                .field("ccrcerrf", &self.ccrcerrf())
                .field("ceccerrf", &self.ceccerrf())
                .field("cceccerrf", &self.cceccerrf())
                .field("ciderrf", &self.ciderrf())
                .field("cspkterrf", &self.cspkterrf())
                .field("cwderrf", &self.cwderrf())
                .field("csyncerrf", &self.csyncerrf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fcr0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Fcr0 {{ clbf[0]: {=bool:?}, clbf[1]: {=bool:?}, clbf[2]: {=bool:?}, clbf[3]: {=bool:?}, ctimf[0]: {=bool:?}, ctimf[1]: {=bool:?}, ctimf[2]: {=bool:?}, ctimf[3]: {=bool:?}, csoff[0]: {=bool:?}, csoff[1]: {=bool:?}, csoff[2]: {=bool:?}, csoff[3]: {=bool:?}, ceoff[0]: {=bool:?}, ceoff[1]: {=bool:?}, ceoff[2]: {=bool:?}, ceoff[3]: {=bool:?}, cspktf: {=bool:?}, cccfifoff: {=bool:?}, ccrcerrf: {=bool:?}, ceccerrf: {=bool:?}, cceccerrf: {=bool:?}, ciderrf: {=bool:?}, cspkterrf: {=bool:?}, cwderrf: {=bool:?}, csyncerrf: {=bool:?} }}",
                self.clbf(0usize),
                self.clbf(1usize),
                self.clbf(2usize),
                self.clbf(3usize),
                self.ctimf(0usize),
                self.ctimf(1usize),
                self.ctimf(2usize),
                self.ctimf(3usize),
                self.csoff(0usize),
                self.csoff(1usize),
                self.csoff(2usize),
                self.csoff(3usize),
                self.ceoff(0usize),
                self.ceoff(1usize),
                self.ceoff(2usize),
                self.ceoff(3usize),
                self.cspktf(),
                self.cccfifoff(),
                self.ccrcerrf(),
                self.ceccerrf(),
                self.cceccerrf(),
                self.ciderrf(),
                self.cspkterrf(),
                self.cwderrf(),
                self.csyncerrf()
            )
        }
    }
    #[doc = "CSI-2 Host flag clear register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fcr1(pub u32);
    impl Fcr1 {
        #[doc = "Clear SOT error flag on lane n."]
        #[must_use]
        #[inline(always)]
        pub const fn cesotdlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 0usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear SOT error flag on lane n."]
        #[inline(always)]
        pub const fn set_cesotdlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 0usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Clear SOT synchronization error flag on lane n."]
        #[must_use]
        #[inline(always)]
        pub const fn cesotsyncdlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 1usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear SOT synchronization error flag on lane n."]
        #[inline(always)]
        pub const fn set_cesotsyncdlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 1usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Clear D-PHY_RX lane n escape entry error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ceescdlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 2usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear D-PHY_RX lane n escape entry error flag."]
        #[inline(always)]
        pub const fn set_ceescdlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 2usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Clear D-PHY_RX lane n low-power data transmission synchronization error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cesyncescdlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 3usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear D-PHY_RX lane n low-power data transmission synchronization error flag."]
        #[inline(always)]
        pub const fn set_cesyncescdlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 3usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Clear D-PHY_RX lane n control error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cectrldlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 4usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear D-PHY_RX lane n control error flag."]
        #[inline(always)]
        pub const fn set_cectrldlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 4usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Fcr1 {
        #[inline(always)]
        fn default() -> Fcr1 {
            Fcr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fcr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fcr1")
                .field("cesotdlf[0]", &self.cesotdlf(0usize))
                .field("cesotdlf[1]", &self.cesotdlf(1usize))
                .field("cesotsyncdlf[0]", &self.cesotsyncdlf(0usize))
                .field("cesotsyncdlf[1]", &self.cesotsyncdlf(1usize))
                .field("ceescdlf[0]", &self.ceescdlf(0usize))
                .field("ceescdlf[1]", &self.ceescdlf(1usize))
                .field("cesyncescdlf[0]", &self.cesyncescdlf(0usize))
                .field("cesyncescdlf[1]", &self.cesyncescdlf(1usize))
                .field("cectrldlf[0]", &self.cectrldlf(0usize))
                .field("cectrldlf[1]", &self.cectrldlf(1usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fcr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Fcr1 {{ cesotdlf[0]: {=bool:?}, cesotdlf[1]: {=bool:?}, cesotsyncdlf[0]: {=bool:?}, cesotsyncdlf[1]: {=bool:?}, ceescdlf[0]: {=bool:?}, ceescdlf[1]: {=bool:?}, cesyncescdlf[0]: {=bool:?}, cesyncescdlf[1]: {=bool:?}, cectrldlf[0]: {=bool:?}, cectrldlf[1]: {=bool:?} }}",
                self.cesotdlf(0usize),
                self.cesotdlf(1usize),
                self.cesotsyncdlf(0usize),
                self.cesotsyncdlf(1usize),
                self.ceescdlf(0usize),
                self.ceescdlf(1usize),
                self.cesyncescdlf(0usize),
                self.cesyncescdlf(1usize),
                self.cectrldlf(0usize),
                self.cectrldlf(1usize)
            )
        }
    }
    #[doc = "CSI-2 Host interrupt enable register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ier0(pub u32);
    impl Ier0 {
        #[doc = "Line/byte counter n interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lbie(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Line/byte counter n interrupt enable."]
        #[inline(always)]
        pub const fn set_lbie(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer n interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn timie(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 4usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer n interrupt enable."]
        #[inline(always)]
        pub const fn set_timie(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 4usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "SOF for virtual channel n interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn sofie(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 8usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "SOF for virtual channel n interrupt enable."]
        #[inline(always)]
        pub const fn set_sofie(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 8usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "EOF for virtual channel n interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn eofie(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "EOF for virtual channel n interrupt enable."]
        #[inline(always)]
        pub const fn set_eofie(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Short packet interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn spktie(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Short packet interrupt enable."]
        #[inline(always)]
        pub const fn set_spktie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Clock changer FIFO full interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ccfifofie(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Clock changer FIFO full interrupt enable."]
        #[inline(always)]
        pub const fn set_ccfifofie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "CRC error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn crcerrie(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "CRC error interrupt enable."]
        #[inline(always)]
        pub const fn set_crcerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "ECC error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn eccerrie(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "ECC error interrupt enable."]
        #[inline(always)]
        pub const fn set_eccerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Corrected ECC error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ceccerrie(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Corrected ECC error interrupt enable."]
        #[inline(always)]
        pub const fn set_ceccerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Data type ID error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn iderrie(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Data type ID error interrupt enable."]
        #[inline(always)]
        pub const fn set_iderrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Short packet error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn spkterrie(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Short packet error interrupt enable."]
        #[inline(always)]
        pub const fn set_spkterrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Watchdog error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn wderrie(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Watchdog error interrupt enable."]
        #[inline(always)]
        pub const fn set_wderrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Invalid synchronization error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn syncerrie(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Invalid synchronization error interrupt enable."]
        #[inline(always)]
        pub const fn set_syncerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Ier0 {
        #[inline(always)]
        fn default() -> Ier0 {
            Ier0(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ier0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ier0")
                .field("lbie[0]", &self.lbie(0usize))
                .field("lbie[1]", &self.lbie(1usize))
                .field("lbie[2]", &self.lbie(2usize))
                .field("lbie[3]", &self.lbie(3usize))
                .field("timie[0]", &self.timie(0usize))
                .field("timie[1]", &self.timie(1usize))
                .field("timie[2]", &self.timie(2usize))
                .field("timie[3]", &self.timie(3usize))
                .field("sofie[0]", &self.sofie(0usize))
                .field("sofie[1]", &self.sofie(1usize))
                .field("sofie[2]", &self.sofie(2usize))
                .field("sofie[3]", &self.sofie(3usize))
                .field("eofie[0]", &self.eofie(0usize))
                .field("eofie[1]", &self.eofie(1usize))
                .field("eofie[2]", &self.eofie(2usize))
                .field("eofie[3]", &self.eofie(3usize))
                .field("spktie", &self.spktie())
                .field("ccfifofie", &self.ccfifofie())
                .field("crcerrie", &self.crcerrie())
                .field("eccerrie", &self.eccerrie())
                .field("ceccerrie", &self.ceccerrie())
                .field("iderrie", &self.iderrie())
                .field("spkterrie", &self.spkterrie())
                .field("wderrie", &self.wderrie())
                .field("syncerrie", &self.syncerrie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ier0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ier0 {{ lbie[0]: {=bool:?}, lbie[1]: {=bool:?}, lbie[2]: {=bool:?}, lbie[3]: {=bool:?}, timie[0]: {=bool:?}, timie[1]: {=bool:?}, timie[2]: {=bool:?}, timie[3]: {=bool:?}, sofie[0]: {=bool:?}, sofie[1]: {=bool:?}, sofie[2]: {=bool:?}, sofie[3]: {=bool:?}, eofie[0]: {=bool:?}, eofie[1]: {=bool:?}, eofie[2]: {=bool:?}, eofie[3]: {=bool:?}, spktie: {=bool:?}, ccfifofie: {=bool:?}, crcerrie: {=bool:?}, eccerrie: {=bool:?}, ceccerrie: {=bool:?}, iderrie: {=bool:?}, spkterrie: {=bool:?}, wderrie: {=bool:?}, syncerrie: {=bool:?} }}",
                self.lbie(0usize),
                self.lbie(1usize),
                self.lbie(2usize),
                self.lbie(3usize),
                self.timie(0usize),
                self.timie(1usize),
                self.timie(2usize),
                self.timie(3usize),
                self.sofie(0usize),
                self.sofie(1usize),
                self.sofie(2usize),
                self.sofie(3usize),
                self.eofie(0usize),
                self.eofie(1usize),
                self.eofie(2usize),
                self.eofie(3usize),
                self.spktie(),
                self.ccfifofie(),
                self.crcerrie(),
                self.eccerrie(),
                self.ceccerrie(),
                self.iderrie(),
                self.spkterrie(),
                self.wderrie(),
                self.syncerrie()
            )
        }
    }
    #[doc = "CSI-2 Host interrupt enable register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ier1(pub u32);
    impl Ier1 {
        #[doc = "SOT error interrupt enable on lane n."]
        #[must_use]
        #[inline(always)]
        pub const fn esotdlie(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 0usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "SOT error interrupt enable on lane n."]
        #[inline(always)]
        pub const fn set_esotdlie(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 0usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "SOT synchronization interrupt error enable on lane n."]
        #[must_use]
        #[inline(always)]
        pub const fn esotsyncdlie(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 1usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "SOT synchronization interrupt error enable on lane n."]
        #[inline(always)]
        pub const fn set_esotsyncdlie(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 1usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "D-PHY_RX lane n escape entry error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn eescdlie(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 2usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX lane n escape entry error interrupt enable."]
        #[inline(always)]
        pub const fn set_eescdlie(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 2usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "D-PHY_RX lane n low power data transmission synchronization error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn esyncescdlie(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 3usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX lane n low power data transmission synchronization error interrupt enable."]
        #[inline(always)]
        pub const fn set_esyncescdlie(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 3usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "D-PHY_RX lane n control error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ectrldlie(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 4usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX lane n control error interrupt enable."]
        #[inline(always)]
        pub const fn set_ectrldlie(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 4usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Ier1 {
        #[inline(always)]
        fn default() -> Ier1 {
            Ier1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ier1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ier1")
                .field("esotdlie[0]", &self.esotdlie(0usize))
                .field("esotdlie[1]", &self.esotdlie(1usize))
                .field("esotsyncdlie[0]", &self.esotsyncdlie(0usize))
                .field("esotsyncdlie[1]", &self.esotsyncdlie(1usize))
                .field("eescdlie[0]", &self.eescdlie(0usize))
                .field("eescdlie[1]", &self.eescdlie(1usize))
                .field("esyncescdlie[0]", &self.esyncescdlie(0usize))
                .field("esyncescdlie[1]", &self.esyncescdlie(1usize))
                .field("ectrldlie[0]", &self.ectrldlie(0usize))
                .field("ectrldlie[1]", &self.ectrldlie(1usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ier1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ier1 {{ esotdlie[0]: {=bool:?}, esotdlie[1]: {=bool:?}, esotsyncdlie[0]: {=bool:?}, esotsyncdlie[1]: {=bool:?}, eescdlie[0]: {=bool:?}, eescdlie[1]: {=bool:?}, esyncescdlie[0]: {=bool:?}, esyncescdlie[1]: {=bool:?}, ectrldlie[0]: {=bool:?}, ectrldlie[1]: {=bool:?} }}",
                self.esotdlie(0usize),
                self.esotdlie(1usize),
                self.esotsyncdlie(0usize),
                self.esotsyncdlie(1usize),
                self.eescdlie(0usize),
                self.eescdlie(1usize),
                self.esyncescdlie(0usize),
                self.esyncescdlie(1usize),
                self.ectrldlie(0usize),
                self.ectrldlie(1usize)
            )
        }
    }
    #[doc = "CSI-2 Host line/byte counter x configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lbcfgr(pub u32);
    impl Lbcfgr {
        #[doc = "Byte counter."]
        #[must_use]
        #[inline(always)]
        pub const fn bytecnt(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Byte counter."]
        #[inline(always)]
        pub const fn set_bytecnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Line counter."]
        #[must_use]
        #[inline(always)]
        pub const fn linecnt(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Line counter."]
        #[inline(always)]
        pub const fn set_linecnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Lbcfgr {
        #[inline(always)]
        fn default() -> Lbcfgr {
            Lbcfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Lbcfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lbcfgr")
                .field("bytecnt", &self.bytecnt())
                .field("linecnt", &self.linecnt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lbcfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Lbcfgr {{ bytecnt: {=u16:?}, linecnt: {=u16:?} }}",
                self.bytecnt(),
                self.linecnt()
            )
        }
    }
    #[doc = "CSI-2 Host lane merger configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lmcfgr(pub u32);
    impl Lmcfgr {
        #[doc = "Number of lanes."]
        #[must_use]
        #[inline(always)]
        pub const fn lanenb(&self) -> super::vals::Lanenb {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Lanenb::from_bits(val as u8)
        }
        #[doc = "Number of lanes."]
        #[inline(always)]
        pub const fn set_lanenb(&mut self, val: super::vals::Lanenb) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "Physical mapping of logical data lane 0."]
        #[must_use]
        #[inline(always)]
        pub const fn dl0map(&self) -> super::vals::Dlmap {
            let val = (self.0 >> 16usize) & 0x07;
            super::vals::Dlmap::from_bits(val as u8)
        }
        #[doc = "Physical mapping of logical data lane 0."]
        #[inline(always)]
        pub const fn set_dl0map(&mut self, val: super::vals::Dlmap) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val.to_bits() as u32) & 0x07) << 16usize);
        }
        #[doc = "Physical mapping of logical data lane 1."]
        #[must_use]
        #[inline(always)]
        pub const fn dl1map(&self) -> super::vals::Dlmap {
            let val = (self.0 >> 20usize) & 0x07;
            super::vals::Dlmap::from_bits(val as u8)
        }
        #[doc = "Physical mapping of logical data lane 1."]
        #[inline(always)]
        pub const fn set_dl1map(&mut self, val: super::vals::Dlmap) {
            self.0 = (self.0 & !(0x07 << 20usize)) | (((val.to_bits() as u32) & 0x07) << 20usize);
        }
    }
    impl Default for Lmcfgr {
        #[inline(always)]
        fn default() -> Lmcfgr {
            Lmcfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Lmcfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lmcfgr")
                .field("lanenb", &self.lanenb())
                .field("dl0map", &self.dl0map())
                .field("dl1map", &self.dl1map())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lmcfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Lmcfgr {{ lanenb: {:?}, dl0map: {:?}, dl1map: {:?} }}",
                self.lanenb(),
                self.dl0map(),
                self.dl1map()
            )
        }
    }
    #[doc = "CSI-2 Host DPHY_RX control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pcr(pub u32);
    impl Pcr {
        #[doc = "D-PHY_RX power down (active low). 0: power down the D-PHY_RX, 1: active state."]
        #[must_use]
        #[inline(always)]
        pub const fn npwrdown(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX power down (active low). 0: power down the D-PHY_RX, 1: active state."]
        #[inline(always)]
        pub const fn set_npwrdown(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Clock lane enable."]
        #[must_use]
        #[inline(always)]
        pub const fn clen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Clock lane enable."]
        #[inline(always)]
        pub const fn set_clen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "D-PHY_RX data lane n enable"]
        #[must_use]
        #[inline(always)]
        pub const fn dlen(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 2usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX data lane n enable"]
        #[inline(always)]
        pub const fn set_dlen(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 2usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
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
                .field("npwrdown", &self.npwrdown())
                .field("clen", &self.clen())
                .field("dlen[0]", &self.dlen(0usize))
                .field("dlen[1]", &self.dlen(1usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pcr {{ npwrdown: {=bool:?}, clen: {=bool:?}, dlen[0]: {=bool:?}, dlen[1]: {=bool:?} }}",
                self.npwrdown(),
                self.clen(),
                self.dlen(0usize),
                self.dlen(1usize)
            )
        }
    }
    #[doc = "CSI PHY frequency control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pfcr(pub u32);
    impl Pfcr {
        #[doc = "Configuration clock frequency range selection."]
        #[must_use]
        #[inline(always)]
        pub const fn ccfr(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Configuration clock frequency range selection."]
        #[inline(always)]
        pub const fn set_ccfr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "PHY high-speed frequency range selection."]
        #[must_use]
        #[inline(always)]
        pub const fn hsfr(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x7f;
            val as u8
        }
        #[doc = "PHY high-speed frequency range selection."]
        #[inline(always)]
        pub const fn set_hsfr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 8usize)) | (((val as u32) & 0x7f) << 8usize);
        }
        #[doc = "Data lane direction of lane 0."]
        #[must_use]
        #[inline(always)]
        pub const fn dld(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Data lane direction of lane 0."]
        #[inline(always)]
        pub const fn set_dld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Pfcr {
        #[inline(always)]
        fn default() -> Pfcr {
            Pfcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pfcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pfcr")
                .field("ccfr", &self.ccfr())
                .field("hsfr", &self.hsfr())
                .field("dld", &self.dld())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pfcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pfcr {{ ccfr: {=u8:?}, hsfr: {=u8:?}, dld: {=bool:?} }}",
                self.ccfr(),
                self.hsfr(),
                self.dld()
            )
        }
    }
    #[doc = "CSI PHY mode control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmcr(pub u32);
    impl Pmcr {
        #[doc = "Force to Rx mode the data lane n."]
        #[must_use]
        #[inline(always)]
        pub const fn frxmdl(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Force to Rx mode the data lane n."]
        #[inline(always)]
        pub const fn set_frxmdl(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Force to Tx Stop mode the data lane 0."]
        #[must_use]
        #[inline(always)]
        pub const fn ftxsmdl0(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Force to Tx Stop mode the data lane 0."]
        #[inline(always)]
        pub const fn set_ftxsmdl0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Disable turn-around data lane 0."]
        #[must_use]
        #[inline(always)]
        pub const fn dtdl(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Disable turn-around data lane 0."]
        #[inline(always)]
        pub const fn set_dtdl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Turn-around request data lane 0."]
        #[must_use]
        #[inline(always)]
        pub const fn rtdl0(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Turn-around request data lane 0."]
        #[inline(always)]
        pub const fn set_rtdl0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Tx ULP escape-mode data lane 0."]
        #[must_use]
        #[inline(always)]
        pub const fn tuesdl0(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Tx ULP escape-mode data lane 0."]
        #[inline(always)]
        pub const fn set_tuesdl0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Tx ULP exit sequence data lane 0."]
        #[must_use]
        #[inline(always)]
        pub const fn tuexdl0(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Tx ULP exit sequence data lane 0."]
        #[inline(always)]
        pub const fn set_tuexdl0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Pmcr {
        #[inline(always)]
        fn default() -> Pmcr {
            Pmcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pmcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pmcr")
                .field("frxmdl[0]", &self.frxmdl(0usize))
                .field("frxmdl[1]", &self.frxmdl(1usize))
                .field("ftxsmdl0", &self.ftxsmdl0())
                .field("dtdl", &self.dtdl())
                .field("rtdl0", &self.rtdl0())
                .field("tuesdl0", &self.tuesdl0())
                .field("tuexdl0", &self.tuexdl0())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pmcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pmcr {{ frxmdl[0]: {=bool:?}, frxmdl[1]: {=bool:?}, ftxsmdl0: {=bool:?}, dtdl: {=bool:?}, rtdl0: {=bool:?}, tuesdl0: {=bool:?}, tuexdl0: {=bool:?} }}",
                self.frxmdl(0usize),
                self.frxmdl(1usize),
                self.ftxsmdl0(),
                self.dtdl(),
                self.rtdl0(),
                self.tuesdl0(),
                self.tuexdl0()
            )
        }
    }
    #[doc = "CSI PHY reset control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Prcr(pub u32);
    impl Prcr {
        #[doc = "PHY enable. 0: PHY is disabled (D-PHY digital section held in reset), 1: PHY is enabled (out of reset)."]
        #[must_use]
        #[inline(always)]
        pub const fn pen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "PHY enable. 0: PHY is disabled (D-PHY digital section held in reset), 1: PHY is enabled (out of reset)."]
        #[inline(always)]
        pub const fn set_pen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Prcr {
        #[inline(always)]
        fn default() -> Prcr {
            Prcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Prcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Prcr").field("pen", &self.pen()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Prcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Prcr {{ pen: {=bool:?} }}", self.pen())
        }
    }
    #[doc = "CSI-2 Host program interrupt register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Prgitr(pub u32);
    impl Prgitr {
        #[doc = "Line/byte counter n linked to a virtual channel."]
        #[must_use]
        #[inline(always)]
        pub const fn lbvc(&self, n: usize) -> u8 {
            assert!(n < 4usize);
            let offs = 0usize + n * 4usize;
            let val = (self.0 >> offs) & 0x03;
            val as u8
        }
        #[doc = "Line/byte counter n linked to a virtual channel."]
        #[inline(always)]
        pub const fn set_lbvc(&mut self, n: usize, val: u8) {
            assert!(n < 4usize);
            let offs = 0usize + n * 4usize;
            self.0 = (self.0 & !(0x03 << offs)) | (((val as u32) & 0x03) << offs);
        }
        #[doc = "Line/byte counter n enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lben(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 3usize + n * 4usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Line/byte counter n enable."]
        #[inline(always)]
        pub const fn set_lben(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 3usize + n * 4usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "TIM n base time linked to a virtual channel."]
        #[must_use]
        #[inline(always)]
        pub const fn timvc(&self, n: usize) -> u8 {
            assert!(n < 4usize);
            let offs = 16usize + n * 4usize;
            let val = (self.0 >> offs) & 0x03;
            val as u8
        }
        #[doc = "TIM n base time linked to a virtual channel."]
        #[inline(always)]
        pub const fn set_timvc(&mut self, n: usize, val: u8) {
            assert!(n < 4usize);
            let offs = 16usize + n * 4usize;
            self.0 = (self.0 & !(0x03 << offs)) | (((val as u32) & 0x03) << offs);
        }
        #[doc = "TIM n base time starting from the EOF."]
        #[must_use]
        #[inline(always)]
        pub const fn timeof(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 18usize + n * 4usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "TIM n base time starting from the EOF."]
        #[inline(always)]
        pub const fn set_timeof(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 18usize + n * 4usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "TIM n base time enable."]
        #[must_use]
        #[inline(always)]
        pub const fn timen(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 19usize + n * 4usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "TIM n base time enable."]
        #[inline(always)]
        pub const fn set_timen(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 19usize + n * 4usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Prgitr {
        #[inline(always)]
        fn default() -> Prgitr {
            Prgitr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Prgitr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Prgitr")
                .field("lbvc[0]", &self.lbvc(0usize))
                .field("lbvc[1]", &self.lbvc(1usize))
                .field("lbvc[2]", &self.lbvc(2usize))
                .field("lbvc[3]", &self.lbvc(3usize))
                .field("lben[0]", &self.lben(0usize))
                .field("lben[1]", &self.lben(1usize))
                .field("lben[2]", &self.lben(2usize))
                .field("lben[3]", &self.lben(3usize))
                .field("timvc[0]", &self.timvc(0usize))
                .field("timvc[1]", &self.timvc(1usize))
                .field("timvc[2]", &self.timvc(2usize))
                .field("timvc[3]", &self.timvc(3usize))
                .field("timeof[0]", &self.timeof(0usize))
                .field("timeof[1]", &self.timeof(1usize))
                .field("timeof[2]", &self.timeof(2usize))
                .field("timeof[3]", &self.timeof(3usize))
                .field("timen[0]", &self.timen(0usize))
                .field("timen[1]", &self.timen(1usize))
                .field("timen[2]", &self.timen(2usize))
                .field("timen[3]", &self.timen(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Prgitr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Prgitr {{ lbvc[0]: {=u8:?}, lbvc[1]: {=u8:?}, lbvc[2]: {=u8:?}, lbvc[3]: {=u8:?}, lben[0]: {=bool:?}, lben[1]: {=bool:?}, lben[2]: {=bool:?}, lben[3]: {=bool:?}, timvc[0]: {=u8:?}, timvc[1]: {=u8:?}, timvc[2]: {=u8:?}, timvc[3]: {=u8:?}, timeof[0]: {=bool:?}, timeof[1]: {=bool:?}, timeof[2]: {=bool:?}, timeof[3]: {=bool:?}, timen[0]: {=bool:?}, timen[1]: {=bool:?}, timen[2]: {=bool:?}, timen[3]: {=bool:?} }}",
                self.lbvc(0usize),
                self.lbvc(1usize),
                self.lbvc(2usize),
                self.lbvc(3usize),
                self.lben(0usize),
                self.lben(1usize),
                self.lben(2usize),
                self.lben(3usize),
                self.timvc(0usize),
                self.timvc(1usize),
                self.timvc(2usize),
                self.timvc(3usize),
                self.timeof(0usize),
                self.timeof(1usize),
                self.timeof(2usize),
                self.timeof(3usize),
                self.timen(0usize),
                self.timen(1usize),
                self.timen(2usize),
                self.timen(3usize)
            )
        }
    }
    #[doc = "CSI PHY test control register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ptcr0(pub u32);
    impl Ptcr0 {
        #[doc = "Test-interface clock enable for the TDI bus into the PHY."]
        #[must_use]
        #[inline(always)]
        pub const fn tcken(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Test-interface clock enable for the TDI bus into the PHY."]
        #[inline(always)]
        pub const fn set_tcken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Test-interface reset enable for the TDI bus into the PHY."]
        #[must_use]
        #[inline(always)]
        pub const fn trsen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Test-interface reset enable for the TDI bus into the PHY."]
        #[inline(always)]
        pub const fn set_trsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Ptcr0 {
        #[inline(always)]
        fn default() -> Ptcr0 {
            Ptcr0(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ptcr0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ptcr0")
                .field("tcken", &self.tcken())
                .field("trsen", &self.trsen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ptcr0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ptcr0 {{ tcken: {=bool:?}, trsen: {=bool:?} }}",
                self.tcken(),
                self.trsen()
            )
        }
    }
    #[doc = "CSI PHY test control register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ptcr1(pub u32);
    impl Ptcr1 {
        #[doc = "Test-interface data in."]
        #[must_use]
        #[inline(always)]
        pub const fn tdi(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Test-interface data in."]
        #[inline(always)]
        pub const fn set_tdi(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Test-interface write mode selector."]
        #[must_use]
        #[inline(always)]
        pub const fn twm(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Test-interface write mode selector."]
        #[inline(always)]
        pub const fn set_twm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Ptcr1 {
        #[inline(always)]
        fn default() -> Ptcr1 {
            Ptcr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ptcr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ptcr1")
                .field("tdi", &self.tdi())
                .field("twm", &self.twm())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ptcr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ptcr1 {{ tdi: {=u8:?}, twm: {=bool:?} }}", self.tdi(), self.twm())
        }
    }
    #[doc = "CSI PHY test status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ptsr(pub u32);
    impl Ptsr {
        #[doc = "CSI PHY test interface data output bus for read-back and internal probing functionalities."]
        #[must_use]
        #[inline(always)]
        pub const fn tdo(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "CSI PHY test interface data output bus for read-back and internal probing functionalities."]
        #[inline(always)]
        pub const fn set_tdo(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Ptsr {
        #[inline(always)]
        fn default() -> Ptsr {
            Ptsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ptsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ptsr").field("tdo", &self.tdo()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ptsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ptsr {{ tdo: {=u8:?} }}", self.tdo())
        }
    }
    #[doc = "CSI-2 Host short packet data field register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Spdfr(pub u32);
    impl Spdfr {
        #[doc = "Data field."]
        #[must_use]
        #[inline(always)]
        pub const fn datafield(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Data field."]
        #[inline(always)]
        pub const fn set_datafield(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Data type class."]
        #[must_use]
        #[inline(always)]
        pub const fn datatype(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type class."]
        #[inline(always)]
        pub const fn set_datatype(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val as u32) & 0x3f) << 16usize);
        }
        #[doc = "Virtual channel."]
        #[must_use]
        #[inline(always)]
        pub const fn vchannel(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x03;
            val as u8
        }
        #[doc = "Virtual channel."]
        #[inline(always)]
        pub const fn set_vchannel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 22usize)) | (((val as u32) & 0x03) << 22usize);
        }
    }
    impl Default for Spdfr {
        #[inline(always)]
        fn default() -> Spdfr {
            Spdfr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Spdfr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Spdfr")
                .field("datafield", &self.datafield())
                .field("datatype", &self.datatype())
                .field("vchannel", &self.vchannel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Spdfr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Spdfr {{ datafield: {=u16:?}, datatype: {=u8:?}, vchannel: {=u8:?} }}",
                self.datafield(),
                self.datatype(),
                self.vchannel()
            )
        }
    }
    #[doc = "CSI-2 Host status register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr0(pub u32);
    impl Sr0 {
        #[doc = "Line/byte counter n flag."]
        #[must_use]
        #[inline(always)]
        pub const fn lbf(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Line/byte counter n flag."]
        #[inline(always)]
        pub const fn set_lbf(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Timer n flag."]
        #[must_use]
        #[inline(always)]
        pub const fn timf(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 4usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Timer n flag."]
        #[inline(always)]
        pub const fn set_timf(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 4usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "SOF flag for virtual channel n."]
        #[must_use]
        #[inline(always)]
        pub const fn soff(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 8usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "SOF flag for virtual channel n."]
        #[inline(always)]
        pub const fn set_soff(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 8usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "EOF flag for virtual channel n."]
        #[must_use]
        #[inline(always)]
        pub const fn eoff(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "EOF flag for virtual channel n."]
        #[inline(always)]
        pub const fn set_eoff(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 12usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Short packet flag."]
        #[must_use]
        #[inline(always)]
        pub const fn spktf(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Short packet flag."]
        #[inline(always)]
        pub const fn set_spktf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Virtual channel n state flag."]
        #[must_use]
        #[inline(always)]
        pub const fn vcstatef(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 17usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Virtual channel n state flag."]
        #[inline(always)]
        pub const fn set_vcstatef(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 17usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Clock changer FIFO full flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ccfifoff(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Clock changer FIFO full flag."]
        #[inline(always)]
        pub const fn set_ccfifoff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "CRC error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn crcerrf(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "CRC error flag."]
        #[inline(always)]
        pub const fn set_crcerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "ECC error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn eccerrf(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "ECC error flag."]
        #[inline(always)]
        pub const fn set_eccerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Corrected ECC error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ceccerrf(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Corrected ECC error flag."]
        #[inline(always)]
        pub const fn set_ceccerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Data type ID error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn iderrf(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Data type ID error flag."]
        #[inline(always)]
        pub const fn set_iderrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Short packet error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn spkterrf(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Short packet error flag."]
        #[inline(always)]
        pub const fn set_spkterrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Watchdog error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn wderrf(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Watchdog error flag."]
        #[inline(always)]
        pub const fn set_wderrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Invalid synchronization error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn syncerrf(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Invalid synchronization error flag."]
        #[inline(always)]
        pub const fn set_syncerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Sr0 {
        #[inline(always)]
        fn default() -> Sr0 {
            Sr0(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sr0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sr0")
                .field("lbf[0]", &self.lbf(0usize))
                .field("lbf[1]", &self.lbf(1usize))
                .field("lbf[2]", &self.lbf(2usize))
                .field("lbf[3]", &self.lbf(3usize))
                .field("timf[0]", &self.timf(0usize))
                .field("timf[1]", &self.timf(1usize))
                .field("timf[2]", &self.timf(2usize))
                .field("timf[3]", &self.timf(3usize))
                .field("soff[0]", &self.soff(0usize))
                .field("soff[1]", &self.soff(1usize))
                .field("soff[2]", &self.soff(2usize))
                .field("soff[3]", &self.soff(3usize))
                .field("eoff[0]", &self.eoff(0usize))
                .field("eoff[1]", &self.eoff(1usize))
                .field("eoff[2]", &self.eoff(2usize))
                .field("eoff[3]", &self.eoff(3usize))
                .field("spktf", &self.spktf())
                .field("vcstatef[0]", &self.vcstatef(0usize))
                .field("vcstatef[1]", &self.vcstatef(1usize))
                .field("vcstatef[2]", &self.vcstatef(2usize))
                .field("vcstatef[3]", &self.vcstatef(3usize))
                .field("ccfifoff", &self.ccfifoff())
                .field("crcerrf", &self.crcerrf())
                .field("eccerrf", &self.eccerrf())
                .field("ceccerrf", &self.ceccerrf())
                .field("iderrf", &self.iderrf())
                .field("spkterrf", &self.spkterrf())
                .field("wderrf", &self.wderrf())
                .field("syncerrf", &self.syncerrf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr0 {{ lbf[0]: {=bool:?}, lbf[1]: {=bool:?}, lbf[2]: {=bool:?}, lbf[3]: {=bool:?}, timf[0]: {=bool:?}, timf[1]: {=bool:?}, timf[2]: {=bool:?}, timf[3]: {=bool:?}, soff[0]: {=bool:?}, soff[1]: {=bool:?}, soff[2]: {=bool:?}, soff[3]: {=bool:?}, eoff[0]: {=bool:?}, eoff[1]: {=bool:?}, eoff[2]: {=bool:?}, eoff[3]: {=bool:?}, spktf: {=bool:?}, vcstatef[0]: {=bool:?}, vcstatef[1]: {=bool:?}, vcstatef[2]: {=bool:?}, vcstatef[3]: {=bool:?}, ccfifoff: {=bool:?}, crcerrf: {=bool:?}, eccerrf: {=bool:?}, ceccerrf: {=bool:?}, iderrf: {=bool:?}, spkterrf: {=bool:?}, wderrf: {=bool:?}, syncerrf: {=bool:?} }}",
                self.lbf(0usize),
                self.lbf(1usize),
                self.lbf(2usize),
                self.lbf(3usize),
                self.timf(0usize),
                self.timf(1usize),
                self.timf(2usize),
                self.timf(3usize),
                self.soff(0usize),
                self.soff(1usize),
                self.soff(2usize),
                self.soff(3usize),
                self.eoff(0usize),
                self.eoff(1usize),
                self.eoff(2usize),
                self.eoff(3usize),
                self.spktf(),
                self.vcstatef(0usize),
                self.vcstatef(1usize),
                self.vcstatef(2usize),
                self.vcstatef(3usize),
                self.ccfifoff(),
                self.crcerrf(),
                self.eccerrf(),
                self.ceccerrf(),
                self.iderrf(),
                self.spkterrf(),
                self.wderrf(),
                self.syncerrf()
            )
        }
    }
    #[doc = "CSI-2 Host status register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr1(pub u32);
    impl Sr1 {
        #[doc = "SOT error flag on lane n."]
        #[must_use]
        #[inline(always)]
        pub const fn esotdlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 0usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "SOT error flag on lane n."]
        #[inline(always)]
        pub const fn set_esotdlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 0usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "SOT synchronization error flag on lane n."]
        #[must_use]
        #[inline(always)]
        pub const fn esotsyncdlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 1usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "SOT synchronization error flag on lane n."]
        #[inline(always)]
        pub const fn set_esotsyncdlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 1usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "D-PHY_RX lane n escape entry error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn eescdlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 2usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX lane n escape entry error flag."]
        #[inline(always)]
        pub const fn set_eescdlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 2usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "D-PHY_RX lane n low-power data transmission synchronization error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn esyncescdlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 3usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX lane n low-power data transmission synchronization error flag."]
        #[inline(always)]
        pub const fn set_esyncescdlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 3usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "D-PHY_RX lane n control error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ectrldlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 4usize + n * 8usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX lane n control error flag."]
        #[inline(always)]
        pub const fn set_ectrldlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 4usize + n * 8usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "D-PHY_RX lane n high-speed reception active."]
        #[must_use]
        #[inline(always)]
        pub const fn actdlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 16usize + n * 6usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX lane n high-speed reception active."]
        #[inline(always)]
        pub const fn set_actdlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 16usize + n * 6usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "D-PHY_RX lane n receiver synchronization observed."]
        #[must_use]
        #[inline(always)]
        pub const fn syncdlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 17usize + n * 6usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX lane n receiver synchronization observed."]
        #[inline(always)]
        pub const fn set_syncdlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 17usize + n * 6usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "D-PHY_RX lane n high-speed skew calibration."]
        #[must_use]
        #[inline(always)]
        pub const fn skcaldlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 18usize + n * 6usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX lane n high-speed skew calibration."]
        #[inline(always)]
        pub const fn set_skcaldlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 18usize + n * 6usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "D-PHY_RX receiver data lane n in stop state."]
        #[must_use]
        #[inline(always)]
        pub const fn stopdlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 19usize + n * 6usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX receiver data lane n in stop state."]
        #[inline(always)]
        pub const fn set_stopdlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 19usize + n * 6usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "D-PHY_RX receiver ultra-low-power state (not) active on data lane n."]
        #[must_use]
        #[inline(always)]
        pub const fn ulpndlf(&self, n: usize) -> bool {
            assert!(n < 2usize);
            let offs = 20usize + n * 6usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX receiver ultra-low-power state (not) active on data lane n."]
        #[inline(always)]
        pub const fn set_ulpndlf(&mut self, n: usize, val: bool) {
            assert!(n < 2usize);
            let offs = 20usize + n * 6usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "D-PHY_RX receiver in stop state for the clock lane."]
        #[must_use]
        #[inline(always)]
        pub const fn stopclf(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX receiver in stop state for the clock lane."]
        #[inline(always)]
        pub const fn set_stopclf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "D-PHY_RX receiver ULP state (not) active."]
        #[must_use]
        #[inline(always)]
        pub const fn ulpnactf(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX receiver ULP state (not) active."]
        #[inline(always)]
        pub const fn set_ulpnactf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "D-PHY_RX receiver Ultra-Low power state (not) on clock lane."]
        #[must_use]
        #[inline(always)]
        pub const fn ulpnclf(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX receiver Ultra-Low power state (not) on clock lane."]
        #[inline(always)]
        pub const fn set_ulpnclf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "D-PHY_RX receiver clock active flag."]
        #[must_use]
        #[inline(always)]
        pub const fn actclf(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "D-PHY_RX receiver clock active flag."]
        #[inline(always)]
        pub const fn set_actclf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Sr1 {
        #[inline(always)]
        fn default() -> Sr1 {
            Sr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sr1")
                .field("esotdlf[0]", &self.esotdlf(0usize))
                .field("esotdlf[1]", &self.esotdlf(1usize))
                .field("esotsyncdlf[0]", &self.esotsyncdlf(0usize))
                .field("esotsyncdlf[1]", &self.esotsyncdlf(1usize))
                .field("eescdlf[0]", &self.eescdlf(0usize))
                .field("eescdlf[1]", &self.eescdlf(1usize))
                .field("esyncescdlf[0]", &self.esyncescdlf(0usize))
                .field("esyncescdlf[1]", &self.esyncescdlf(1usize))
                .field("ectrldlf[0]", &self.ectrldlf(0usize))
                .field("ectrldlf[1]", &self.ectrldlf(1usize))
                .field("actdlf[0]", &self.actdlf(0usize))
                .field("actdlf[1]", &self.actdlf(1usize))
                .field("syncdlf[0]", &self.syncdlf(0usize))
                .field("syncdlf[1]", &self.syncdlf(1usize))
                .field("skcaldlf[0]", &self.skcaldlf(0usize))
                .field("skcaldlf[1]", &self.skcaldlf(1usize))
                .field("stopdlf[0]", &self.stopdlf(0usize))
                .field("stopdlf[1]", &self.stopdlf(1usize))
                .field("ulpndlf[0]", &self.ulpndlf(0usize))
                .field("ulpndlf[1]", &self.ulpndlf(1usize))
                .field("stopclf", &self.stopclf())
                .field("ulpnactf", &self.ulpnactf())
                .field("ulpnclf", &self.ulpnclf())
                .field("actclf", &self.actclf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr1 {{ esotdlf[0]: {=bool:?}, esotdlf[1]: {=bool:?}, esotsyncdlf[0]: {=bool:?}, esotsyncdlf[1]: {=bool:?}, eescdlf[0]: {=bool:?}, eescdlf[1]: {=bool:?}, esyncescdlf[0]: {=bool:?}, esyncescdlf[1]: {=bool:?}, ectrldlf[0]: {=bool:?}, ectrldlf[1]: {=bool:?}, actdlf[0]: {=bool:?}, actdlf[1]: {=bool:?}, syncdlf[0]: {=bool:?}, syncdlf[1]: {=bool:?}, skcaldlf[0]: {=bool:?}, skcaldlf[1]: {=bool:?}, stopdlf[0]: {=bool:?}, stopdlf[1]: {=bool:?}, ulpndlf[0]: {=bool:?}, ulpndlf[1]: {=bool:?}, stopclf: {=bool:?}, ulpnactf: {=bool:?}, ulpnclf: {=bool:?}, actclf: {=bool:?} }}",
                self.esotdlf(0usize),
                self.esotdlf(1usize),
                self.esotsyncdlf(0usize),
                self.esotsyncdlf(1usize),
                self.eescdlf(0usize),
                self.eescdlf(1usize),
                self.esyncescdlf(0usize),
                self.esyncescdlf(1usize),
                self.ectrldlf(0usize),
                self.ectrldlf(1usize),
                self.actdlf(0usize),
                self.actdlf(1usize),
                self.syncdlf(0usize),
                self.syncdlf(1usize),
                self.skcaldlf(0usize),
                self.skcaldlf(1usize),
                self.stopdlf(0usize),
                self.stopdlf(1usize),
                self.ulpndlf(0usize),
                self.ulpndlf(1usize),
                self.stopclf(),
                self.ulpnactf(),
                self.ulpnclf(),
                self.actclf()
            )
        }
    }
    #[doc = "CSI-2 Host timer x configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Timcfgr(pub u32);
    impl Timcfgr {
        #[doc = "Clock cycle counter."]
        #[must_use]
        #[inline(always)]
        pub const fn count(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x01ff_ffff;
            val as u32
        }
        #[doc = "Clock cycle counter."]
        #[inline(always)]
        pub const fn set_count(&mut self, val: u32) {
            self.0 = (self.0 & !(0x01ff_ffff << 0usize)) | (((val as u32) & 0x01ff_ffff) << 0usize);
        }
    }
    impl Default for Timcfgr {
        #[inline(always)]
        fn default() -> Timcfgr {
            Timcfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Timcfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Timcfgr").field("count", &self.count()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Timcfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Timcfgr {{ count: {=u32:?} }}", self.count())
        }
    }
    #[doc = "CSI-2 Host virtual channel x configuration register 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Vccfgr1(pub u32);
    impl Vccfgr1 {
        #[doc = "All data types enable for the virtual channel x."]
        #[must_use]
        #[inline(always)]
        pub const fn alldt(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "All data types enable for the virtual channel x."]
        #[inline(always)]
        pub const fn set_alldt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Data type n enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dten(&self, n: usize) -> bool {
            assert!(n < 7usize);
            let offs = 1usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Data type n enable."]
        #[inline(always)]
        pub const fn set_dten(&mut self, n: usize, val: bool) {
            assert!(n < 7usize);
            let offs = 1usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Common format for all data types."]
        #[must_use]
        #[inline(always)]
        pub const fn cdtft(&self) -> super::vals::Dtft {
            let val = (self.0 >> 8usize) & 0x1f;
            super::vals::Dtft::from_bits(val as u8)
        }
        #[doc = "Common format for all data types."]
        #[inline(always)]
        pub const fn set_cdtft(&mut self, val: super::vals::Dtft) {
            self.0 = (self.0 & !(0x1f << 8usize)) | (((val.to_bits() as u32) & 0x1f) << 8usize);
        }
        #[doc = "Data type 0 class selection for virtual channel x."]
        #[must_use]
        #[inline(always)]
        pub const fn dt0(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type 0 class selection for virtual channel x."]
        #[inline(always)]
        pub const fn set_dt0(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val as u32) & 0x3f) << 16usize);
        }
        #[doc = "Data type 0 format."]
        #[must_use]
        #[inline(always)]
        pub const fn dt0ft(&self) -> super::vals::Dtft {
            let val = (self.0 >> 24usize) & 0x1f;
            super::vals::Dtft::from_bits(val as u8)
        }
        #[doc = "Data type 0 format."]
        #[inline(always)]
        pub const fn set_dt0ft(&mut self, val: super::vals::Dtft) {
            self.0 = (self.0 & !(0x1f << 24usize)) | (((val.to_bits() as u32) & 0x1f) << 24usize);
        }
    }
    impl Default for Vccfgr1 {
        #[inline(always)]
        fn default() -> Vccfgr1 {
            Vccfgr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Vccfgr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Vccfgr1")
                .field("alldt", &self.alldt())
                .field("dten[0]", &self.dten(0usize))
                .field("dten[1]", &self.dten(1usize))
                .field("dten[2]", &self.dten(2usize))
                .field("dten[3]", &self.dten(3usize))
                .field("dten[4]", &self.dten(4usize))
                .field("dten[5]", &self.dten(5usize))
                .field("dten[6]", &self.dten(6usize))
                .field("cdtft", &self.cdtft())
                .field("dt0", &self.dt0())
                .field("dt0ft", &self.dt0ft())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Vccfgr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Vccfgr1 {{ alldt: {=bool:?}, dten[0]: {=bool:?}, dten[1]: {=bool:?}, dten[2]: {=bool:?}, dten[3]: {=bool:?}, dten[4]: {=bool:?}, dten[5]: {=bool:?}, dten[6]: {=bool:?}, cdtft: {:?}, dt0: {=u8:?}, dt0ft: {:?} }}",
                self.alldt(),
                self.dten(0usize),
                self.dten(1usize),
                self.dten(2usize),
                self.dten(3usize),
                self.dten(4usize),
                self.dten(5usize),
                self.dten(6usize),
                self.cdtft(),
                self.dt0(),
                self.dt0ft()
            )
        }
    }
    #[doc = "CSI-2 Host virtual channel x configuration register 2"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Vccfgr2(pub u32);
    impl Vccfgr2 {
        #[doc = "Data type 1 class selection for virtual channel x."]
        #[must_use]
        #[inline(always)]
        pub const fn dt1(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type 1 class selection for virtual channel x."]
        #[inline(always)]
        pub const fn set_dt1(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Data type 1 format."]
        #[must_use]
        #[inline(always)]
        pub const fn dt1ft(&self) -> super::vals::Dtft {
            let val = (self.0 >> 8usize) & 0x1f;
            super::vals::Dtft::from_bits(val as u8)
        }
        #[doc = "Data type 1 format."]
        #[inline(always)]
        pub const fn set_dt1ft(&mut self, val: super::vals::Dtft) {
            self.0 = (self.0 & !(0x1f << 8usize)) | (((val.to_bits() as u32) & 0x1f) << 8usize);
        }
        #[doc = "Data type 2 class selection for virtual channel x."]
        #[must_use]
        #[inline(always)]
        pub const fn dt2(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type 2 class selection for virtual channel x."]
        #[inline(always)]
        pub const fn set_dt2(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val as u32) & 0x3f) << 16usize);
        }
        #[doc = "Data type 2 format."]
        #[must_use]
        #[inline(always)]
        pub const fn dt2ft(&self) -> super::vals::Dtft {
            let val = (self.0 >> 24usize) & 0x1f;
            super::vals::Dtft::from_bits(val as u8)
        }
        #[doc = "Data type 2 format."]
        #[inline(always)]
        pub const fn set_dt2ft(&mut self, val: super::vals::Dtft) {
            self.0 = (self.0 & !(0x1f << 24usize)) | (((val.to_bits() as u32) & 0x1f) << 24usize);
        }
    }
    impl Default for Vccfgr2 {
        #[inline(always)]
        fn default() -> Vccfgr2 {
            Vccfgr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Vccfgr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Vccfgr2")
                .field("dt1", &self.dt1())
                .field("dt1ft", &self.dt1ft())
                .field("dt2", &self.dt2())
                .field("dt2ft", &self.dt2ft())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Vccfgr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Vccfgr2 {{ dt1: {=u8:?}, dt1ft: {:?}, dt2: {=u8:?}, dt2ft: {:?} }}",
                self.dt1(),
                self.dt1ft(),
                self.dt2(),
                self.dt2ft()
            )
        }
    }
    #[doc = "CSI-2 Host virtual channel x configuration register 3"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Vccfgr3(pub u32);
    impl Vccfgr3 {
        #[doc = "Data type 3 class selection for virtual channel x."]
        #[must_use]
        #[inline(always)]
        pub const fn dt3(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type 3 class selection for virtual channel x."]
        #[inline(always)]
        pub const fn set_dt3(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Data type 3 format."]
        #[must_use]
        #[inline(always)]
        pub const fn dt3ft(&self) -> super::vals::Dtft {
            let val = (self.0 >> 8usize) & 0x1f;
            super::vals::Dtft::from_bits(val as u8)
        }
        #[doc = "Data type 3 format."]
        #[inline(always)]
        pub const fn set_dt3ft(&mut self, val: super::vals::Dtft) {
            self.0 = (self.0 & !(0x1f << 8usize)) | (((val.to_bits() as u32) & 0x1f) << 8usize);
        }
        #[doc = "Data type 4 class selection for virtual channel x."]
        #[must_use]
        #[inline(always)]
        pub const fn dt4(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type 4 class selection for virtual channel x."]
        #[inline(always)]
        pub const fn set_dt4(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val as u32) & 0x3f) << 16usize);
        }
        #[doc = "Data type 4 format."]
        #[must_use]
        #[inline(always)]
        pub const fn dt4ft(&self) -> super::vals::Dtft {
            let val = (self.0 >> 24usize) & 0x1f;
            super::vals::Dtft::from_bits(val as u8)
        }
        #[doc = "Data type 4 format."]
        #[inline(always)]
        pub const fn set_dt4ft(&mut self, val: super::vals::Dtft) {
            self.0 = (self.0 & !(0x1f << 24usize)) | (((val.to_bits() as u32) & 0x1f) << 24usize);
        }
    }
    impl Default for Vccfgr3 {
        #[inline(always)]
        fn default() -> Vccfgr3 {
            Vccfgr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Vccfgr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Vccfgr3")
                .field("dt3", &self.dt3())
                .field("dt3ft", &self.dt3ft())
                .field("dt4", &self.dt4())
                .field("dt4ft", &self.dt4ft())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Vccfgr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Vccfgr3 {{ dt3: {=u8:?}, dt3ft: {:?}, dt4: {=u8:?}, dt4ft: {:?} }}",
                self.dt3(),
                self.dt3ft(),
                self.dt4(),
                self.dt4ft()
            )
        }
    }
    #[doc = "CSI-2 Host virtual channel x configuration register 4"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Vccfgr4(pub u32);
    impl Vccfgr4 {
        #[doc = "Data type 5 class selection for virtual channel x."]
        #[must_use]
        #[inline(always)]
        pub const fn dt5(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type 5 class selection for virtual channel x."]
        #[inline(always)]
        pub const fn set_dt5(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Data type 5 format."]
        #[must_use]
        #[inline(always)]
        pub const fn dt5ft(&self) -> super::vals::Dtft {
            let val = (self.0 >> 8usize) & 0x1f;
            super::vals::Dtft::from_bits(val as u8)
        }
        #[doc = "Data type 5 format."]
        #[inline(always)]
        pub const fn set_dt5ft(&mut self, val: super::vals::Dtft) {
            self.0 = (self.0 & !(0x1f << 8usize)) | (((val.to_bits() as u32) & 0x1f) << 8usize);
        }
        #[doc = "Data type 6 class selection for virtual channel x."]
        #[must_use]
        #[inline(always)]
        pub const fn dt6(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x3f;
            val as u8
        }
        #[doc = "Data type 6 class selection for virtual channel x."]
        #[inline(always)]
        pub const fn set_dt6(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val as u32) & 0x3f) << 16usize);
        }
        #[doc = "Data type 6 format."]
        #[must_use]
        #[inline(always)]
        pub const fn dt6ft(&self) -> super::vals::Dtft {
            let val = (self.0 >> 24usize) & 0x1f;
            super::vals::Dtft::from_bits(val as u8)
        }
        #[doc = "Data type 6 format."]
        #[inline(always)]
        pub const fn set_dt6ft(&mut self, val: super::vals::Dtft) {
            self.0 = (self.0 & !(0x1f << 24usize)) | (((val.to_bits() as u32) & 0x1f) << 24usize);
        }
    }
    impl Default for Vccfgr4 {
        #[inline(always)]
        fn default() -> Vccfgr4 {
            Vccfgr4(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Vccfgr4 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Vccfgr4")
                .field("dt5", &self.dt5())
                .field("dt5ft", &self.dt5ft())
                .field("dt6", &self.dt6())
                .field("dt6ft", &self.dt6ft())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Vccfgr4 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Vccfgr4 {{ dt5: {=u8:?}, dt5ft: {:?}, dt6: {=u8:?}, dt6ft: {:?} }}",
                self.dt5(),
                self.dt5ft(),
                self.dt6(),
                self.dt6ft()
            )
        }
    }
    #[doc = "CSI-2 Host watchdog register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wdr(pub u32);
    impl Wdr {
        #[doc = "Watchdog counter."]
        #[must_use]
        #[inline(always)]
        pub const fn cnt(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Watchdog counter."]
        #[inline(always)]
        pub const fn set_cnt(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Wdr {
        #[inline(always)]
        fn default() -> Wdr {
            Wdr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wdr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wdr").field("cnt", &self.cnt()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wdr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Wdr {{ cnt: {=u32:?} }}", self.cnt())
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dlmap {
        _RESERVED_0 = 0x0,
        #[doc = "Physical data lane connected to logical data lane 0"]
        LogicalLane0 = 0x01,
        #[doc = "Physical data lane connected to logical data lane 1"]
        LogicalLane1 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Dlmap {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dlmap {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dlmap {
        #[inline(always)]
        fn from(val: u8) -> Dlmap {
            Dlmap::from_bits(val)
        }
    }
    impl From<Dlmap> for u8 {
        #[inline(always)]
        fn from(val: Dlmap) -> u8 {
            Dlmap::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dtft {
        #[doc = "6-bit words (for example RAW6, RGB666)"]
        Bpp6 = 0x0,
        #[doc = "7-bit words (for example RAW7)"]
        Bpp7 = 0x01,
        #[doc = "8-bit words (for example RAW8, YUV 8 bits, RGB888, RGB444, RGB555, RGB565, JPEG)"]
        Bpp8 = 0x02,
        #[doc = "10-bit words (for example RAW10, YUV 10 bits)"]
        Bpp10 = 0x03,
        #[doc = "12-bit words (for example RAW12)"]
        Bpp12 = 0x04,
        #[doc = "14-bit words (for example RAW14)"]
        Bpp14 = 0x05,
        #[doc = "16-bit words (for example RAW16)"]
        Bpp16 = 0x06,
        _RESERVED_7 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        _RESERVED_10 = 0x10,
        _RESERVED_11 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
    }
    impl Dtft {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dtft {
            unsafe { core::mem::transmute(val & 0x1f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dtft {
        #[inline(always)]
        fn from(val: u8) -> Dtft {
            Dtft::from_bits(val)
        }
    }
    impl From<Dtft> for u8 {
        #[inline(always)]
        fn from(val: Dtft) -> u8 {
            Dtft::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lanenb {
        _RESERVED_0 = 0x0,
        #[doc = "1 lane for the reception"]
        Lanes1 = 0x01,
        #[doc = "2 lanes for the reception"]
        Lanes2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Lanenb {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lanenb {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lanenb {
        #[inline(always)]
        fn from(val: u8) -> Lanenb {
            Lanenb::from_bits(val)
        }
    }
    impl From<Lanenb> for u8 {
        #[inline(always)]
        fn from(val: Lanenb) -> u8 {
            Lanenb::to_bits(val)
        }
    }
}
