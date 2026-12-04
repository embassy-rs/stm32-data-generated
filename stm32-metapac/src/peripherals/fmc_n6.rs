#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Flexible memory controller"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Fmc {
    ptr: *mut u8,
}
unsafe impl Send for Fmc {}
unsafe impl Sync for Fmc {}
impl Fmc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "SRAM/NOR-Flash chip-select control register 1"]
    #[inline(always)]
    pub const fn bcr1(self) -> crate::common::Reg<regs::Bcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "SRAM/NOR-Flash chip-select timing registers 1-4"]
    #[inline(always)]
    pub const fn btr(self, n: usize) -> crate::common::Reg<regs::Btr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize + n * 8usize) as _) }
    }
    #[doc = "SRAM/NOR-Flash chip-select control registers 2-4"]
    #[inline(always)]
    pub const fn bcr(self, n: usize) -> crate::common::Reg<regs::Bcr, crate::common::RW> {
        assert!(n < 3usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize + n * 8usize) as _) }
    }
    #[doc = "FMC common configuration register"]
    #[inline(always)]
    pub const fn cfgr(self) -> crate::common::Reg<regs::Cfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "NAND Flash control register"]
    #[inline(always)]
    pub const fn pcr(self) -> crate::common::Reg<regs::Pcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "FMC status register"]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
    #[doc = "Common memory space timing register."]
    #[inline(always)]
    pub const fn pmem(self) -> crate::common::Reg<regs::Pmem, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x88usize) as _) }
    }
    #[doc = "Attribute memory space timing register."]
    #[inline(always)]
    pub const fn patt(self) -> crate::common::Reg<regs::Patt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x8cusize) as _) }
    }
    #[doc = "Hamming parity result register"]
    #[inline(always)]
    pub const fn hpr(self) -> crate::common::Reg<regs::Hpr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x90usize) as _) }
    }
    #[doc = "Hamming ECC result register (HECCR in the reference manual)"]
    #[inline(always)]
    pub const fn eccr(self) -> crate::common::Reg<regs::Eccr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x94usize) as _) }
    }
    #[doc = "SRAM/NOR-Flash write timing registers 1-4"]
    #[inline(always)]
    pub const fn bwtr(self, n: usize) -> crate::common::Reg<regs::Bwtr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0104usize + n * 8usize) as _) }
    }
    #[doc = "SDRAM control registers 1-2"]
    #[inline(always)]
    pub const fn sdcr(self, n: usize) -> crate::common::Reg<regs::Sdcr, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0140usize + n * 4usize) as _) }
    }
    #[doc = "SDRAM timing register (common to both SDRAM devices)"]
    #[inline(always)]
    pub const fn sdtr(self) -> crate::common::Reg<regs::Sdtr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0148usize) as _) }
    }
    #[doc = "SDRAM Command Mode register."]
    #[inline(always)]
    pub const fn sdcmr(self) -> crate::common::Reg<regs::Sdcmr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0150usize) as _) }
    }
    #[doc = "SDRAM refresh timer register."]
    #[inline(always)]
    pub const fn sdrtr(self) -> crate::common::Reg<regs::Sdrtr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0154usize) as _) }
    }
    #[doc = "SDRAM status register."]
    #[inline(always)]
    pub const fn sdsr(self) -> crate::common::Reg<regs::Sdsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0158usize) as _) }
    }
    #[doc = "NAND interrupt enable register"]
    #[inline(always)]
    pub const fn ier(self) -> crate::common::Reg<regs::Ier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0180usize) as _) }
    }
    #[doc = "NAND interrupt status register"]
    #[inline(always)]
    pub const fn isr(self) -> crate::common::Reg<regs::Isr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0184usize) as _) }
    }
    #[doc = "NAND interrupt clear register"]
    #[inline(always)]
    pub const fn icr(self) -> crate::common::Reg<regs::Icr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0188usize) as _) }
    }
    #[doc = "Command Sequencer control register."]
    #[inline(always)]
    pub const fn csqcr(self) -> crate::common::Reg<regs::Csqcr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize) as _) }
    }
    #[doc = "Command Sequencer configuration register 1."]
    #[inline(always)]
    pub const fn csqcfgr1(self) -> crate::common::Reg<regs::Csqcfgr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0204usize) as _) }
    }
    #[doc = "Command Sequencer configuration register 2."]
    #[inline(always)]
    pub const fn csqcfgr2(self) -> crate::common::Reg<regs::Csqcfgr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0208usize) as _) }
    }
    #[doc = "Command Sequencer configuration register 3."]
    #[inline(always)]
    pub const fn csqcfgr3(self) -> crate::common::Reg<regs::Csqcfgr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x020cusize) as _) }
    }
    #[doc = "Command Sequencer address register 1."]
    #[inline(always)]
    pub const fn csqar1(self) -> crate::common::Reg<regs::Csqar1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0210usize) as _) }
    }
    #[doc = "Command Sequencer address register 2."]
    #[inline(always)]
    pub const fn csqar2(self) -> crate::common::Reg<regs::Csqar2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0214usize) as _) }
    }
    #[doc = "Command Sequencer interrupt enable register."]
    #[inline(always)]
    pub const fn csqier(self) -> crate::common::Reg<regs::Csqier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0220usize) as _) }
    }
    #[doc = "Command Sequencer interrupt status register."]
    #[inline(always)]
    pub const fn csqisr(self) -> crate::common::Reg<regs::Csqisr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0224usize) as _) }
    }
    #[doc = "Command Sequencer interrupt clear register."]
    #[inline(always)]
    pub const fn csqicr(self) -> crate::common::Reg<regs::Csqicr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0228usize) as _) }
    }
    #[doc = "Command Sequencer error mapping status register."]
    #[inline(always)]
    pub const fn csqemsr(self) -> crate::common::Reg<regs::Csqemsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0230usize) as _) }
    }
    #[doc = "BCH interrupt enable register."]
    #[inline(always)]
    pub const fn bchier(self) -> crate::common::Reg<regs::Bchier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0250usize) as _) }
    }
    #[doc = "BCH interrupt status register."]
    #[inline(always)]
    pub const fn bchisr(self) -> crate::common::Reg<regs::Bchisr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0254usize) as _) }
    }
    #[doc = "BCH interrupt clear register."]
    #[inline(always)]
    pub const fn bchicr(self) -> crate::common::Reg<regs::Bchicr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0258usize) as _) }
    }
    #[doc = "BCH parity bits registers 1-4 (only bits 7:0 of BCHPBR4 are valid, BCHPB\\[103:96\\])"]
    #[inline(always)]
    pub const fn bchpbr(self, n: usize) -> crate::common::Reg<regs::Bchpbr, crate::common::R> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0260usize + n * 4usize) as _) }
    }
    #[doc = "BCH decoder status register 0."]
    #[inline(always)]
    pub const fn bchdsr0(self) -> crate::common::Reg<regs::Bchdsr0, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x027cusize) as _) }
    }
    #[doc = "BCH decoder status register 1."]
    #[inline(always)]
    pub const fn bchdsr1(self) -> crate::common::Reg<regs::Bchdsr1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0280usize) as _) }
    }
    #[doc = "BCH decoder status register 2."]
    #[inline(always)]
    pub const fn bchdsr2(self) -> crate::common::Reg<regs::Bchdsr2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0284usize) as _) }
    }
    #[doc = "BCH decoder status register 3."]
    #[inline(always)]
    pub const fn bchdsr3(self) -> crate::common::Reg<regs::Bchdsr3, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0288usize) as _) }
    }
    #[doc = "BCH decoder status register 4."]
    #[inline(always)]
    pub const fn bchdsr4(self) -> crate::common::Reg<regs::Bchdsr4, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x028cusize) as _) }
    }
}
pub mod regs {
    #[doc = "BCH decoder status register 0."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bchdsr0(pub u32);
    impl Bchdsr0 {
        #[doc = "Decoder uncorrectable error."]
        #[must_use]
        #[inline(always)]
        pub const fn due(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Decoder uncorrectable error."]
        #[inline(always)]
        pub const fn set_due(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Decoder error found."]
        #[must_use]
        #[inline(always)]
        pub const fn def(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Decoder error found."]
        #[inline(always)]
        pub const fn set_def(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Decoder error number."]
        #[must_use]
        #[inline(always)]
        pub const fn den(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Decoder error number."]
        #[inline(always)]
        pub const fn set_den(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Bchdsr0 {
        #[inline(always)]
        fn default() -> Bchdsr0 {
            Bchdsr0(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bchdsr0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bchdsr0")
                .field("due", &self.due())
                .field("def", &self.def())
                .field("den", &self.den())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bchdsr0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bchdsr0 {{ due: {=bool:?}, def: {=bool:?}, den: {=u8:?} }}",
                self.due(),
                self.def(),
                self.den()
            )
        }
    }
    #[doc = "BCH decoder status register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bchdsr1(pub u32);
    impl Bchdsr1 {
        #[doc = "Error bit position 1."]
        #[must_use]
        #[inline(always)]
        pub const fn ebp1(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x1fff;
            val as u16
        }
        #[doc = "Error bit position 1."]
        #[inline(always)]
        pub const fn set_ebp1(&mut self, val: u16) {
            self.0 = (self.0 & !(0x1fff << 0usize)) | (((val as u32) & 0x1fff) << 0usize);
        }
        #[doc = "Error bit position 2."]
        #[must_use]
        #[inline(always)]
        pub const fn ebp2(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x1fff;
            val as u16
        }
        #[doc = "Error bit position 2."]
        #[inline(always)]
        pub const fn set_ebp2(&mut self, val: u16) {
            self.0 = (self.0 & !(0x1fff << 16usize)) | (((val as u32) & 0x1fff) << 16usize);
        }
    }
    impl Default for Bchdsr1 {
        #[inline(always)]
        fn default() -> Bchdsr1 {
            Bchdsr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bchdsr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bchdsr1")
                .field("ebp1", &self.ebp1())
                .field("ebp2", &self.ebp2())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bchdsr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bchdsr1 {{ ebp1: {=u16:?}, ebp2: {=u16:?} }}",
                self.ebp1(),
                self.ebp2()
            )
        }
    }
    #[doc = "BCH decoder status register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bchdsr2(pub u32);
    impl Bchdsr2 {
        #[doc = "Error bit position 3."]
        #[must_use]
        #[inline(always)]
        pub const fn ebp3(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x1fff;
            val as u16
        }
        #[doc = "Error bit position 3."]
        #[inline(always)]
        pub const fn set_ebp3(&mut self, val: u16) {
            self.0 = (self.0 & !(0x1fff << 0usize)) | (((val as u32) & 0x1fff) << 0usize);
        }
        #[doc = "Error bit position 4."]
        #[must_use]
        #[inline(always)]
        pub const fn ebp4(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x1fff;
            val as u16
        }
        #[doc = "Error bit position 4."]
        #[inline(always)]
        pub const fn set_ebp4(&mut self, val: u16) {
            self.0 = (self.0 & !(0x1fff << 16usize)) | (((val as u32) & 0x1fff) << 16usize);
        }
    }
    impl Default for Bchdsr2 {
        #[inline(always)]
        fn default() -> Bchdsr2 {
            Bchdsr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bchdsr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bchdsr2")
                .field("ebp3", &self.ebp3())
                .field("ebp4", &self.ebp4())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bchdsr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bchdsr2 {{ ebp3: {=u16:?}, ebp4: {=u16:?} }}",
                self.ebp3(),
                self.ebp4()
            )
        }
    }
    #[doc = "BCH decoder status register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bchdsr3(pub u32);
    impl Bchdsr3 {
        #[doc = "Error bit position 5."]
        #[must_use]
        #[inline(always)]
        pub const fn ebp5(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x1fff;
            val as u16
        }
        #[doc = "Error bit position 5."]
        #[inline(always)]
        pub const fn set_ebp5(&mut self, val: u16) {
            self.0 = (self.0 & !(0x1fff << 0usize)) | (((val as u32) & 0x1fff) << 0usize);
        }
        #[doc = "Error bit position 6."]
        #[must_use]
        #[inline(always)]
        pub const fn ebp6(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x1fff;
            val as u16
        }
        #[doc = "Error bit position 6."]
        #[inline(always)]
        pub const fn set_ebp6(&mut self, val: u16) {
            self.0 = (self.0 & !(0x1fff << 16usize)) | (((val as u32) & 0x1fff) << 16usize);
        }
    }
    impl Default for Bchdsr3 {
        #[inline(always)]
        fn default() -> Bchdsr3 {
            Bchdsr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bchdsr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bchdsr3")
                .field("ebp5", &self.ebp5())
                .field("ebp6", &self.ebp6())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bchdsr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bchdsr3 {{ ebp5: {=u16:?}, ebp6: {=u16:?} }}",
                self.ebp5(),
                self.ebp6()
            )
        }
    }
    #[doc = "BCH decoder status register 4."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bchdsr4(pub u32);
    impl Bchdsr4 {
        #[doc = "Error bit position 7."]
        #[must_use]
        #[inline(always)]
        pub const fn ebp7(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x1fff;
            val as u16
        }
        #[doc = "Error bit position 7."]
        #[inline(always)]
        pub const fn set_ebp7(&mut self, val: u16) {
            self.0 = (self.0 & !(0x1fff << 0usize)) | (((val as u32) & 0x1fff) << 0usize);
        }
        #[doc = "Error bit position 8."]
        #[must_use]
        #[inline(always)]
        pub const fn ebp8(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x1fff;
            val as u16
        }
        #[doc = "Error bit position 8."]
        #[inline(always)]
        pub const fn set_ebp8(&mut self, val: u16) {
            self.0 = (self.0 & !(0x1fff << 16usize)) | (((val as u32) & 0x1fff) << 16usize);
        }
    }
    impl Default for Bchdsr4 {
        #[inline(always)]
        fn default() -> Bchdsr4 {
            Bchdsr4(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bchdsr4 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bchdsr4")
                .field("ebp7", &self.ebp7())
                .field("ebp8", &self.ebp8())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bchdsr4 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bchdsr4 {{ ebp7: {=u16:?}, ebp8: {=u16:?} }}",
                self.ebp7(),
                self.ebp8()
            )
        }
    }
    #[doc = "BCH interrupt clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bchicr(pub u32);
    impl Bchicr {
        #[doc = "Clear decoder uncorrectable error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cduef(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Clear decoder uncorrectable error flag."]
        #[inline(always)]
        pub const fn set_cduef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Clear decoder error ready flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cderf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Clear decoder error ready flag."]
        #[inline(always)]
        pub const fn set_cderf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Clear decoder error found flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cdeff(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Clear decoder error found flag."]
        #[inline(always)]
        pub const fn set_cdeff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Clear decoder syndrome ready flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cdsrf(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Clear decoder syndrome ready flag."]
        #[inline(always)]
        pub const fn set_cdsrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Clear encoder parity bits ready flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cepbrf(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Clear encoder parity bits ready flag."]
        #[inline(always)]
        pub const fn set_cepbrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for Bchicr {
        #[inline(always)]
        fn default() -> Bchicr {
            Bchicr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bchicr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bchicr")
                .field("cduef", &self.cduef())
                .field("cderf", &self.cderf())
                .field("cdeff", &self.cdeff())
                .field("cdsrf", &self.cdsrf())
                .field("cepbrf", &self.cepbrf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bchicr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bchicr {{ cduef: {=bool:?}, cderf: {=bool:?}, cdeff: {=bool:?}, cdsrf: {=bool:?}, cepbrf: {=bool:?} }}",
                self.cduef(),
                self.cderf(),
                self.cdeff(),
                self.cdsrf(),
                self.cepbrf()
            )
        }
    }
    #[doc = "BCH interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bchier(pub u32);
    impl Bchier {
        #[doc = "Decoder uncorrectable error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dueie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Decoder uncorrectable error interrupt enable."]
        #[inline(always)]
        pub const fn set_dueie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Decoder error ready interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn derie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Decoder error ready interrupt enable."]
        #[inline(always)]
        pub const fn set_derie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Decoder error found interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn defie(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Decoder error found interrupt enable."]
        #[inline(always)]
        pub const fn set_defie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Decoder syndrome ready interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dsrie(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Decoder syndrome ready interrupt enable."]
        #[inline(always)]
        pub const fn set_dsrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Encoder parity bits ready interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn epbrie(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Encoder parity bits ready interrupt enable."]
        #[inline(always)]
        pub const fn set_epbrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for Bchier {
        #[inline(always)]
        fn default() -> Bchier {
            Bchier(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bchier {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bchier")
                .field("dueie", &self.dueie())
                .field("derie", &self.derie())
                .field("defie", &self.defie())
                .field("dsrie", &self.dsrie())
                .field("epbrie", &self.epbrie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bchier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bchier {{ dueie: {=bool:?}, derie: {=bool:?}, defie: {=bool:?}, dsrie: {=bool:?}, epbrie: {=bool:?} }}",
                self.dueie(),
                self.derie(),
                self.defie(),
                self.dsrie(),
                self.epbrie()
            )
        }
    }
    #[doc = "BCH interrupt status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bchisr(pub u32);
    impl Bchisr {
        #[doc = "Decoder uncorrectable error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn duef(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Decoder uncorrectable error flag."]
        #[inline(always)]
        pub const fn set_duef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Decoder error ready flag."]
        #[must_use]
        #[inline(always)]
        pub const fn derf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Decoder error ready flag."]
        #[inline(always)]
        pub const fn set_derf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Decoder error found flag."]
        #[must_use]
        #[inline(always)]
        pub const fn deff(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Decoder error found flag."]
        #[inline(always)]
        pub const fn set_deff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Decoder syndrome ready flag."]
        #[must_use]
        #[inline(always)]
        pub const fn dsrf(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Decoder syndrome ready flag."]
        #[inline(always)]
        pub const fn set_dsrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Encoder parity bits ready flag."]
        #[must_use]
        #[inline(always)]
        pub const fn epbrf(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Encoder parity bits ready flag."]
        #[inline(always)]
        pub const fn set_epbrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for Bchisr {
        #[inline(always)]
        fn default() -> Bchisr {
            Bchisr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bchisr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bchisr")
                .field("duef", &self.duef())
                .field("derf", &self.derf())
                .field("deff", &self.deff())
                .field("dsrf", &self.dsrf())
                .field("epbrf", &self.epbrf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bchisr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bchisr {{ duef: {=bool:?}, derf: {=bool:?}, deff: {=bool:?}, dsrf: {=bool:?}, epbrf: {=bool:?} }}",
                self.duef(),
                self.derf(),
                self.deff(),
                self.dsrf(),
                self.epbrf()
            )
        }
    }
    #[doc = "BCH parity bits register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bchpbr(pub u32);
    impl Bchpbr {
        #[doc = "BCH parity bits."]
        #[must_use]
        #[inline(always)]
        pub const fn bchpb(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "BCH parity bits."]
        #[inline(always)]
        pub const fn set_bchpb(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Bchpbr {
        #[inline(always)]
        fn default() -> Bchpbr {
            Bchpbr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bchpbr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bchpbr").field("bchpb", &self.bchpb()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bchpbr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Bchpbr {{ bchpb: {=u32:?} }}", self.bchpb())
        }
    }
    #[doc = "SRAM/NOR-Flash chip-select control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bcr(pub u32);
    impl Bcr {
        #[doc = "Memory bank enable bit Enables the memory bank. After reset Bank1 is enabled, all others are disabled. Accessing a disabled bank causes an ERROR on AHB bus."]
        #[must_use]
        #[inline(always)]
        pub const fn mbken(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Memory bank enable bit Enables the memory bank. After reset Bank1 is enabled, all others are disabled. Accessing a disabled bank causes an ERROR on AHB bus."]
        #[inline(always)]
        pub const fn set_mbken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Address/data multiplexing enable bit When this bit is set, the address and data values are multiplexed on the data bus, valid only with NOR and PSRAM memories:."]
        #[must_use]
        #[inline(always)]
        pub const fn muxen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Address/data multiplexing enable bit When this bit is set, the address and data values are multiplexed on the data bus, valid only with NOR and PSRAM memories:."]
        #[inline(always)]
        pub const fn set_muxen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Memory type Defines the type of external memory attached to the corresponding memory bank."]
        #[must_use]
        #[inline(always)]
        pub const fn mtyp(&self) -> super::vals::Mtyp {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Mtyp::from_bits(val as u8)
        }
        #[doc = "Memory type Defines the type of external memory attached to the corresponding memory bank."]
        #[inline(always)]
        pub const fn set_mtyp(&mut self, val: super::vals::Mtyp) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "Memory data bus width Defines the external memory device width, valid for all type of memories."]
        #[must_use]
        #[inline(always)]
        pub const fn mwid(&self) -> super::vals::Mwid {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Mwid::from_bits(val as u8)
        }
        #[doc = "Memory data bus width Defines the external memory device width, valid for all type of memories."]
        #[inline(always)]
        pub const fn set_mwid(&mut self, val: super::vals::Mwid) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "Burst enable bit This bit enables/disables synchronous accesses during read operations. It is valid only for synchronous memories operating in Burst mode."]
        #[must_use]
        #[inline(always)]
        pub const fn bursten(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Burst enable bit This bit enables/disables synchronous accesses during read operations. It is valid only for synchronous memories operating in Burst mode."]
        #[inline(always)]
        pub const fn set_bursten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Wait signal polarity bit Defines the polarity of the wait signal from memory used for either in Synchronous or Asynchronous mode."]
        #[must_use]
        #[inline(always)]
        pub const fn waitpol(&self) -> super::vals::Waitpol {
            let val = (self.0 >> 9usize) & 0x01;
            super::vals::Waitpol::from_bits(val as u8)
        }
        #[doc = "Wait signal polarity bit Defines the polarity of the wait signal from memory used for either in Synchronous or Asynchronous mode."]
        #[inline(always)]
        pub const fn set_waitpol(&mut self, val: super::vals::Waitpol) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
        }
        #[doc = "Wait timing configuration The NWAIT signal indicates whether the data from the memory are valid or if a wait state must be inserted when accessing the memory in Synchronous mode. This configuration bit determines if NWAIT is asserted by the memory one clock cycle before the wait state or during the wait state:."]
        #[must_use]
        #[inline(always)]
        pub const fn waitcfg(&self) -> super::vals::Waitcfg {
            let val = (self.0 >> 11usize) & 0x01;
            super::vals::Waitcfg::from_bits(val as u8)
        }
        #[doc = "Wait timing configuration The NWAIT signal indicates whether the data from the memory are valid or if a wait state must be inserted when accessing the memory in Synchronous mode. This configuration bit determines if NWAIT is asserted by the memory one clock cycle before the wait state or during the wait state:."]
        #[inline(always)]
        pub const fn set_waitcfg(&mut self, val: super::vals::Waitcfg) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
        }
        #[doc = "Write enable bit This bit indicates whether write operations are enabled/disabled in the bank by the FMC."]
        #[must_use]
        #[inline(always)]
        pub const fn wren(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Write enable bit This bit indicates whether write operations are enabled/disabled in the bank by the FMC."]
        #[inline(always)]
        pub const fn set_wren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Wait enable bit This bit enables/disables wait-state insertion via the NWAIT signal when accessing the memory in Synchronous mode."]
        #[must_use]
        #[inline(always)]
        pub const fn waiten(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Wait enable bit This bit enables/disables wait-state insertion via the NWAIT signal when accessing the memory in Synchronous mode."]
        #[inline(always)]
        pub const fn set_waiten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Extended mode enable This bit enables the FMC to program the write timings for non multiplexed asynchronous accesses inside the FMC_BWTR register, thus resulting in different timings for read and write operations. Note: When the Extended mode is disabled, the FMC can operate in mode 1 or mode 2 as follows: Mode 1 is the default mode when the SRAM/PSRAM memory type is selected (MTYP = 0x0 or 0x01) Mode 2 is the default mode when the NOR memory type is selected (MTYP = 0x10)."]
        #[must_use]
        #[inline(always)]
        pub const fn extmod(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Extended mode enable This bit enables the FMC to program the write timings for non multiplexed asynchronous accesses inside the FMC_BWTR register, thus resulting in different timings for read and write operations. Note: When the Extended mode is disabled, the FMC can operate in mode 1 or mode 2 as follows: Mode 1 is the default mode when the SRAM/PSRAM memory type is selected (MTYP = 0x0 or 0x01) Mode 2 is the default mode when the NOR memory type is selected (MTYP = 0x10)."]
        #[inline(always)]
        pub const fn set_extmod(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Wait signal during asynchronous transfers This bit enables/disables the FMC to use the wait signal even during an asynchronous protocol."]
        #[must_use]
        #[inline(always)]
        pub const fn asyncwait(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Wait signal during asynchronous transfers This bit enables/disables the FMC to use the wait signal even during an asynchronous protocol."]
        #[inline(always)]
        pub const fn set_asyncwait(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "CRAM page size These are used for CellularRAM™ 1.5 which does not allow burst access to cross the address boundaries between pages. When these bits are configured, the FMC controller splits automatically the burst access when the memory page size is reached (refer to memory datasheet for page size). Others: reserved."]
        #[must_use]
        #[inline(always)]
        pub const fn cpsize(&self) -> super::vals::Cpsize {
            let val = (self.0 >> 16usize) & 0x07;
            super::vals::Cpsize::from_bits(val as u8)
        }
        #[doc = "CRAM page size These are used for CellularRAM™ 1.5 which does not allow burst access to cross the address boundaries between pages. When these bits are configured, the FMC controller splits automatically the burst access when the memory page size is reached (refer to memory datasheet for page size). Others: reserved."]
        #[inline(always)]
        pub const fn set_cpsize(&mut self, val: super::vals::Cpsize) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val.to_bits() as u32) & 0x07) << 16usize);
        }
        #[doc = "Write burst enable For PSRAM (CRAM) operating in Burst mode, the bit enables synchronous accesses during write operations. The enable bit for synchronous read accesses is the BURSTEN bit in the FMC_BCRx register."]
        #[must_use]
        #[inline(always)]
        pub const fn cburstrw(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Write burst enable For PSRAM (CRAM) operating in Burst mode, the bit enables synchronous accesses during write operations. The enable bit for synchronous read accesses is the BURSTEN bit in the FMC_BCRx register."]
        #[inline(always)]
        pub const fn set_cburstrw(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Chip select counter. Maximum NEx low duration for PSRAM synchronous mode"]
        #[must_use]
        #[inline(always)]
        pub const fn cscount(&self) -> super::vals::Cscount {
            let val = (self.0 >> 20usize) & 0x03;
            super::vals::Cscount::from_bits(val as u8)
        }
        #[doc = "Chip select counter. Maximum NEx low duration for PSRAM synchronous mode"]
        #[inline(always)]
        pub const fn set_cscount(&mut self, val: super::vals::Cscount) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val.to_bits() as u32) & 0x03) << 20usize);
        }
        #[doc = "Byte lane (NBL) setup These bits configure the NBL setup timing from NBLx low to chip select NEx low."]
        #[must_use]
        #[inline(always)]
        pub const fn nblset(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x03;
            val as u8
        }
        #[doc = "Byte lane (NBL) setup These bits configure the NBL setup timing from NBLx low to chip select NEx low."]
        #[inline(always)]
        pub const fn set_nblset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 22usize)) | (((val as u32) & 0x03) << 22usize);
        }
    }
    impl Default for Bcr {
        #[inline(always)]
        fn default() -> Bcr {
            Bcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bcr")
                .field("mbken", &self.mbken())
                .field("muxen", &self.muxen())
                .field("mtyp", &self.mtyp())
                .field("mwid", &self.mwid())
                .field("bursten", &self.bursten())
                .field("waitpol", &self.waitpol())
                .field("waitcfg", &self.waitcfg())
                .field("wren", &self.wren())
                .field("waiten", &self.waiten())
                .field("extmod", &self.extmod())
                .field("asyncwait", &self.asyncwait())
                .field("cpsize", &self.cpsize())
                .field("cburstrw", &self.cburstrw())
                .field("cscount", &self.cscount())
                .field("nblset", &self.nblset())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bcr {{ mbken: {=bool:?}, muxen: {=bool:?}, mtyp: {:?}, mwid: {:?}, bursten: {=bool:?}, waitpol: {:?}, waitcfg: {:?}, wren: {=bool:?}, waiten: {=bool:?}, extmod: {=bool:?}, asyncwait: {=bool:?}, cpsize: {:?}, cburstrw: {=bool:?}, cscount: {:?}, nblset: {=u8:?} }}",
                self.mbken(),
                self.muxen(),
                self.mtyp(),
                self.mwid(),
                self.bursten(),
                self.waitpol(),
                self.waitcfg(),
                self.wren(),
                self.waiten(),
                self.extmod(),
                self.asyncwait(),
                self.cpsize(),
                self.cburstrw(),
                self.cscount(),
                self.nblset()
            )
        }
    }
    #[doc = "SRAM/NOR-Flash chip-select timing register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Btr(pub u32);
    impl Btr {
        #[doc = "Address setup phase duration. These bits are written by software to define the duration of the address setup phase in HCLK cycles (refer to Figure 21 to Figure 33), used in asynchronous accesses: ... Note: In synchronous accesses, this value is not used, the address setup phase is always 1 Flash clock period duration. In muxed mode, the minimum ADDSET value is 1."]
        #[must_use]
        #[inline(always)]
        pub const fn addset(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Address setup phase duration. These bits are written by software to define the duration of the address setup phase in HCLK cycles (refer to Figure 21 to Figure 33), used in asynchronous accesses: ... Note: In synchronous accesses, this value is not used, the address setup phase is always 1 Flash clock period duration. In muxed mode, the minimum ADDSET value is 1."]
        #[inline(always)]
        pub const fn set_addset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Address-hold phase duration. These bits are written by software to define the duration of the address hold phase (refer to Figure 30 to Figure 33), used in asynchronous multiplexed accesses: ... Note: In synchronous NOR Flash accesses, this value is not used, the address hold phase is always 1 Flash clock period duration."]
        #[must_use]
        #[inline(always)]
        pub const fn addhld(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Address-hold phase duration. These bits are written by software to define the duration of the address hold phase (refer to Figure 30 to Figure 33), used in asynchronous multiplexed accesses: ... Note: In synchronous NOR Flash accesses, this value is not used, the address hold phase is always 1 Flash clock period duration."]
        #[inline(always)]
        pub const fn set_addhld(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Data-phase duration. These bits are written by software to define the duration of the data phase (refer to Figure 21 to Figure 33), used in asynchronous SRAM, PSRAM and NOR Flash memory accesses: ..."]
        #[must_use]
        #[inline(always)]
        pub const fn datast(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Data-phase duration. These bits are written by software to define the duration of the data phase (refer to Figure 21 to Figure 33), used in asynchronous SRAM, PSRAM and NOR Flash memory accesses: ..."]
        #[inline(always)]
        pub const fn set_datast(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Bus turnaround phase duration These bits are written by software to add a delay at the end of current write transaction to next transaction on the same bank. For FRAM memories, the bus turnaround delay should be configured to match the minimum t<sub>PC</sub> (precharge time) timings. The bus turnaround delay is inserted between any consecutive transactions on the same bank (read/read, write/write, read/write and write/read). The chip select is toggling between any consecutive accesses. (BUSTURN + 1)HCLK period ≥ tPC min ..."]
        #[must_use]
        #[inline(always)]
        pub const fn busturn(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x0f;
            val as u8
        }
        #[doc = "Bus turnaround phase duration These bits are written by software to add a delay at the end of current write transaction to next transaction on the same bank. For FRAM memories, the bus turnaround delay should be configured to match the minimum t<sub>PC</sub> (precharge time) timings. The bus turnaround delay is inserted between any consecutive transactions on the same bank (read/read, write/write, read/write and write/read). The chip select is toggling between any consecutive accesses. (BUSTURN + 1)HCLK period ≥ tPC min ..."]
        #[inline(always)]
        pub const fn set_busturn(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
        }
        #[doc = "Clock divide ratio (for FMC_CLK signal) Defines the period of FMC_CLK clock output signal, expressed in number of HCLK cycles: In asynchronous NOR Flash, SRAM or PSRAM accesses, this value is don’t care. Note: Refer to Section 5.6.5: Synchronous transactions for FMC_CLK divider ratio formula)."]
        #[must_use]
        #[inline(always)]
        pub const fn clkdiv(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x0f;
            val as u8
        }
        #[doc = "Clock divide ratio (for FMC_CLK signal) Defines the period of FMC_CLK clock output signal, expressed in number of HCLK cycles: In asynchronous NOR Flash, SRAM or PSRAM accesses, this value is don’t care. Note: Refer to Section 5.6.5: Synchronous transactions for FMC_CLK divider ratio formula)."]
        #[inline(always)]
        pub const fn set_clkdiv(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 20usize)) | (((val as u32) & 0x0f) << 20usize);
        }
        #[doc = "(see note below bit descriptions): Data latency for synchronous memory For synchronous access with read/write Burst mode enabled (BURSTEN / CBURSTRW bits set), defines the number of memory clock cycles (+2) to issue to the memory before reading/writing the first data: This timing parameter is not expressed in HCLK periods, but in FMC_CLK periods. For asynchronous access, this value is don't care."]
        #[must_use]
        #[inline(always)]
        pub const fn datlat(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x0f;
            val as u8
        }
        #[doc = "(see note below bit descriptions): Data latency for synchronous memory For synchronous access with read/write Burst mode enabled (BURSTEN / CBURSTRW bits set), defines the number of memory clock cycles (+2) to issue to the memory before reading/writing the first data: This timing parameter is not expressed in HCLK periods, but in FMC_CLK periods. For asynchronous access, this value is don't care."]
        #[inline(always)]
        pub const fn set_datlat(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 24usize)) | (((val as u32) & 0x0f) << 24usize);
        }
        #[doc = "Access mode. Specifies the asynchronous access modes as shown in the next timing diagrams.These bits are taken into account only when the EXTMOD bit in the FMC_BCRx register is 1."]
        #[must_use]
        #[inline(always)]
        pub const fn accmod(&self) -> super::vals::Accmod {
            let val = (self.0 >> 28usize) & 0x03;
            super::vals::Accmod::from_bits(val as u8)
        }
        #[doc = "Access mode. Specifies the asynchronous access modes as shown in the next timing diagrams.These bits are taken into account only when the EXTMOD bit in the FMC_BCRx register is 1."]
        #[inline(always)]
        pub const fn set_accmod(&mut self, val: super::vals::Accmod) {
            self.0 = (self.0 & !(0x03 << 28usize)) | (((val.to_bits() as u32) & 0x03) << 28usize);
        }
        #[doc = "Data hold phase duration These bits are written by software to define the duration of the data hold phase in HCLK cycles (refer to Figure 21 to Figure 33), used in asynchronous write accesses:."]
        #[must_use]
        #[inline(always)]
        pub const fn datahld(&self) -> u8 {
            let val = (self.0 >> 30usize) & 0x03;
            val as u8
        }
        #[doc = "Data hold phase duration These bits are written by software to define the duration of the data hold phase in HCLK cycles (refer to Figure 21 to Figure 33), used in asynchronous write accesses:."]
        #[inline(always)]
        pub const fn set_datahld(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 30usize)) | (((val as u32) & 0x03) << 30usize);
        }
    }
    impl Default for Btr {
        #[inline(always)]
        fn default() -> Btr {
            Btr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Btr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Btr")
                .field("addset", &self.addset())
                .field("addhld", &self.addhld())
                .field("datast", &self.datast())
                .field("busturn", &self.busturn())
                .field("clkdiv", &self.clkdiv())
                .field("datlat", &self.datlat())
                .field("accmod", &self.accmod())
                .field("datahld", &self.datahld())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Btr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Btr {{ addset: {=u8:?}, addhld: {=u8:?}, datast: {=u8:?}, busturn: {=u8:?}, clkdiv: {=u8:?}, datlat: {=u8:?}, accmod: {:?}, datahld: {=u8:?} }}",
                self.addset(),
                self.addhld(),
                self.datast(),
                self.busturn(),
                self.clkdiv(),
                self.datlat(),
                self.accmod(),
                self.datahld()
            )
        }
    }
    #[doc = "SRAM/NOR-Flash write timing register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bwtr(pub u32);
    impl Bwtr {
        #[doc = "Address setup phase duration. These bits are written by software to define the duration of the address setup phase in HCLK cycles (refer to Figure 21 to Figure 33), used in asynchronous accesses: ... Note: In synchronous accesses, this value is not used, the address setup phase is always 1 Flash clock period duration. In muxed mode, the minimum ADDSET value is 1."]
        #[must_use]
        #[inline(always)]
        pub const fn addset(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Address setup phase duration. These bits are written by software to define the duration of the address setup phase in HCLK cycles (refer to Figure 21 to Figure 33), used in asynchronous accesses: ... Note: In synchronous accesses, this value is not used, the address setup phase is always 1 Flash clock period duration. In muxed mode, the minimum ADDSET value is 1."]
        #[inline(always)]
        pub const fn set_addset(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Address-hold phase duration. These bits are written by software to define the duration of the address hold phase (refer to Figure 30 to Figure 33), used in asynchronous multiplexed accesses: ... Note: In synchronous NOR Flash accesses, this value is not used, the address hold phase is always 1 Flash clock period duration."]
        #[must_use]
        #[inline(always)]
        pub const fn addhld(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Address-hold phase duration. These bits are written by software to define the duration of the address hold phase (refer to Figure 30 to Figure 33), used in asynchronous multiplexed accesses: ... Note: In synchronous NOR Flash accesses, this value is not used, the address hold phase is always 1 Flash clock period duration."]
        #[inline(always)]
        pub const fn set_addhld(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Data-phase duration. These bits are written by software to define the duration of the data phase (refer to Figure 21 to Figure 33), used in asynchronous SRAM, PSRAM and NOR Flash memory accesses: ..."]
        #[must_use]
        #[inline(always)]
        pub const fn datast(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Data-phase duration. These bits are written by software to define the duration of the data phase (refer to Figure 21 to Figure 33), used in asynchronous SRAM, PSRAM and NOR Flash memory accesses: ..."]
        #[inline(always)]
        pub const fn set_datast(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Bus turnaround phase duration These bits are written by software to add a delay at the end of current write transaction to next transaction on the same bank. For FRAM memories, the bus turnaround delay should be configured to match the minimum t<sub>PC</sub> (precharge time) timings. The bus turnaround delay is inserted between any consecutive transactions on the same bank (read/read, write/write, read/write and write/read). The chip select is toggling between any consecutive accesses. (BUSTURN + 1)HCLK period ≥ tPC min ..."]
        #[must_use]
        #[inline(always)]
        pub const fn busturn(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x0f;
            val as u8
        }
        #[doc = "Bus turnaround phase duration These bits are written by software to add a delay at the end of current write transaction to next transaction on the same bank. For FRAM memories, the bus turnaround delay should be configured to match the minimum t<sub>PC</sub> (precharge time) timings. The bus turnaround delay is inserted between any consecutive transactions on the same bank (read/read, write/write, read/write and write/read). The chip select is toggling between any consecutive accesses. (BUSTURN + 1)HCLK period ≥ tPC min ..."]
        #[inline(always)]
        pub const fn set_busturn(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
        }
        #[doc = "Access mode. Specifies the asynchronous access modes as shown in the next timing diagrams.These bits are taken into account only when the EXTMOD bit in the FMC_BCRx register is 1."]
        #[must_use]
        #[inline(always)]
        pub const fn accmod(&self) -> super::vals::Accmod {
            let val = (self.0 >> 28usize) & 0x03;
            super::vals::Accmod::from_bits(val as u8)
        }
        #[doc = "Access mode. Specifies the asynchronous access modes as shown in the next timing diagrams.These bits are taken into account only when the EXTMOD bit in the FMC_BCRx register is 1."]
        #[inline(always)]
        pub const fn set_accmod(&mut self, val: super::vals::Accmod) {
            self.0 = (self.0 & !(0x03 << 28usize)) | (((val.to_bits() as u32) & 0x03) << 28usize);
        }
        #[doc = "Data hold phase duration These bits are written by software to define the duration of the data hold phase in HCLK cycles (refer to Figure 21 to Figure 33), used in asynchronous write accesses:."]
        #[must_use]
        #[inline(always)]
        pub const fn datahld(&self) -> u8 {
            let val = (self.0 >> 30usize) & 0x03;
            val as u8
        }
        #[doc = "Data hold phase duration These bits are written by software to define the duration of the data hold phase in HCLK cycles (refer to Figure 21 to Figure 33), used in asynchronous write accesses:."]
        #[inline(always)]
        pub const fn set_datahld(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 30usize)) | (((val as u32) & 0x03) << 30usize);
        }
    }
    impl Default for Bwtr {
        #[inline(always)]
        fn default() -> Bwtr {
            Bwtr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bwtr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bwtr")
                .field("addset", &self.addset())
                .field("addhld", &self.addhld())
                .field("datast", &self.datast())
                .field("busturn", &self.busturn())
                .field("accmod", &self.accmod())
                .field("datahld", &self.datahld())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bwtr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bwtr {{ addset: {=u8:?}, addhld: {=u8:?}, datast: {=u8:?}, busturn: {=u8:?}, accmod: {:?}, datahld: {=u8:?} }}",
                self.addset(),
                self.addhld(),
                self.datast(),
                self.busturn(),
                self.accmod(),
                self.datahld()
            )
        }
    }
    #[doc = "FMC common configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfgr(pub u32);
    impl Cfgr {
        #[doc = "Clock divide ratio for the continuous FMC_CLK output (used when CCLKEN = 1), FMC_CLK period = (CLKDIV + 1) x fmc_ker_ck period"]
        #[must_use]
        #[inline(always)]
        pub const fn clkdiv(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x0f;
            val as u8
        }
        #[doc = "Clock divide ratio for the continuous FMC_CLK output (used when CCLKEN = 1), FMC_CLK period = (CLKDIV + 1) x fmc_ker_ck period"]
        #[inline(always)]
        pub const fn set_clkdiv(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
        }
        #[doc = "Continuous clock enable. FMC_CLK is generated continuously during asynchronous and synchronous accesses, with the ratio set by CFGR.CLKDIV"]
        #[must_use]
        #[inline(always)]
        pub const fn cclken(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Continuous clock enable. FMC_CLK is generated continuously during asynchronous and synchronous accesses, with the ratio set by CFGR.CLKDIV"]
        #[inline(always)]
        pub const fn set_cclken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "FMC memory region mapping. Allows remapping SDRAM device 2 or swapping the NOR/PSRAM and SDRAM memory regions"]
        #[must_use]
        #[inline(always)]
        pub const fn bmap(&self) -> super::vals::Bmap {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Bmap::from_bits(val as u8)
        }
        #[doc = "FMC memory region mapping. Allows remapping SDRAM device 2 or swapping the NOR/PSRAM and SDRAM memory regions"]
        #[inline(always)]
        pub const fn set_bmap(&mut self, val: super::vals::Bmap) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "FMC enable"]
        #[must_use]
        #[inline(always)]
        pub const fn fmcen(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "FMC enable"]
        #[inline(always)]
        pub const fn set_fmcen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Cfgr {
        #[inline(always)]
        fn default() -> Cfgr {
            Cfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfgr")
                .field("clkdiv", &self.clkdiv())
                .field("cclken", &self.cclken())
                .field("bmap", &self.bmap())
                .field("fmcen", &self.fmcen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfgr {{ clkdiv: {=u8:?}, cclken: {=bool:?}, bmap: {:?}, fmcen: {=bool:?} }}",
                self.clkdiv(),
                self.cclken(),
                self.bmap(),
                self.fmcen()
            )
        }
    }
    #[doc = "Command Sequencer address register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csqar1(pub u32);
    impl Csqar1 {
        #[doc = "Address cycle 1."]
        #[must_use]
        #[inline(always)]
        pub const fn addc1(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Address cycle 1."]
        #[inline(always)]
        pub const fn set_addc1(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Address cycle 2."]
        #[must_use]
        #[inline(always)]
        pub const fn addc2(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Address cycle 2."]
        #[inline(always)]
        pub const fn set_addc2(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Address cycle 3."]
        #[must_use]
        #[inline(always)]
        pub const fn addc3(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Address cycle 3."]
        #[inline(always)]
        pub const fn set_addc3(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Address cycle 4."]
        #[must_use]
        #[inline(always)]
        pub const fn addc4(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Address cycle 4."]
        #[inline(always)]
        pub const fn set_addc4(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Csqar1 {
        #[inline(always)]
        fn default() -> Csqar1 {
            Csqar1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csqar1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csqar1")
                .field("addc1", &self.addc1())
                .field("addc2", &self.addc2())
                .field("addc3", &self.addc3())
                .field("addc4", &self.addc4())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csqar1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csqar1 {{ addc1: {=u8:?}, addc2: {=u8:?}, addc3: {=u8:?}, addc4: {=u8:?} }}",
                self.addc1(),
                self.addc2(),
                self.addc3(),
                self.addc4()
            )
        }
    }
    #[doc = "Command Sequencer address register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csqar2(pub u32);
    impl Csqar2 {
        #[doc = "Address cycle 5."]
        #[must_use]
        #[inline(always)]
        pub const fn addc5(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Address cycle 5."]
        #[inline(always)]
        pub const fn set_addc5(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Spare area address offset."]
        #[must_use]
        #[inline(always)]
        pub const fn sao(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Spare area address offset."]
        #[inline(always)]
        pub const fn set_sao(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Csqar2 {
        #[inline(always)]
        fn default() -> Csqar2 {
            Csqar2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csqar2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csqar2")
                .field("addc5", &self.addc5())
                .field("sao", &self.sao())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csqar2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csqar2 {{ addc5: {=u8:?}, sao: {=u16:?} }}",
                self.addc5(),
                self.sao()
            )
        }
    }
    #[doc = "Command Sequencer configuration register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csqcfgr1(pub u32);
    impl Csqcfgr1 {
        #[doc = "Command cycle 2 enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cmd2en(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Command cycle 2 enable."]
        #[inline(always)]
        pub const fn set_cmd2en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DMA request data enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaden(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "DMA request data enable."]
        #[inline(always)]
        pub const fn set_dmaden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Address cycle number."]
        #[must_use]
        #[inline(always)]
        pub const fn acynbr(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x07;
            val as u8
        }
        #[doc = "Address cycle number."]
        #[inline(always)]
        pub const fn set_acynbr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val as u32) & 0x07) << 4usize);
        }
        #[doc = "Command 1."]
        #[must_use]
        #[inline(always)]
        pub const fn cmd1(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Command 1."]
        #[inline(always)]
        pub const fn set_cmd1(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Command 2."]
        #[must_use]
        #[inline(always)]
        pub const fn cmd2(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Command 2."]
        #[inline(always)]
        pub const fn set_cmd2(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Command 1 timing."]
        #[must_use]
        #[inline(always)]
        pub const fn cmd1t(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Command 1 timing."]
        #[inline(always)]
        pub const fn set_cmd1t(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Command 2 timing."]
        #[must_use]
        #[inline(always)]
        pub const fn cmd2t(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Command 2 timing."]
        #[inline(always)]
        pub const fn set_cmd2t(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
    }
    impl Default for Csqcfgr1 {
        #[inline(always)]
        fn default() -> Csqcfgr1 {
            Csqcfgr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csqcfgr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csqcfgr1")
                .field("cmd2en", &self.cmd2en())
                .field("dmaden", &self.dmaden())
                .field("acynbr", &self.acynbr())
                .field("cmd1", &self.cmd1())
                .field("cmd2", &self.cmd2())
                .field("cmd1t", &self.cmd1t())
                .field("cmd2t", &self.cmd2t())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csqcfgr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csqcfgr1 {{ cmd2en: {=bool:?}, dmaden: {=bool:?}, acynbr: {=u8:?}, cmd1: {=u8:?}, cmd2: {=u8:?}, cmd1t: {=bool:?}, cmd2t: {=bool:?} }}",
                self.cmd2en(),
                self.dmaden(),
                self.acynbr(),
                self.cmd1(),
                self.cmd2(),
                self.cmd1t(),
                self.cmd2t()
            )
        }
    }
    #[doc = "Command Sequencer configuration register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csqcfgr2(pub u32);
    impl Csqcfgr2 {
        #[doc = "Sequencer spare data transfer enable."]
        #[must_use]
        #[inline(always)]
        pub const fn sqsdten(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Sequencer spare data transfer enable."]
        #[inline(always)]
        pub const fn set_sqsdten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Random command 2 sequencer enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rcmd2en(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Random command 2 sequencer enable."]
        #[inline(always)]
        pub const fn set_rcmd2en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "DMA request decoding status enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dmasen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "DMA request decoding status enable."]
        #[inline(always)]
        pub const fn set_dmasen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Random command 1."]
        #[must_use]
        #[inline(always)]
        pub const fn rcmd1(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Random command 1."]
        #[inline(always)]
        pub const fn set_rcmd1(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Random command 2."]
        #[must_use]
        #[inline(always)]
        pub const fn rcmd2(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Random command 2."]
        #[inline(always)]
        pub const fn set_rcmd2(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Random command 1 timing."]
        #[must_use]
        #[inline(always)]
        pub const fn rcmd1t(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Random command 1 timing."]
        #[inline(always)]
        pub const fn set_rcmd1t(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Random command 2 timing."]
        #[must_use]
        #[inline(always)]
        pub const fn rcmd2t(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Random command 2 timing."]
        #[inline(always)]
        pub const fn set_rcmd2t(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
    }
    impl Default for Csqcfgr2 {
        #[inline(always)]
        fn default() -> Csqcfgr2 {
            Csqcfgr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csqcfgr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csqcfgr2")
                .field("sqsdten", &self.sqsdten())
                .field("rcmd2en", &self.rcmd2en())
                .field("dmasen", &self.dmasen())
                .field("rcmd1", &self.rcmd1())
                .field("rcmd2", &self.rcmd2())
                .field("rcmd1t", &self.rcmd1t())
                .field("rcmd2t", &self.rcmd2t())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csqcfgr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csqcfgr2 {{ sqsdten: {=bool:?}, rcmd2en: {=bool:?}, dmasen: {=bool:?}, rcmd1: {=u8:?}, rcmd2: {=u8:?}, rcmd1t: {=bool:?}, rcmd2t: {=bool:?} }}",
                self.sqsdten(),
                self.rcmd2en(),
                self.dmasen(),
                self.rcmd1(),
                self.rcmd2(),
                self.rcmd1t(),
                self.rcmd2t()
            )
        }
    }
    #[doc = "Command Sequencer configuration register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csqcfgr3(pub u32);
    impl Csqcfgr3 {
        #[doc = "Number of sectors to read/write."]
        #[must_use]
        #[inline(always)]
        pub const fn snbr(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "Number of sectors to read/write."]
        #[inline(always)]
        pub const fn set_snbr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "Address cycle 1 timing."]
        #[must_use]
        #[inline(always)]
        pub const fn ac1t(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Address cycle 1 timing."]
        #[inline(always)]
        pub const fn set_ac1t(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Address cycle 2 timing."]
        #[must_use]
        #[inline(always)]
        pub const fn ac2t(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Address cycle 2 timing."]
        #[inline(always)]
        pub const fn set_ac2t(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Address cycle 3 timing."]
        #[must_use]
        #[inline(always)]
        pub const fn ac3t(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Address cycle 3 timing."]
        #[inline(always)]
        pub const fn set_ac3t(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Address cycle 4 timing."]
        #[must_use]
        #[inline(always)]
        pub const fn ac4t(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Address cycle 4 timing."]
        #[inline(always)]
        pub const fn set_ac4t(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Address cycle 5 timing."]
        #[must_use]
        #[inline(always)]
        pub const fn ac5t(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Address cycle 5 timing."]
        #[inline(always)]
        pub const fn set_ac5t(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Spare data transfer timing."]
        #[must_use]
        #[inline(always)]
        pub const fn sdt(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Spare data transfer timing."]
        #[inline(always)]
        pub const fn set_sdt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Random address cycle 1 timing."]
        #[must_use]
        #[inline(always)]
        pub const fn rac1t(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Random address cycle 1 timing."]
        #[inline(always)]
        pub const fn set_rac1t(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Random address cycle 2 timing."]
        #[must_use]
        #[inline(always)]
        pub const fn rac2t(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Random address cycle 2 timing."]
        #[inline(always)]
        pub const fn set_rac2t(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
    }
    impl Default for Csqcfgr3 {
        #[inline(always)]
        fn default() -> Csqcfgr3 {
            Csqcfgr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csqcfgr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csqcfgr3")
                .field("snbr", &self.snbr())
                .field("ac1t", &self.ac1t())
                .field("ac2t", &self.ac2t())
                .field("ac3t", &self.ac3t())
                .field("ac4t", &self.ac4t())
                .field("ac5t", &self.ac5t())
                .field("sdt", &self.sdt())
                .field("rac1t", &self.rac1t())
                .field("rac2t", &self.rac2t())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csqcfgr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csqcfgr3 {{ snbr: {=u8:?}, ac1t: {=bool:?}, ac2t: {=bool:?}, ac3t: {=bool:?}, ac4t: {=bool:?}, ac5t: {=bool:?}, sdt: {=bool:?}, rac1t: {=bool:?}, rac2t: {=bool:?} }}",
                self.snbr(),
                self.ac1t(),
                self.ac2t(),
                self.ac3t(),
                self.ac4t(),
                self.ac5t(),
                self.sdt(),
                self.rac1t(),
                self.rac2t()
            )
        }
    }
    #[doc = "Command Sequencer control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csqcr(pub u32);
    impl Csqcr {
        #[doc = "Command Sequencer start."]
        #[must_use]
        #[inline(always)]
        pub const fn csqstart(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Command Sequencer start."]
        #[inline(always)]
        pub const fn set_csqstart(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Csqcr {
        #[inline(always)]
        fn default() -> Csqcr {
            Csqcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csqcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csqcr").field("csqstart", &self.csqstart()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csqcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Csqcr {{ csqstart: {=bool:?} }}", self.csqstart())
        }
    }
    #[doc = "Command Sequencer error mapping status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csqemsr(pub u32);
    impl Csqemsr {
        #[doc = "Sector error mapping."]
        #[must_use]
        #[inline(always)]
        pub const fn sem(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Sector error mapping."]
        #[inline(always)]
        pub const fn set_sem(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Csqemsr {
        #[inline(always)]
        fn default() -> Csqemsr {
            Csqemsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csqemsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csqemsr").field("sem", &self.sem()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csqemsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Csqemsr {{ sem: {=u16:?} }}", self.sem())
        }
    }
    #[doc = "Command Sequencer interrupt clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csqicr(pub u32);
    impl Csqicr {
        #[doc = "Clear transfer complete flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ctcf(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Clear transfer complete flag."]
        #[inline(always)]
        pub const fn set_ctcf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Clear sector complete flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cscf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Clear sector complete flag."]
        #[inline(always)]
        pub const fn set_cscf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Clear sector error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn csef(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Clear sector error flag."]
        #[inline(always)]
        pub const fn set_csef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Clear sector uncorrectable error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn csuef(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Clear sector uncorrectable error flag."]
        #[inline(always)]
        pub const fn set_csuef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Clear command transfer complete flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ccmdtcf(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Clear command transfer complete flag."]
        #[inline(always)]
        pub const fn set_ccmdtcf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for Csqicr {
        #[inline(always)]
        fn default() -> Csqicr {
            Csqicr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csqicr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csqicr")
                .field("ctcf", &self.ctcf())
                .field("cscf", &self.cscf())
                .field("csef", &self.csef())
                .field("csuef", &self.csuef())
                .field("ccmdtcf", &self.ccmdtcf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csqicr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csqicr {{ ctcf: {=bool:?}, cscf: {=bool:?}, csef: {=bool:?}, csuef: {=bool:?}, ccmdtcf: {=bool:?} }}",
                self.ctcf(),
                self.cscf(),
                self.csef(),
                self.csuef(),
                self.ccmdtcf()
            )
        }
    }
    #[doc = "Command Sequencer interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csqier(pub u32);
    impl Csqier {
        #[doc = "Transfer complete interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn tcie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer complete interrupt enable."]
        #[inline(always)]
        pub const fn set_tcie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Sector complete interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn scie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Sector complete interrupt enable."]
        #[inline(always)]
        pub const fn set_scie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Sector error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn seie(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Sector error interrupt enable."]
        #[inline(always)]
        pub const fn set_seie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Sector uncorrectable error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn sueie(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Sector uncorrectable error interrupt enable."]
        #[inline(always)]
        pub const fn set_sueie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Command transfer complete interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cmdtcie(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Command transfer complete interrupt enable."]
        #[inline(always)]
        pub const fn set_cmdtcie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for Csqier {
        #[inline(always)]
        fn default() -> Csqier {
            Csqier(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csqier {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csqier")
                .field("tcie", &self.tcie())
                .field("scie", &self.scie())
                .field("seie", &self.seie())
                .field("sueie", &self.sueie())
                .field("cmdtcie", &self.cmdtcie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csqier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csqier {{ tcie: {=bool:?}, scie: {=bool:?}, seie: {=bool:?}, sueie: {=bool:?}, cmdtcie: {=bool:?} }}",
                self.tcie(),
                self.scie(),
                self.seie(),
                self.sueie(),
                self.cmdtcie()
            )
        }
    }
    #[doc = "Command Sequencer interrupt status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csqisr(pub u32);
    impl Csqisr {
        #[doc = "Transfer complete flag."]
        #[must_use]
        #[inline(always)]
        pub const fn tcf(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer complete flag."]
        #[inline(always)]
        pub const fn set_tcf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Sector complete flag."]
        #[must_use]
        #[inline(always)]
        pub const fn scf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Sector complete flag."]
        #[inline(always)]
        pub const fn set_scf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Sector error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn sef(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Sector error flag."]
        #[inline(always)]
        pub const fn set_sef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Sector uncorrectable error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn suef(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Sector uncorrectable error flag."]
        #[inline(always)]
        pub const fn set_suef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Command transfer complete flag."]
        #[must_use]
        #[inline(always)]
        pub const fn cmdtcf(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Command transfer complete flag."]
        #[inline(always)]
        pub const fn set_cmdtcf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for Csqisr {
        #[inline(always)]
        fn default() -> Csqisr {
            Csqisr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csqisr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csqisr")
                .field("tcf", &self.tcf())
                .field("scf", &self.scf())
                .field("sef", &self.sef())
                .field("suef", &self.suef())
                .field("cmdtcf", &self.cmdtcf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csqisr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csqisr {{ tcf: {=bool:?}, scf: {=bool:?}, sef: {=bool:?}, suef: {=bool:?}, cmdtcf: {=bool:?} }}",
                self.tcf(),
                self.scf(),
                self.sef(),
                self.suef(),
                self.cmdtcf()
            )
        }
    }
    #[doc = "Hamming ECC result register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Eccr(pub u32);
    impl Eccr {
        #[doc = "Hamming ECC result (HECC in the reference manual)"]
        #[must_use]
        #[inline(always)]
        pub const fn ecc(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Hamming ECC result (HECC in the reference manual)"]
        #[inline(always)]
        pub const fn set_ecc(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Eccr {
        #[inline(always)]
        fn default() -> Eccr {
            Eccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Eccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Eccr").field("ecc", &self.ecc()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Eccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Eccr {{ ecc: {=u32:?} }}", self.ecc())
        }
    }
    #[doc = "Hamming parity result register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hpr(pub u32);
    impl Hpr {
        #[doc = "Hamming parity result value"]
        #[must_use]
        #[inline(always)]
        pub const fn hpr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Hamming parity result value"]
        #[inline(always)]
        pub const fn set_hpr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hpr {
        #[inline(always)]
        fn default() -> Hpr {
            Hpr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hpr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hpr").field("hpr", &self.hpr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hpr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hpr {{ hpr: {=u32:?} }}", self.hpr())
        }
    }
    #[doc = "NAND interrupt clear register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Icr(pub u32);
    impl Icr {
        #[doc = "Clear interrupt rising edge flag"]
        #[must_use]
        #[inline(always)]
        pub const fn ciref(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Clear interrupt rising edge flag"]
        #[inline(always)]
        pub const fn set_ciref(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Clear interrupt high-level flag"]
        #[must_use]
        #[inline(always)]
        pub const fn cihlf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Clear interrupt high-level flag"]
        #[inline(always)]
        pub const fn set_cihlf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Clear interrupt falling edge flag"]
        #[must_use]
        #[inline(always)]
        pub const fn cifef(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Clear interrupt falling edge flag"]
        #[inline(always)]
        pub const fn set_cifef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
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
                .field("ciref", &self.ciref())
                .field("cihlf", &self.cihlf())
                .field("cifef", &self.cifef())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Icr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Icr {{ ciref: {=bool:?}, cihlf: {=bool:?}, cifef: {=bool:?} }}",
                self.ciref(),
                self.cihlf(),
                self.cifef()
            )
        }
    }
    #[doc = "NAND interrupt enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ier(pub u32);
    impl Ier {
        #[doc = "Interrupt rising edge detection enable"]
        #[must_use]
        #[inline(always)]
        pub const fn iree(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Interrupt rising edge detection enable"]
        #[inline(always)]
        pub const fn set_iree(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Interrupt high-level detection enable"]
        #[must_use]
        #[inline(always)]
        pub const fn ihle(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Interrupt high-level detection enable"]
        #[inline(always)]
        pub const fn set_ihle(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Interrupt falling edge detection enable"]
        #[must_use]
        #[inline(always)]
        pub const fn ifee(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Interrupt falling edge detection enable"]
        #[inline(always)]
        pub const fn set_ifee(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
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
                .field("iree", &self.iree())
                .field("ihle", &self.ihle())
                .field("ifee", &self.ifee())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ier {{ iree: {=bool:?}, ihle: {=bool:?}, ifee: {=bool:?} }}",
                self.iree(),
                self.ihle(),
                self.ifee()
            )
        }
    }
    #[doc = "NAND interrupt status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Isr(pub u32);
    impl Isr {
        #[doc = "Interrupt rising edge flag"]
        #[must_use]
        #[inline(always)]
        pub const fn iref(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Interrupt rising edge flag"]
        #[inline(always)]
        pub const fn set_iref(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Interrupt high-level flag"]
        #[must_use]
        #[inline(always)]
        pub const fn ihlf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Interrupt high-level flag"]
        #[inline(always)]
        pub const fn set_ihlf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Interrupt falling edge flag"]
        #[must_use]
        #[inline(always)]
        pub const fn ifef(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Interrupt falling edge flag"]
        #[inline(always)]
        pub const fn set_ifef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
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
                .field("iref", &self.iref())
                .field("ihlf", &self.ihlf())
                .field("ifef", &self.ifef())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Isr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Isr {{ iref: {=bool:?}, ihlf: {=bool:?}, ifef: {=bool:?} }}",
                self.iref(),
                self.ihlf(),
                self.ifef()
            )
        }
    }
    #[doc = "Attribute memory space timing register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Patt(pub u32);
    impl Patt {
        #[doc = "Attribute memory setup time Defines the number of HCLK (+1) clock cycles to set up address before the command assertion (NWE, NOE), for NAND Flash read or write access to attribute memory space on socket:."]
        #[must_use]
        #[inline(always)]
        pub const fn attset(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Attribute memory setup time Defines the number of HCLK (+1) clock cycles to set up address before the command assertion (NWE, NOE), for NAND Flash read or write access to attribute memory space on socket:."]
        #[inline(always)]
        pub const fn set_attset(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Attribute memory wait time Defines the minimum number of HCLK (+1) clock cycles to assert the command (NWE, NOE), for NAND Flash read or write access to attribute memory space on socket x. The duration for command assertion is extended if the wait signal (NWAIT) is active (low) at the end of the programmed value of HCLK:."]
        #[must_use]
        #[inline(always)]
        pub const fn attwait(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Attribute memory wait time Defines the minimum number of HCLK (+1) clock cycles to assert the command (NWE, NOE), for NAND Flash read or write access to attribute memory space on socket x. The duration for command assertion is extended if the wait signal (NWAIT) is active (low) at the end of the programmed value of HCLK:."]
        #[inline(always)]
        pub const fn set_attwait(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Attribute memory hold time Defines the number of HCLK clock cycles for write access and HCLK (+2) clock cycles for read access during which the address is held (and data for write access) after the command deassertion (NWE, NOE), for NAND Flash read or write access to attribute memory space on socket:."]
        #[must_use]
        #[inline(always)]
        pub const fn atthold(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Attribute memory hold time Defines the number of HCLK clock cycles for write access and HCLK (+2) clock cycles for read access during which the address is held (and data for write access) after the command deassertion (NWE, NOE), for NAND Flash read or write access to attribute memory space on socket:."]
        #[inline(always)]
        pub const fn set_atthold(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Attribute memory data bus Hi-Z time Defines the number of HCLK clock cycles during which the data bus is kept in Hi-Z after the start of a NAND Flash write access to attribute memory space on socket. Only valid for writ transaction:."]
        #[must_use]
        #[inline(always)]
        pub const fn atthiz(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Attribute memory data bus Hi-Z time Defines the number of HCLK clock cycles during which the data bus is kept in Hi-Z after the start of a NAND Flash write access to attribute memory space on socket. Only valid for writ transaction:."]
        #[inline(always)]
        pub const fn set_atthiz(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Patt {
        #[inline(always)]
        fn default() -> Patt {
            Patt(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Patt {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Patt")
                .field("attset", &self.attset())
                .field("attwait", &self.attwait())
                .field("atthold", &self.atthold())
                .field("atthiz", &self.atthiz())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Patt {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Patt {{ attset: {=u8:?}, attwait: {=u8:?}, atthold: {=u8:?}, atthiz: {=u8:?} }}",
                self.attset(),
                self.attwait(),
                self.atthold(),
                self.atthiz()
            )
        }
    }
    #[doc = "NAND Flash control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pcr(pub u32);
    impl Pcr {
        #[doc = "Wait feature enable bit Enables the Wait feature for the NAND Flash memory bank:."]
        #[must_use]
        #[inline(always)]
        pub const fn pwaiten(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Wait feature enable bit Enables the Wait feature for the NAND Flash memory bank:."]
        #[inline(always)]
        pub const fn set_pwaiten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "NAND Flash memory bank enable bit Enables the memory bank. Accessing a disabled memory bank causes an ERROR on AHB bus."]
        #[must_use]
        #[inline(always)]
        pub const fn pbken(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "NAND Flash memory bank enable bit Enables the memory bank. Accessing a disabled memory bank causes an ERROR on AHB bus."]
        #[inline(always)]
        pub const fn set_pbken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Data bus width Defines the external memory device width."]
        #[must_use]
        #[inline(always)]
        pub const fn pwid(&self) -> super::vals::Pwid {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Pwid::from_bits(val as u8)
        }
        #[doc = "Data bus width Defines the external memory device width."]
        #[inline(always)]
        pub const fn set_pwid(&mut self, val: super::vals::Pwid) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "ECC computation logic enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn eccen(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "ECC computation logic enable bit."]
        #[inline(always)]
        pub const fn set_eccen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "ECC algorithm"]
        #[must_use]
        #[inline(always)]
        pub const fn eccalg(&self) -> super::vals::Eccalg {
            let val = (self.0 >> 8usize) & 0x01;
            super::vals::Eccalg::from_bits(val as u8)
        }
        #[doc = "ECC algorithm"]
        #[inline(always)]
        pub const fn set_eccalg(&mut self, val: super::vals::Eccalg) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
        }
        #[doc = "CLE to RE delay. t_clr <= (TCLR + 1) x t_fmc_ker_ck"]
        #[must_use]
        #[inline(always)]
        pub const fn tclr(&self) -> u8 {
            let val = (self.0 >> 9usize) & 0x0f;
            val as u8
        }
        #[doc = "CLE to RE delay. t_clr <= (TCLR + 1) x t_fmc_ker_ck"]
        #[inline(always)]
        pub const fn set_tclr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 9usize)) | (((val as u32) & 0x0f) << 9usize);
        }
        #[doc = "ALE to RE delay. t_ar <= (TAR + 1) x t_fmc_ker_ck"]
        #[must_use]
        #[inline(always)]
        pub const fn tar(&self) -> u8 {
            let val = (self.0 >> 13usize) & 0x0f;
            val as u8
        }
        #[doc = "ALE to RE delay. t_ar <= (TAR + 1) x t_fmc_ker_ck"]
        #[inline(always)]
        pub const fn set_tar(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 13usize)) | (((val as u32) & 0x0f) << 13usize);
        }
        #[doc = "ECC sector size (ECCSS in the reference manual)"]
        #[must_use]
        #[inline(always)]
        pub const fn eccps(&self) -> super::vals::Eccps {
            let val = (self.0 >> 17usize) & 0x07;
            super::vals::Eccps::from_bits(val as u8)
        }
        #[doc = "ECC sector size (ECCSS in the reference manual)"]
        #[inline(always)]
        pub const fn set_eccps(&mut self, val: super::vals::Eccps) {
            self.0 = (self.0 & !(0x07 << 17usize)) | (((val.to_bits() as u32) & 0x07) << 17usize);
        }
        #[doc = "BCH error correction capability"]
        #[must_use]
        #[inline(always)]
        pub const fn bchecc(&self) -> super::vals::Bchecc {
            let val = (self.0 >> 24usize) & 0x01;
            super::vals::Bchecc::from_bits(val as u8)
        }
        #[doc = "BCH error correction capability"]
        #[inline(always)]
        pub const fn set_bchecc(&mut self, val: super::vals::Bchecc) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val.to_bits() as u32) & 0x01) << 24usize);
        }
        #[doc = "Write enable. Selects read or write access for the command sequencer / BCH ECC. Only modifiable when ECCEN is 0."]
        #[must_use]
        #[inline(always)]
        pub const fn wen(&self) -> super::vals::Wen {
            let val = (self.0 >> 25usize) & 0x01;
            super::vals::Wen::from_bits(val as u8)
        }
        #[doc = "Write enable. Selects read or write access for the command sequencer / BCH ECC. Only modifiable when ECCEN is 0."]
        #[inline(always)]
        pub const fn set_wen(&mut self, val: super::vals::Wen) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val.to_bits() as u32) & 0x01) << 25usize);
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
                .field("pwaiten", &self.pwaiten())
                .field("pbken", &self.pbken())
                .field("pwid", &self.pwid())
                .field("eccen", &self.eccen())
                .field("eccalg", &self.eccalg())
                .field("tclr", &self.tclr())
                .field("tar", &self.tar())
                .field("eccps", &self.eccps())
                .field("bchecc", &self.bchecc())
                .field("wen", &self.wen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pcr {{ pwaiten: {=bool:?}, pbken: {=bool:?}, pwid: {:?}, eccen: {=bool:?}, eccalg: {:?}, tclr: {=u8:?}, tar: {=u8:?}, eccps: {:?}, bchecc: {:?}, wen: {:?} }}",
                self.pwaiten(),
                self.pbken(),
                self.pwid(),
                self.eccen(),
                self.eccalg(),
                self.tclr(),
                self.tar(),
                self.eccps(),
                self.bchecc(),
                self.wen()
            )
        }
    }
    #[doc = "Common memory space timing register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmem(pub u32);
    impl Pmem {
        #[doc = "Common memory x setup time Defines the number of HCLK (+1) clock cycles to set up the address before the command assertion (NWE, NOE), for NAND Flash read or write access to common memory space on socket x:."]
        #[must_use]
        #[inline(always)]
        pub const fn memset(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Common memory x setup time Defines the number of HCLK (+1) clock cycles to set up the address before the command assertion (NWE, NOE), for NAND Flash read or write access to common memory space on socket x:."]
        #[inline(always)]
        pub const fn set_memset(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Common memory wait time Defines the minimum number of HCLK (+1) clock cycles to assert the command (NWE, NOE), for NAND Flash read or write access to common memory space on socket. The duration of command assertion is extended if the wait signal (NWAIT) is active (low) at the end of the programmed value of HCLK:."]
        #[must_use]
        #[inline(always)]
        pub const fn memwait(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Common memory wait time Defines the minimum number of HCLK (+1) clock cycles to assert the command (NWE, NOE), for NAND Flash read or write access to common memory space on socket. The duration of command assertion is extended if the wait signal (NWAIT) is active (low) at the end of the programmed value of HCLK:."]
        #[inline(always)]
        pub const fn set_memwait(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Common memory hold time Defines the number of HCLK clock cycles for write access and HCLK (+2) clock cycles for read access during which the address is held (and data for write accesses) after the command is deasserted (NWE, NOE), for NAND Flash read or write access to common memory space on socket x:."]
        #[must_use]
        #[inline(always)]
        pub const fn memhold(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Common memory hold time Defines the number of HCLK clock cycles for write access and HCLK (+2) clock cycles for read access during which the address is held (and data for write accesses) after the command is deasserted (NWE, NOE), for NAND Flash read or write access to common memory space on socket x:."]
        #[inline(always)]
        pub const fn set_memhold(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Common memory x data bus Hi-Z time Defines the number of HCLK clock cycles during which the data bus is kept Hi-Z after the start of a NAND Flash write access to common memory space on socket. This is only valid for write transactions:."]
        #[must_use]
        #[inline(always)]
        pub const fn memhiz(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Common memory x data bus Hi-Z time Defines the number of HCLK clock cycles during which the data bus is kept Hi-Z after the start of a NAND Flash write access to common memory space on socket. This is only valid for write transactions:."]
        #[inline(always)]
        pub const fn set_memhiz(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Pmem {
        #[inline(always)]
        fn default() -> Pmem {
            Pmem(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pmem {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pmem")
                .field("memset", &self.memset())
                .field("memwait", &self.memwait())
                .field("memhold", &self.memhold())
                .field("memhiz", &self.memhiz())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pmem {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pmem {{ memset: {=u8:?}, memwait: {=u8:?}, memhold: {=u8:?}, memhiz: {=u8:?} }}",
                self.memset(),
                self.memwait(),
                self.memhold(),
                self.memhiz()
            )
        }
    }
    #[doc = "SDRAM Command Mode register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sdcmr(pub u32);
    impl Sdcmr {
        #[doc = "Command mode These bits define the command issued to the SDRAM device. Note: When a command is issued, at least one Command Target Bank bit ( CTB1 or CTB2) must be set otherwise the command will be ignored. Note: If two SDRAM banks are used, the Auto-refresh and PALL command must be issued simultaneously to the two devices with CTB1 and CTB2 bits set otherwise the command will be ignored. Note: If only one SDRAM bank is used and a command is issued with it’s associated CTB bit set, the other CTB bit of the the unused bank must be kept to 0."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> super::vals::Mode {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Mode::from_bits(val as u8)
        }
        #[doc = "Command mode These bits define the command issued to the SDRAM device. Note: When a command is issued, at least one Command Target Bank bit ( CTB1 or CTB2) must be set otherwise the command will be ignored. Note: If two SDRAM banks are used, the Auto-refresh and PALL command must be issued simultaneously to the two devices with CTB1 and CTB2 bits set otherwise the command will be ignored. Note: If only one SDRAM bank is used and a command is issued with it’s associated CTB bit set, the other CTB bit of the the unused bank must be kept to 0."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: super::vals::Mode) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "Command target bank 2 (DS2 in the reference manual)"]
        #[must_use]
        #[inline(always)]
        pub const fn ctb2(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Command target bank 2 (DS2 in the reference manual)"]
        #[inline(always)]
        pub const fn set_ctb2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Command target bank 1 (DS1 in the reference manual)"]
        #[must_use]
        #[inline(always)]
        pub const fn ctb1(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Command target bank 1 (DS1 in the reference manual)"]
        #[inline(always)]
        pub const fn set_ctb1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Number of Auto-refresh These bits define the number of consecutive Auto-refresh commands issued when MODE = ‘011’. ...."]
        #[must_use]
        #[inline(always)]
        pub const fn nrfs(&self) -> u8 {
            let val = (self.0 >> 5usize) & 0x0f;
            val as u8
        }
        #[doc = "Number of Auto-refresh These bits define the number of consecutive Auto-refresh commands issued when MODE = ‘011’. ...."]
        #[inline(always)]
        pub const fn set_nrfs(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 5usize)) | (((val as u32) & 0x0f) << 5usize);
        }
        #[doc = "Mode register definition. Bits 13:12 are applied to BA\\[1:0\\], bits 11:0 to A\\[11:0\\]"]
        #[must_use]
        #[inline(always)]
        pub const fn mrd(&self) -> u16 {
            let val = (self.0 >> 9usize) & 0x3fff;
            val as u16
        }
        #[doc = "Mode register definition. Bits 13:12 are applied to BA\\[1:0\\], bits 11:0 to A\\[11:0\\]"]
        #[inline(always)]
        pub const fn set_mrd(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 9usize)) | (((val as u32) & 0x3fff) << 9usize);
        }
    }
    impl Default for Sdcmr {
        #[inline(always)]
        fn default() -> Sdcmr {
            Sdcmr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sdcmr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sdcmr")
                .field("mode", &self.mode())
                .field("ctb2", &self.ctb2())
                .field("ctb1", &self.ctb1())
                .field("nrfs", &self.nrfs())
                .field("mrd", &self.mrd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sdcmr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sdcmr {{ mode: {:?}, ctb2: {=bool:?}, ctb1: {=bool:?}, nrfs: {=u8:?}, mrd: {=u16:?} }}",
                self.mode(),
                self.ctb2(),
                self.ctb1(),
                self.nrfs(),
                self.mrd()
            )
        }
    }
    #[doc = "SDRAM control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sdcr(pub u32);
    impl Sdcr {
        #[doc = "Number of column address bits These bits define the number of bits of a column address."]
        #[must_use]
        #[inline(always)]
        pub const fn nc(&self) -> super::vals::Nc {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Nc::from_bits(val as u8)
        }
        #[doc = "Number of column address bits These bits define the number of bits of a column address."]
        #[inline(always)]
        pub const fn set_nc(&mut self, val: super::vals::Nc) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Number of row address bits These bits define the number of bits of a row address."]
        #[must_use]
        #[inline(always)]
        pub const fn nr(&self) -> super::vals::Nr {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Nr::from_bits(val as u8)
        }
        #[doc = "Number of row address bits These bits define the number of bits of a row address."]
        #[inline(always)]
        pub const fn set_nr(&mut self, val: super::vals::Nr) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "Memory data bus width. These bits define the memory device width."]
        #[must_use]
        #[inline(always)]
        pub const fn mwid(&self) -> super::vals::Mwid {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Mwid::from_bits(val as u8)
        }
        #[doc = "Memory data bus width. These bits define the memory device width."]
        #[inline(always)]
        pub const fn set_mwid(&mut self, val: super::vals::Mwid) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "Number of internal banks This bit sets the number of internal banks."]
        #[must_use]
        #[inline(always)]
        pub const fn nb(&self) -> super::vals::Nb {
            let val = (self.0 >> 6usize) & 0x01;
            super::vals::Nb::from_bits(val as u8)
        }
        #[doc = "Number of internal banks This bit sets the number of internal banks."]
        #[inline(always)]
        pub const fn set_nb(&mut self, val: super::vals::Nb) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val.to_bits() as u32) & 0x01) << 6usize);
        }
        #[doc = "CAS Latency This bits sets the SDRAM CAS latency in number of memory clock cycles."]
        #[must_use]
        #[inline(always)]
        pub const fn cas(&self) -> super::vals::Cas {
            let val = (self.0 >> 7usize) & 0x03;
            super::vals::Cas::from_bits(val as u8)
        }
        #[doc = "CAS Latency This bits sets the SDRAM CAS latency in number of memory clock cycles."]
        #[inline(always)]
        pub const fn set_cas(&mut self, val: super::vals::Cas) {
            self.0 = (self.0 & !(0x03 << 7usize)) | (((val.to_bits() as u32) & 0x03) << 7usize);
        }
        #[doc = "Write protection This bit enables write mode access to the SDRAM bank."]
        #[must_use]
        #[inline(always)]
        pub const fn wp(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Write protection This bit enables write mode access to the SDRAM bank."]
        #[inline(always)]
        pub const fn set_wp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "SDRAM clock configuration These bits define the SDRAM clock period for both SDRAM banks and allow disabling the clock before changing the frequency. In this case the SDRAM must be re-initialized. Note: The corresponding bits in the FMC_SDCR2 register are don’t care."]
        #[must_use]
        #[inline(always)]
        pub const fn sdclk(&self) -> super::vals::Sdclk {
            let val = (self.0 >> 10usize) & 0x03;
            super::vals::Sdclk::from_bits(val as u8)
        }
        #[doc = "SDRAM clock configuration These bits define the SDRAM clock period for both SDRAM banks and allow disabling the clock before changing the frequency. In this case the SDRAM must be re-initialized. Note: The corresponding bits in the FMC_SDCR2 register are don’t care."]
        #[inline(always)]
        pub const fn set_sdclk(&mut self, val: super::vals::Sdclk) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
        }
        #[doc = "Read pipe These bits define the delay, in clock cycles, for reading data after CAS latency. Note: The corresponding bits in the FMC_SDCR2 register is read only."]
        #[must_use]
        #[inline(always)]
        pub const fn rpipe(&self) -> super::vals::Rpipe {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Rpipe::from_bits(val as u8)
        }
        #[doc = "Read pipe These bits define the delay, in clock cycles, for reading data after CAS latency. Note: The corresponding bits in the FMC_SDCR2 register is read only."]
        #[inline(always)]
        pub const fn set_rpipe(&mut self, val: super::vals::Rpipe) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "SDRAM device enable"]
        #[must_use]
        #[inline(always)]
        pub const fn sden(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "SDRAM device enable"]
        #[inline(always)]
        pub const fn set_sden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "SDRAM device initialization. 1: initialization is complete and the device is ready to be accessed; 0: AXI accesses are rejected with a slave error"]
        #[must_use]
        #[inline(always)]
        pub const fn sdinit(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "SDRAM device initialization. 1: initialization is complete and the device is ready to be accessed; 0: AXI accesses are rejected with a slave error"]
        #[inline(always)]
        pub const fn set_sdinit(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
    }
    impl Default for Sdcr {
        #[inline(always)]
        fn default() -> Sdcr {
            Sdcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sdcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sdcr")
                .field("nc", &self.nc())
                .field("nr", &self.nr())
                .field("mwid", &self.mwid())
                .field("nb", &self.nb())
                .field("cas", &self.cas())
                .field("wp", &self.wp())
                .field("sdclk", &self.sdclk())
                .field("rpipe", &self.rpipe())
                .field("sden", &self.sden())
                .field("sdinit", &self.sdinit())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sdcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sdcr {{ nc: {:?}, nr: {:?}, mwid: {:?}, nb: {:?}, cas: {:?}, wp: {=bool:?}, sdclk: {:?}, rpipe: {:?}, sden: {=bool:?}, sdinit: {=bool:?} }}",
                self.nc(),
                self.nr(),
                self.mwid(),
                self.nb(),
                self.cas(),
                self.wp(),
                self.sdclk(),
                self.rpipe(),
                self.sden(),
                self.sdinit()
            )
        }
    }
    #[doc = "SDRAM refresh timer register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sdrtr(pub u32);
    impl Sdrtr {
        #[doc = "Clear Refresh error flag This bit is used to clear the Refresh Error Flag (RE) in the Status Register."]
        #[must_use]
        #[inline(always)]
        pub const fn cre(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Clear Refresh error flag This bit is used to clear the Refresh Error Flag (RE) in the Status Register."]
        #[inline(always)]
        pub const fn set_cre(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Refresh Timer Count This 13-bit field defines the refresh rate of the SDRAM device. It is expressed in number of memory clock cycles. It must be set at least to 41 SDRAM clock cycles (0x29). Refresh rate = (COUNT + 1) x SDRAM frequency clock COUNT = (SDRAM refresh period / Number of rows) - 20."]
        #[must_use]
        #[inline(always)]
        pub const fn count(&self) -> u16 {
            let val = (self.0 >> 1usize) & 0x1fff;
            val as u16
        }
        #[doc = "Refresh Timer Count This 13-bit field defines the refresh rate of the SDRAM device. It is expressed in number of memory clock cycles. It must be set at least to 41 SDRAM clock cycles (0x29). Refresh rate = (COUNT + 1) x SDRAM frequency clock COUNT = (SDRAM refresh period / Number of rows) - 20."]
        #[inline(always)]
        pub const fn set_count(&mut self, val: u16) {
            self.0 = (self.0 & !(0x1fff << 1usize)) | (((val as u32) & 0x1fff) << 1usize);
        }
        #[doc = "RES Interrupt Enable."]
        #[must_use]
        #[inline(always)]
        pub const fn reie(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "RES Interrupt Enable."]
        #[inline(always)]
        pub const fn set_reie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
    }
    impl Default for Sdrtr {
        #[inline(always)]
        fn default() -> Sdrtr {
            Sdrtr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sdrtr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sdrtr")
                .field("cre", &self.cre())
                .field("count", &self.count())
                .field("reie", &self.reie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sdrtr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sdrtr {{ cre: {=bool:?}, count: {=u16:?}, reie: {=bool:?} }}",
                self.cre(),
                self.count(),
                self.reie()
            )
        }
    }
    #[doc = "SDRAM status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sdsr(pub u32);
    impl Sdsr {
        #[doc = "Refresh error flag An interrupt is generated if REIE = 1 and RE = 1."]
        #[must_use]
        #[inline(always)]
        pub const fn re(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Refresh error flag An interrupt is generated if REIE = 1 and RE = 1."]
        #[inline(always)]
        pub const fn set_re(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Status mode for bank 1"]
        #[must_use]
        #[inline(always)]
        pub const fn modes1(&self) -> super::vals::Modes {
            let val = (self.0 >> 1usize) & 0x03;
            super::vals::Modes::from_bits(val as u8)
        }
        #[doc = "Status mode for bank 1"]
        #[inline(always)]
        pub const fn set_modes1(&mut self, val: super::vals::Modes) {
            self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u32) & 0x03) << 1usize);
        }
        #[doc = "Status mode for bank 2"]
        #[must_use]
        #[inline(always)]
        pub const fn modes2(&self) -> super::vals::Modes {
            let val = (self.0 >> 3usize) & 0x03;
            super::vals::Modes::from_bits(val as u8)
        }
        #[doc = "Status mode for bank 2"]
        #[inline(always)]
        pub const fn set_modes2(&mut self, val: super::vals::Modes) {
            self.0 = (self.0 & !(0x03 << 3usize)) | (((val.to_bits() as u32) & 0x03) << 3usize);
        }
        #[doc = "Previous command status. 1: command complete in the SDRAM clock domain"]
        #[must_use]
        #[inline(always)]
        pub const fn cmdok(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Previous command status. 1: command complete in the SDRAM clock domain"]
        #[inline(always)]
        pub const fn set_cmdok(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Sdsr {
        #[inline(always)]
        fn default() -> Sdsr {
            Sdsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sdsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sdsr")
                .field("re", &self.re())
                .field("modes1", &self.modes1())
                .field("modes2", &self.modes2())
                .field("cmdok", &self.cmdok())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sdsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sdsr {{ re: {=bool:?}, modes1: {:?}, modes2: {:?}, cmdok: {=bool:?} }}",
                self.re(),
                self.modes1(),
                self.modes2(),
                self.cmdok()
            )
        }
    }
    #[doc = "SDRAM timing register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sdtr(pub u32);
    impl Sdtr {
        #[doc = "Load Mode Register to Active These bits define the delay between a Load Mode Register command and an Active or Refresh command in number of memory clock cycles. ...."]
        #[must_use]
        #[inline(always)]
        pub const fn tmrd(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Load Mode Register to Active These bits define the delay between a Load Mode Register command and an Active or Refresh command in number of memory clock cycles. ...."]
        #[inline(always)]
        pub const fn set_tmrd(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Exit Self-refresh delay These bits define the delay from releasing the Self-refresh command to issuing the Activate command in number of memory clock cycles. .... Note: If two SDRAM devices are used, the FMC_SDTR1 and FMC_SDTR2 must be programmed with the same TXSR timing corresponding to the slowest SDRAM device."]
        #[must_use]
        #[inline(always)]
        pub const fn txsr(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Exit Self-refresh delay These bits define the delay from releasing the Self-refresh command to issuing the Activate command in number of memory clock cycles. .... Note: If two SDRAM devices are used, the FMC_SDTR1 and FMC_SDTR2 must be programmed with the same TXSR timing corresponding to the slowest SDRAM device."]
        #[inline(always)]
        pub const fn set_txsr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Self refresh time These bits define the minimum Self-refresh period in number of memory clock cycles. ...."]
        #[must_use]
        #[inline(always)]
        pub const fn tras(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Self refresh time These bits define the minimum Self-refresh period in number of memory clock cycles. ...."]
        #[inline(always)]
        pub const fn set_tras(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Row cycle delay These bits define the delay between the Refresh command and the Activate command, as well as the delay between two consecutive Refresh commands. It is expressed in number of memory clock cycles. The TRC timing is only configured in the FMC_SDTR1 register. If two SDRAM devices are used, the TRC must be programmed with the timings of the slowest device. .... Note: TRC must match the TRC and TRFC (Auto Refresh period) timings defined in the SDRAM device datasheet. Note: The corresponding bits in the FMC_SDTR2 register are don’t care."]
        #[must_use]
        #[inline(always)]
        pub const fn trc(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x0f;
            val as u8
        }
        #[doc = "Row cycle delay These bits define the delay between the Refresh command and the Activate command, as well as the delay between two consecutive Refresh commands. It is expressed in number of memory clock cycles. The TRC timing is only configured in the FMC_SDTR1 register. If two SDRAM devices are used, the TRC must be programmed with the timings of the slowest device. .... Note: TRC must match the TRC and TRFC (Auto Refresh period) timings defined in the SDRAM device datasheet. Note: The corresponding bits in the FMC_SDTR2 register are don’t care."]
        #[inline(always)]
        pub const fn set_trc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
        }
        #[doc = "Recovery delay These bits define the delay between a Write and a Precharge command in number of memory clock cycles. .... Note: TWR must be programmed to match the write recovery time (t<sub>WR</sub>) defined in the SDRAM datasheet, and to guarantee that: Note: TWR ≥ TRAS - TRCD and TWR ≥TRC - TRCD - TRP Note: Example: TRAS= 4 cycles, TRCD= 2 cycles. So, TWR >= 2 cycles. TWR must be programmed to 0x1. Note: If two SDRAM devices are used, the FMC_SDTR1 and FMC_SDTR2 must be programmed with the same TWR timing corresponding to the slowest SDRAM device. Note: If only one SDRAM device is used, the TWR timing must be kept at reset value (0xF) for the not used bank."]
        #[must_use]
        #[inline(always)]
        pub const fn twr(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x0f;
            val as u8
        }
        #[doc = "Recovery delay These bits define the delay between a Write and a Precharge command in number of memory clock cycles. .... Note: TWR must be programmed to match the write recovery time (t<sub>WR</sub>) defined in the SDRAM datasheet, and to guarantee that: Note: TWR ≥ TRAS - TRCD and TWR ≥TRC - TRCD - TRP Note: Example: TRAS= 4 cycles, TRCD= 2 cycles. So, TWR >= 2 cycles. TWR must be programmed to 0x1. Note: If two SDRAM devices are used, the FMC_SDTR1 and FMC_SDTR2 must be programmed with the same TWR timing corresponding to the slowest SDRAM device. Note: If only one SDRAM device is used, the TWR timing must be kept at reset value (0xF) for the not used bank."]
        #[inline(always)]
        pub const fn set_twr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
        }
        #[doc = "Row precharge delay These bits define the delay between a Precharge command and another command in number of memory clock cycles. The TRP timing is only configured in the FMC_SDTR1 register. If two SDRAM devices are used, the TRP must be programmed with the timing of the slowest device. .... Note: The corresponding bits in the FMC_SDTR2 register are don’t care."]
        #[must_use]
        #[inline(always)]
        pub const fn trp(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x0f;
            val as u8
        }
        #[doc = "Row precharge delay These bits define the delay between a Precharge command and another command in number of memory clock cycles. The TRP timing is only configured in the FMC_SDTR1 register. If two SDRAM devices are used, the TRP must be programmed with the timing of the slowest device. .... Note: The corresponding bits in the FMC_SDTR2 register are don’t care."]
        #[inline(always)]
        pub const fn set_trp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 20usize)) | (((val as u32) & 0x0f) << 20usize);
        }
        #[doc = "Row to column delay These bits define the delay between the Activate command and a Read/Write command in number of memory clock cycles. ...."]
        #[must_use]
        #[inline(always)]
        pub const fn trcd(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x0f;
            val as u8
        }
        #[doc = "Row to column delay These bits define the delay between the Activate command and a Read/Write command in number of memory clock cycles. ...."]
        #[inline(always)]
        pub const fn set_trcd(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 24usize)) | (((val as u32) & 0x0f) << 24usize);
        }
    }
    impl Default for Sdtr {
        #[inline(always)]
        fn default() -> Sdtr {
            Sdtr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sdtr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sdtr")
                .field("tmrd", &self.tmrd())
                .field("txsr", &self.txsr())
                .field("tras", &self.tras())
                .field("trc", &self.trc())
                .field("twr", &self.twr())
                .field("trp", &self.trp())
                .field("trcd", &self.trcd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sdtr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sdtr {{ tmrd: {=u8:?}, txsr: {=u8:?}, tras: {=u8:?}, trc: {=u8:?}, twr: {=u8:?}, trp: {=u8:?}, trcd: {=u8:?} }}",
                self.tmrd(),
                self.txsr(),
                self.tras(),
                self.trc(),
                self.twr(),
                self.trp(),
                self.trcd()
            )
        }
    }
    #[doc = "FMC status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "FMC isolation state with respect to the AXI interface"]
        #[must_use]
        #[inline(always)]
        pub const fn isost(&self) -> super::vals::Isost {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Isost::from_bits(val as u8)
        }
        #[doc = "FMC isolation state with respect to the AXI interface"]
        #[inline(always)]
        pub const fn set_isost(&mut self, val: super::vals::Isost) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Pipe empty flag"]
        #[must_use]
        #[inline(always)]
        pub const fn pef(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Pipe empty flag"]
        #[inline(always)]
        pub const fn set_pef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "NAND write request flag (1: no NAND flash write requests pending)"]
        #[must_use]
        #[inline(always)]
        pub const fn nwrf(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "NAND write request flag (1: no NAND flash write requests pending)"]
        #[inline(always)]
        pub const fn set_nwrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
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
                .field("isost", &self.isost())
                .field("pef", &self.pef())
                .field("nwrf", &self.nwrf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ isost: {:?}, pef: {=bool:?}, nwrf: {=bool:?} }}",
                self.isost(),
                self.pef(),
                self.nwrf()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Accmod {
        #[doc = "Access mode A"]
        A = 0x0,
        #[doc = "Access mode B"]
        B = 0x01,
        #[doc = "Access mode C"]
        C = 0x02,
        #[doc = "Access mode D"]
        D = 0x03,
    }
    impl Accmod {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Accmod {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Accmod {
        #[inline(always)]
        fn from(val: u8) -> Accmod {
            Accmod::from_bits(val)
        }
    }
    impl From<Accmod> for u8 {
        #[inline(always)]
        fn from(val: Accmod) -> u8 {
            Accmod::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Bchecc {
        #[doc = "4-bit BCH (4-bit error correction and 8-bit error detection per 512 bytes)"]
        Bch4 = 0x0,
        #[doc = "8-bit BCH (8-bit error correction and 16-bit error detection per 512 bytes)"]
        Bch8 = 0x01,
    }
    impl Bchecc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Bchecc {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Bchecc {
        #[inline(always)]
        fn from(val: u8) -> Bchecc {
            Bchecc::from_bits(val)
        }
    }
    impl From<Bchecc> for u8 {
        #[inline(always)]
        fn from(val: Bchecc) -> u8 {
            Bchecc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Bmap {
        #[doc = "Default mapping"]
        Default = 0x0,
        #[doc = "Devices are remapped (NOR/PSRAM and SDRAM device 1 regions swapped)"]
        SwapNorSdram = 0x01,
        #[doc = "Devices are remapped"]
        RemapSdramBank2 = 0x02,
        #[doc = "All memory region accesses are ignored, a bus error is generated"]
        Disable = 0x03,
    }
    impl Bmap {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Bmap {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Bmap {
        #[inline(always)]
        fn from(val: u8) -> Bmap {
            Bmap::from_bits(val)
        }
    }
    impl From<Bmap> for u8 {
        #[inline(always)]
        fn from(val: Bmap) -> u8 {
            Bmap::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cas {
        _RESERVED_0 = 0x0,
        #[doc = "1 cycle"]
        Clocks1 = 0x01,
        #[doc = "2 cycles"]
        Clocks2 = 0x02,
        #[doc = "3 cycles"]
        Clocks3 = 0x03,
    }
    impl Cas {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cas {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cas {
        #[inline(always)]
        fn from(val: u8) -> Cas {
            Cas::from_bits(val)
        }
    }
    impl From<Cas> for u8 {
        #[inline(always)]
        fn from(val: Cas) -> u8 {
            Cas::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cpsize {
        #[doc = "No burst split when crossing page boundary"]
        NoBurstSplit = 0x0,
        #[doc = "128 bytes CRAM page size"]
        Bytes128 = 0x01,
        #[doc = "256 bytes CRAM page size"]
        Bytes256 = 0x02,
        #[doc = "512 bytes CRAM page size"]
        Bytes512 = 0x03,
        #[doc = "1024 bytes CRAM page size"]
        Bytes1024 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Cpsize {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cpsize {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cpsize {
        #[inline(always)]
        fn from(val: u8) -> Cpsize {
            Cpsize::from_bits(val)
        }
    }
    impl From<Cpsize> for u8 {
        #[inline(always)]
        fn from(val: Cpsize) -> u8 {
            Cpsize::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cscount {
        #[doc = "Counter disabled"]
        Disable = 0x0,
        #[doc = "NEx deasserted after 1 fmc_ker_ck clock cycle"]
        Cycles1 = 0x01,
        #[doc = "NEx deasserted after 64 fmc_ker_ck clock cycles"]
        Cycles64 = 0x02,
        #[doc = "NEx deasserted after 256 fmc_ker_ck clock cycles"]
        Cycles256 = 0x03,
    }
    impl Cscount {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cscount {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cscount {
        #[inline(always)]
        fn from(val: u8) -> Cscount {
            Cscount::from_bits(val)
        }
    }
    impl From<Cscount> for u8 {
        #[inline(always)]
        fn from(val: Cscount) -> u8 {
            Cscount::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Eccalg {
        #[doc = "Hamming algorithm"]
        Hamming = 0x0,
        #[doc = "BCH algorithm"]
        Bch = 0x01,
    }
    impl Eccalg {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Eccalg {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Eccalg {
        #[inline(always)]
        fn from(val: u8) -> Eccalg {
            Eccalg::from_bits(val)
        }
    }
    impl From<Eccalg> for u8 {
        #[inline(always)]
        fn from(val: Eccalg) -> u8 {
            Eccalg::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Eccps {
        #[doc = "ECC sector size 256 bytes"]
        Bytes256 = 0x0,
        #[doc = "ECC sector size 512 bytes"]
        Bytes512 = 0x01,
        #[doc = "ECC sector size 1024 bytes"]
        Bytes1024 = 0x02,
        #[doc = "ECC sector size 2048 bytes"]
        Bytes2048 = 0x03,
        #[doc = "ECC sector size 4096 bytes"]
        Bytes4096 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Eccps {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Eccps {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Eccps {
        #[inline(always)]
        fn from(val: u8) -> Eccps {
            Eccps::from_bits(val)
        }
    }
    impl From<Eccps> for u8 {
        #[inline(always)]
        fn from(val: Eccps) -> u8 {
            Eccps::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Isost {
        #[doc = "FMC is not isolated, AXI transactions are handled"]
        NotIsolated = 0x0,
        #[doc = "FMC has been enabled (FMCEN = 1) and waits for the end of pending AXI transactions before going to non-isolated state"]
        Enabling = 0x01,
        #[doc = "FMC has been disabled (FMCEN = 0) and waits for the end of pending AXI transactions before going to isolated state"]
        Disabling = 0x02,
        #[doc = "FMC is isolated from its AXI interface, all AXI requests lead to error responses"]
        Isolated = 0x03,
    }
    impl Isost {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Isost {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Isost {
        #[inline(always)]
        fn from(val: u8) -> Isost {
            Isost::from_bits(val)
        }
    }
    impl From<Isost> for u8 {
        #[inline(always)]
        fn from(val: Isost) -> u8 {
            Isost::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mode {
        #[doc = "Normal Mode"]
        Normal = 0x0,
        _RESERVED_1 = 0x01,
        #[doc = "PALL (All Bank Precharge) command"]
        Pall = 0x02,
        #[doc = "Auto-refresh command"]
        AutoRefreshCommand = 0x03,
        #[doc = "Load Mode Register"]
        LoadModeRegister = 0x04,
        #[doc = "Self-refresh command"]
        SelfRefreshCommand = 0x05,
        #[doc = "Power-down command"]
        PowerDownCommand = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Mode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mode {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Mode {
        #[inline(always)]
        fn from(val: u8) -> Mode {
            Mode::from_bits(val)
        }
    }
    impl From<Mode> for u8 {
        #[inline(always)]
        fn from(val: Mode) -> u8 {
            Mode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Modes {
        #[doc = "Normal Mode"]
        Normal = 0x0,
        #[doc = "Self-refresh mode"]
        SelfRefresh = 0x01,
        #[doc = "Power-down mode"]
        PowerDown = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Modes {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Modes {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Modes {
        #[inline(always)]
        fn from(val: u8) -> Modes {
            Modes::from_bits(val)
        }
    }
    impl From<Modes> for u8 {
        #[inline(always)]
        fn from(val: Modes) -> u8 {
            Modes::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mtyp {
        #[doc = "SRAM memory type"]
        Sram = 0x0,
        #[doc = "PSRAM (CRAM) memory type"]
        Psram = 0x01,
        #[doc = "NOR Flash/OneNAND Flash"]
        Flash = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Mtyp {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mtyp {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Mtyp {
        #[inline(always)]
        fn from(val: u8) -> Mtyp {
            Mtyp::from_bits(val)
        }
    }
    impl From<Mtyp> for u8 {
        #[inline(always)]
        fn from(val: Mtyp) -> u8 {
            Mtyp::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mwid {
        #[doc = "Memory data bus width 8 bits"]
        Bits8 = 0x0,
        #[doc = "Memory data bus width 16 bits"]
        Bits16 = 0x01,
        #[doc = "Memory data bus width 32 bits"]
        Bits32 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Mwid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mwid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Mwid {
        #[inline(always)]
        fn from(val: u8) -> Mwid {
            Mwid::from_bits(val)
        }
    }
    impl From<Mwid> for u8 {
        #[inline(always)]
        fn from(val: Mwid) -> u8 {
            Mwid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Nb {
        #[doc = "Two internal Banks"]
        Nb2 = 0x0,
        #[doc = "Four internal Banks"]
        Nb4 = 0x01,
    }
    impl Nb {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Nb {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Nb {
        #[inline(always)]
        fn from(val: u8) -> Nb {
            Nb::from_bits(val)
        }
    }
    impl From<Nb> for u8 {
        #[inline(always)]
        fn from(val: Nb) -> u8 {
            Nb::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Nc {
        #[doc = "8 bits"]
        Bits8 = 0x0,
        #[doc = "9 bits"]
        Bits9 = 0x01,
        #[doc = "10 bits"]
        Bits10 = 0x02,
        #[doc = "11 bits"]
        Bits11 = 0x03,
    }
    impl Nc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Nc {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Nc {
        #[inline(always)]
        fn from(val: u8) -> Nc {
            Nc::from_bits(val)
        }
    }
    impl From<Nc> for u8 {
        #[inline(always)]
        fn from(val: Nc) -> u8 {
            Nc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Nr {
        #[doc = "11 bits"]
        Bits11 = 0x0,
        #[doc = "12 bits"]
        Bits12 = 0x01,
        #[doc = "13 bits"]
        Bits13 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Nr {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Nr {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Nr {
        #[inline(always)]
        fn from(val: u8) -> Nr {
            Nr::from_bits(val)
        }
    }
    impl From<Nr> for u8 {
        #[inline(always)]
        fn from(val: Nr) -> u8 {
            Nr::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pwid {
        #[doc = "External memory device width 8 bits"]
        Bits8 = 0x0,
        #[doc = "External memory device width 16 bits"]
        Bits16 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Pwid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pwid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pwid {
        #[inline(always)]
        fn from(val: u8) -> Pwid {
            Pwid::from_bits(val)
        }
    }
    impl From<Pwid> for u8 {
        #[inline(always)]
        fn from(val: Pwid) -> u8 {
            Pwid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Rpipe {
        #[doc = "No clock cycle delay"]
        NoDelay = 0x0,
        #[doc = "One clock cycle delay"]
        Clocks1 = 0x01,
        #[doc = "Two clock cycles delay"]
        Clocks2 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Rpipe {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Rpipe {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Rpipe {
        #[inline(always)]
        fn from(val: u8) -> Rpipe {
            Rpipe::from_bits(val)
        }
    }
    impl From<Rpipe> for u8 {
        #[inline(always)]
        fn from(val: Rpipe) -> u8 {
            Rpipe::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Sdclk {
        #[doc = "SDCLK clock disabled"]
        Disable = 0x0,
        #[doc = "SDCLK period = 1 x fmc_ker_ck period"]
        Div1 = 0x01,
        #[doc = "SDCLK period = 2 x fmc_ker_ck period"]
        Div2 = 0x02,
        #[doc = "SDCLK period = 3 x fmc_ker_ck period"]
        Div3 = 0x03,
    }
    impl Sdclk {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Sdclk {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Sdclk {
        #[inline(always)]
        fn from(val: u8) -> Sdclk {
            Sdclk::from_bits(val)
        }
    }
    impl From<Sdclk> for u8 {
        #[inline(always)]
        fn from(val: Sdclk) -> u8 {
            Sdclk::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Waitcfg {
        #[doc = "NWAIT signal is active one data cycle before wait state"]
        BeforeWaitState = 0x0,
        #[doc = "NWAIT signal is active during wait state"]
        DuringWaitState = 0x01,
    }
    impl Waitcfg {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Waitcfg {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Waitcfg {
        #[inline(always)]
        fn from(val: u8) -> Waitcfg {
            Waitcfg::from_bits(val)
        }
    }
    impl From<Waitcfg> for u8 {
        #[inline(always)]
        fn from(val: Waitcfg) -> u8 {
            Waitcfg::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Waitpol {
        #[doc = "NWAIT active low"]
        ActiveLow = 0x0,
        #[doc = "NWAIT active high"]
        ActiveHigh = 0x01,
    }
    impl Waitpol {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Waitpol {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Waitpol {
        #[inline(always)]
        fn from(val: u8) -> Waitpol {
            Waitpol::from_bits(val)
        }
    }
    impl From<Waitpol> for u8 {
        #[inline(always)]
        fn from(val: Waitpol) -> u8 {
            Waitpol::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Wen {
        #[doc = "Read access enabled"]
        Read = 0x0,
        #[doc = "Write access enabled"]
        Write = 0x01,
    }
    impl Wen {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Wen {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Wen {
        #[inline(always)]
        fn from(val: u8) -> Wen {
            Wen::from_bits(val)
        }
    }
    impl From<Wen> for u8 {
        #[inline(always)]
        fn from(val: Wen) -> u8 {
            Wen::to_bits(val)
        }
    }
}
