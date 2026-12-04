#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Secure digital input/output interface"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Sdmmc {
    ptr: *mut u8,
}
unsafe impl Send for Sdmmc {}
unsafe impl Sync for Sdmmc {}
impl Sdmmc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "power control register"]
    #[inline(always)]
    pub const fn power(self) -> crate::common::Reg<regs::Power, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "SDI clock control register"]
    #[inline(always)]
    pub const fn clkcr(self) -> crate::common::Reg<regs::Clkcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "argument register"]
    #[inline(always)]
    pub const fn argr(self) -> crate::common::Reg<regs::Argr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "command register"]
    #[inline(always)]
    pub const fn cmdr(self) -> crate::common::Reg<regs::Cmdr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "command response register"]
    #[inline(always)]
    pub const fn respcmdr(self) -> crate::common::Reg<regs::Respcmdr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "response 1..4 register"]
    #[inline(always)]
    pub const fn respr(self, n: usize) -> crate::common::Reg<regs::ResPxR, crate::common::R> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize + n * 4usize) as _) }
    }
    #[doc = "data timer register"]
    #[inline(always)]
    pub const fn dtimer(self) -> crate::common::Reg<regs::Dtimer, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "data length register"]
    #[inline(always)]
    pub const fn dlenr(self) -> crate::common::Reg<regs::Dlenr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "data control register"]
    #[inline(always)]
    pub const fn dctrl(self) -> crate::common::Reg<regs::Dctrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "data counter register"]
    #[inline(always)]
    pub const fn dcntr(self) -> crate::common::Reg<regs::Dcntr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "status register"]
    #[inline(always)]
    pub const fn star(self) -> crate::common::Reg<regs::Star, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "interrupt clear register"]
    #[inline(always)]
    pub const fn icr(self) -> crate::common::Reg<regs::Icr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "mask register"]
    #[inline(always)]
    pub const fn maskr(self) -> crate::common::Reg<regs::Maskr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "FIFO counter register"]
    #[inline(always)]
    pub const fn fifocnt(self) -> crate::common::Reg<regs::Fifocnt, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "data FIFO register (32 entries on sequential addresses)"]
    #[inline(always)]
    pub const fn fifor(self, n: usize) -> crate::common::Reg<regs::Fifor, crate::common::RW> {
        assert!(n < 32usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize + n * 4usize) as _) }
    }
}
pub mod regs {
    #[doc = "argument register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Argr(pub u32);
    impl Argr {
        #[doc = "Command argument"]
        #[must_use]
        #[inline(always)]
        pub const fn cmdarg(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Command argument"]
        #[inline(always)]
        pub const fn set_cmdarg(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Argr {
        #[inline(always)]
        fn default() -> Argr {
            Argr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Argr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Argr").field("cmdarg", &self.cmdarg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Argr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Argr {{ cmdarg: {=u32:?} }}", self.cmdarg())
        }
    }
    #[doc = "SDI clock control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Clkcr(pub u32);
    impl Clkcr {
        #[doc = "Clock divide factor"]
        #[must_use]
        #[inline(always)]
        pub const fn clkdiv(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Clock divide factor"]
        #[inline(always)]
        pub const fn set_clkdiv(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Clock enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clken(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Clock enable bit"]
        #[inline(always)]
        pub const fn set_clken(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Power saving configuration bit"]
        #[must_use]
        #[inline(always)]
        pub const fn pwrsav(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Power saving configuration bit"]
        #[inline(always)]
        pub const fn set_pwrsav(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Clock divider bypass enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn bypass(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Clock divider bypass enable bit"]
        #[inline(always)]
        pub const fn set_bypass(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Wide bus mode enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn widbus(&self) -> super::vals::Widbus {
            let val = (self.0 >> 11usize) & 0x03;
            super::vals::Widbus::from_bits(val as u8)
        }
        #[doc = "Wide bus mode enable bit"]
        #[inline(always)]
        pub const fn set_widbus(&mut self, val: super::vals::Widbus) {
            self.0 = (self.0 & !(0x03 << 11usize)) | (((val.to_bits() as u32) & 0x03) << 11usize);
        }
        #[doc = "SDIO_CK dephasing selection bit"]
        #[must_use]
        #[inline(always)]
        pub const fn negedge(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "SDIO_CK dephasing selection bit"]
        #[inline(always)]
        pub const fn set_negedge(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "HW Flow Control enable"]
        #[must_use]
        #[inline(always)]
        pub const fn hwfc_en(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "HW Flow Control enable"]
        #[inline(always)]
        pub const fn set_hwfc_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
    }
    impl Default for Clkcr {
        #[inline(always)]
        fn default() -> Clkcr {
            Clkcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Clkcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Clkcr")
                .field("clkdiv", &self.clkdiv())
                .field("clken", &self.clken())
                .field("pwrsav", &self.pwrsav())
                .field("bypass", &self.bypass())
                .field("widbus", &self.widbus())
                .field("negedge", &self.negedge())
                .field("hwfc_en", &self.hwfc_en())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Clkcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Clkcr {{ clkdiv: {=u8:?}, clken: {=bool:?}, pwrsav: {=bool:?}, bypass: {=bool:?}, widbus: {:?}, negedge: {=bool:?}, hwfc_en: {=bool:?} }}",
                self.clkdiv(),
                self.clken(),
                self.pwrsav(),
                self.bypass(),
                self.widbus(),
                self.negedge(),
                self.hwfc_en()
            )
        }
    }
    #[doc = "command register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmdr(pub u32);
    impl Cmdr {
        #[doc = "Command index"]
        #[must_use]
        #[inline(always)]
        pub const fn cmdindex(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Command index"]
        #[inline(always)]
        pub const fn set_cmdindex(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Wait for response bits"]
        #[must_use]
        #[inline(always)]
        pub const fn waitresp(&self) -> super::vals::Waitresp {
            let val = (self.0 >> 6usize) & 0x03;
            super::vals::Waitresp::from_bits(val as u8)
        }
        #[doc = "Wait for response bits"]
        #[inline(always)]
        pub const fn set_waitresp(&mut self, val: super::vals::Waitresp) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
        }
        #[doc = "CPSM waits for interrupt request"]
        #[must_use]
        #[inline(always)]
        pub const fn waitint(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "CPSM waits for interrupt request"]
        #[inline(always)]
        pub const fn set_waitint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "CPSM Waits for ends of data transfer (CmdPend internal signal)"]
        #[must_use]
        #[inline(always)]
        pub const fn waitpend(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "CPSM Waits for ends of data transfer (CmdPend internal signal)"]
        #[inline(always)]
        pub const fn set_waitpend(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Command path state machine (CPSM) Enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn cpsmen(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Command path state machine (CPSM) Enable bit"]
        #[inline(always)]
        pub const fn set_cpsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "SD I/O suspend command"]
        #[must_use]
        #[inline(always)]
        pub const fn sdiosuspend(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "SD I/O suspend command"]
        #[inline(always)]
        pub const fn set_sdiosuspend(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Enable CMD completion (CE-ATA) (only on STM32F1/F2/L1/F401/F405/F407/F411/F415/F417/F427/F429/F437/F439; reserved on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[must_use]
        #[inline(always)]
        pub const fn encmdcompl(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Enable CMD completion (CE-ATA) (only on STM32F1/F2/L1/F401/F405/F407/F411/F415/F417/F427/F429/F437/F439; reserved on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[inline(always)]
        pub const fn set_encmdcompl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "not interrupt enable (CE-ATA) (only on STM32F1/F2/L1/F401/F405/F407/F411/F415/F417/F427/F429/F437/F439; reserved on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[must_use]
        #[inline(always)]
        pub const fn nien(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "not interrupt enable (CE-ATA) (only on STM32F1/F2/L1/F401/F405/F407/F411/F415/F417/F427/F429/F437/F439; reserved on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[inline(always)]
        pub const fn set_nien(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "CE-ATA command, CPSM transfers CMD61 (only on STM32F1/F2/L1/F401/F405/F407/F411/F415/F417/F427/F429/F437/F439; reserved on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[must_use]
        #[inline(always)]
        pub const fn atacmd(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "CE-ATA command, CPSM transfers CMD61 (only on STM32F1/F2/L1/F401/F405/F407/F411/F415/F417/F427/F429/F437/F439; reserved on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[inline(always)]
        pub const fn set_atacmd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
    }
    impl Default for Cmdr {
        #[inline(always)]
        fn default() -> Cmdr {
            Cmdr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cmdr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cmdr")
                .field("cmdindex", &self.cmdindex())
                .field("waitresp", &self.waitresp())
                .field("waitint", &self.waitint())
                .field("waitpend", &self.waitpend())
                .field("cpsmen", &self.cpsmen())
                .field("sdiosuspend", &self.sdiosuspend())
                .field("encmdcompl", &self.encmdcompl())
                .field("nien", &self.nien())
                .field("atacmd", &self.atacmd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmdr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmdr {{ cmdindex: {=u8:?}, waitresp: {:?}, waitint: {=bool:?}, waitpend: {=bool:?}, cpsmen: {=bool:?}, sdiosuspend: {=bool:?}, encmdcompl: {=bool:?}, nien: {=bool:?}, atacmd: {=bool:?} }}",
                self.cmdindex(),
                self.waitresp(),
                self.waitint(),
                self.waitpend(),
                self.cpsmen(),
                self.sdiosuspend(),
                self.encmdcompl(),
                self.nien(),
                self.atacmd()
            )
        }
    }
    #[doc = "data counter register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dcntr(pub u32);
    impl Dcntr {
        #[doc = "Data count value"]
        #[must_use]
        #[inline(always)]
        pub const fn datacount(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x01ff_ffff;
            val as u32
        }
        #[doc = "Data count value"]
        #[inline(always)]
        pub const fn set_datacount(&mut self, val: u32) {
            self.0 = (self.0 & !(0x01ff_ffff << 0usize)) | (((val as u32) & 0x01ff_ffff) << 0usize);
        }
    }
    impl Default for Dcntr {
        #[inline(always)]
        fn default() -> Dcntr {
            Dcntr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dcntr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dcntr").field("datacount", &self.datacount()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dcntr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dcntr {{ datacount: {=u32:?} }}", self.datacount())
        }
    }
    #[doc = "data control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dctrl(pub u32);
    impl Dctrl {
        #[doc = "Data transfer enabled bit"]
        #[must_use]
        #[inline(always)]
        pub const fn dten(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Data transfer enabled bit"]
        #[inline(always)]
        pub const fn set_dten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Data transfer direction selection"]
        #[must_use]
        #[inline(always)]
        pub const fn dtdir(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Data transfer direction selection"]
        #[inline(always)]
        pub const fn set_dtdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Data transfer mode selection (0: block data transfer, 1: stream or SDIO multibyte data transfer)"]
        #[must_use]
        #[inline(always)]
        pub const fn dtmode(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Data transfer mode selection (0: block data transfer, 1: stream or SDIO multibyte data transfer)"]
        #[inline(always)]
        pub const fn set_dtmode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "DMA enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn dmaen(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "DMA enable bit"]
        #[inline(always)]
        pub const fn set_dmaen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Data block size, as log2 of the block length in bytes (0 = 1 byte ... 14 = 16384 bytes, 15 reserved)"]
        #[must_use]
        #[inline(always)]
        pub const fn dblocksize(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Data block size, as log2 of the block length in bytes (0 = 1 byte ... 14 = 16384 bytes, 15 reserved)"]
        #[inline(always)]
        pub const fn set_dblocksize(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Read wait start"]
        #[must_use]
        #[inline(always)]
        pub const fn rwstart(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Read wait start"]
        #[inline(always)]
        pub const fn set_rwstart(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Read wait stop"]
        #[must_use]
        #[inline(always)]
        pub const fn rwstop(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Read wait stop"]
        #[inline(always)]
        pub const fn set_rwstop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Read wait mode"]
        #[must_use]
        #[inline(always)]
        pub const fn rwmod(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Read wait mode"]
        #[inline(always)]
        pub const fn set_rwmod(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "SD I/O enable functions"]
        #[must_use]
        #[inline(always)]
        pub const fn sdioen(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "SD I/O enable functions"]
        #[inline(always)]
        pub const fn set_sdioen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Dctrl {
        #[inline(always)]
        fn default() -> Dctrl {
            Dctrl(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dctrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dctrl")
                .field("dten", &self.dten())
                .field("dtdir", &self.dtdir())
                .field("dtmode", &self.dtmode())
                .field("dmaen", &self.dmaen())
                .field("dblocksize", &self.dblocksize())
                .field("rwstart", &self.rwstart())
                .field("rwstop", &self.rwstop())
                .field("rwmod", &self.rwmod())
                .field("sdioen", &self.sdioen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dctrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dctrl {{ dten: {=bool:?}, dtdir: {=bool:?}, dtmode: {=bool:?}, dmaen: {=bool:?}, dblocksize: {=u8:?}, rwstart: {=bool:?}, rwstop: {=bool:?}, rwmod: {=bool:?}, sdioen: {=bool:?} }}",
                self.dten(),
                self.dtdir(),
                self.dtmode(),
                self.dmaen(),
                self.dblocksize(),
                self.rwstart(),
                self.rwstop(),
                self.rwmod(),
                self.sdioen()
            )
        }
    }
    #[doc = "data length register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dlenr(pub u32);
    impl Dlenr {
        #[doc = "Data length value"]
        #[must_use]
        #[inline(always)]
        pub const fn datalength(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x01ff_ffff;
            val as u32
        }
        #[doc = "Data length value"]
        #[inline(always)]
        pub const fn set_datalength(&mut self, val: u32) {
            self.0 = (self.0 & !(0x01ff_ffff << 0usize)) | (((val as u32) & 0x01ff_ffff) << 0usize);
        }
    }
    impl Default for Dlenr {
        #[inline(always)]
        fn default() -> Dlenr {
            Dlenr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dlenr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dlenr").field("datalength", &self.datalength()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dlenr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dlenr {{ datalength: {=u32:?} }}", self.datalength())
        }
    }
    #[doc = "data timer register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dtimer(pub u32);
    impl Dtimer {
        #[doc = "Data timeout period"]
        #[must_use]
        #[inline(always)]
        pub const fn datatime(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Data timeout period"]
        #[inline(always)]
        pub const fn set_datatime(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Dtimer {
        #[inline(always)]
        fn default() -> Dtimer {
            Dtimer(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dtimer {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dtimer").field("datatime", &self.datatime()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dtimer {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dtimer {{ datatime: {=u32:?} }}", self.datatime())
        }
    }
    #[doc = "FIFO counter register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fifocnt(pub u32);
    impl Fifocnt {
        #[doc = "Remaining number of words to be written to or read from the FIFO"]
        #[must_use]
        #[inline(always)]
        pub const fn fifocount(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x00ff_ffff;
            val as u32
        }
        #[doc = "Remaining number of words to be written to or read from the FIFO"]
        #[inline(always)]
        pub const fn set_fifocount(&mut self, val: u32) {
            self.0 = (self.0 & !(0x00ff_ffff << 0usize)) | (((val as u32) & 0x00ff_ffff) << 0usize);
        }
    }
    impl Default for Fifocnt {
        #[inline(always)]
        fn default() -> Fifocnt {
            Fifocnt(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fifocnt {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fifocnt").field("fifocount", &self.fifocount()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fifocnt {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Fifocnt {{ fifocount: {=u32:?} }}", self.fifocount())
        }
    }
    #[doc = "data FIFO register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fifor(pub u32);
    impl Fifor {
        #[doc = "Receive and transmit FIFO data"]
        #[must_use]
        #[inline(always)]
        pub const fn fifodata(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Receive and transmit FIFO data"]
        #[inline(always)]
        pub const fn set_fifodata(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Fifor {
        #[inline(always)]
        fn default() -> Fifor {
            Fifor(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fifor {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fifor").field("fifodata", &self.fifodata()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fifor {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Fifor {{ fifodata: {=u32:?} }}", self.fifodata())
        }
    }
    #[doc = "interrupt clear register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Icr(pub u32);
    impl Icr {
        #[doc = "CCRCFAIL flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn ccrcfailc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CCRCFAIL flag clear bit"]
        #[inline(always)]
        pub const fn set_ccrcfailc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "DCRCFAIL flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn dcrcfailc(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "DCRCFAIL flag clear bit"]
        #[inline(always)]
        pub const fn set_dcrcfailc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "CTIMEOUT flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn ctimeoutc(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "CTIMEOUT flag clear bit"]
        #[inline(always)]
        pub const fn set_ctimeoutc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "DTIMEOUT flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn dtimeoutc(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "DTIMEOUT flag clear bit"]
        #[inline(always)]
        pub const fn set_dtimeoutc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "TXUNDERR flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn txunderrc(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "TXUNDERR flag clear bit"]
        #[inline(always)]
        pub const fn set_txunderrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "RXOVERR flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn rxoverrc(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "RXOVERR flag clear bit"]
        #[inline(always)]
        pub const fn set_rxoverrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "CMDREND flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn cmdrendc(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "CMDREND flag clear bit"]
        #[inline(always)]
        pub const fn set_cmdrendc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "CMDSENT flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn cmdsentc(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "CMDSENT flag clear bit"]
        #[inline(always)]
        pub const fn set_cmdsentc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "DATAEND flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn dataendc(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "DATAEND flag clear bit"]
        #[inline(always)]
        pub const fn set_dataendc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "STBITERR flag clear bit (not present on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[must_use]
        #[inline(always)]
        pub const fn stbiterrc(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "STBITERR flag clear bit (not present on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[inline(always)]
        pub const fn set_stbiterrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "DBCKEND flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn dbckendc(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "DBCKEND flag clear bit"]
        #[inline(always)]
        pub const fn set_dbckendc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "SDIOIT flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn sdioitc(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "SDIOIT flag clear bit"]
        #[inline(always)]
        pub const fn set_sdioitc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "CEATAEND flag clear bit (only on STM32F1/F2/L1/F401/F405/F407/F411/F415/F417/F427/F429/F437/F439; reserved on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[must_use]
        #[inline(always)]
        pub const fn ceataendc(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "CEATAEND flag clear bit (only on STM32F1/F2/L1/F401/F405/F407/F411/F415/F417/F427/F429/F437/F439; reserved on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[inline(always)]
        pub const fn set_ceataendc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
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
                .field("ccrcfailc", &self.ccrcfailc())
                .field("dcrcfailc", &self.dcrcfailc())
                .field("ctimeoutc", &self.ctimeoutc())
                .field("dtimeoutc", &self.dtimeoutc())
                .field("txunderrc", &self.txunderrc())
                .field("rxoverrc", &self.rxoverrc())
                .field("cmdrendc", &self.cmdrendc())
                .field("cmdsentc", &self.cmdsentc())
                .field("dataendc", &self.dataendc())
                .field("stbiterrc", &self.stbiterrc())
                .field("dbckendc", &self.dbckendc())
                .field("sdioitc", &self.sdioitc())
                .field("ceataendc", &self.ceataendc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Icr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Icr {{ ccrcfailc: {=bool:?}, dcrcfailc: {=bool:?}, ctimeoutc: {=bool:?}, dtimeoutc: {=bool:?}, txunderrc: {=bool:?}, rxoverrc: {=bool:?}, cmdrendc: {=bool:?}, cmdsentc: {=bool:?}, dataendc: {=bool:?}, stbiterrc: {=bool:?}, dbckendc: {=bool:?}, sdioitc: {=bool:?}, ceataendc: {=bool:?} }}",
                self.ccrcfailc(),
                self.dcrcfailc(),
                self.ctimeoutc(),
                self.dtimeoutc(),
                self.txunderrc(),
                self.rxoverrc(),
                self.cmdrendc(),
                self.cmdsentc(),
                self.dataendc(),
                self.stbiterrc(),
                self.dbckendc(),
                self.sdioitc(),
                self.ceataendc()
            )
        }
    }
    #[doc = "mask register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Maskr(pub u32);
    impl Maskr {
        #[doc = "Command CRC fail interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn ccrcfailie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Command CRC fail interrupt enable"]
        #[inline(always)]
        pub const fn set_ccrcfailie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Data CRC fail interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn dcrcfailie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Data CRC fail interrupt enable"]
        #[inline(always)]
        pub const fn set_dcrcfailie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Command timeout interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn ctimeoutie(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Command timeout interrupt enable"]
        #[inline(always)]
        pub const fn set_ctimeoutie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Data timeout interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn dtimeoutie(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Data timeout interrupt enable"]
        #[inline(always)]
        pub const fn set_dtimeoutie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Tx FIFO underrun error interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn txunderrie(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Tx FIFO underrun error interrupt enable"]
        #[inline(always)]
        pub const fn set_txunderrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Rx FIFO overrun error interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn rxoverrie(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Rx FIFO overrun error interrupt enable"]
        #[inline(always)]
        pub const fn set_rxoverrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Command response received interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn cmdrendie(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Command response received interrupt enable"]
        #[inline(always)]
        pub const fn set_cmdrendie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Command sent interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn cmdsentie(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Command sent interrupt enable"]
        #[inline(always)]
        pub const fn set_cmdsentie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Data end interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn dataendie(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Data end interrupt enable"]
        #[inline(always)]
        pub const fn set_dataendie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "STBITERR interrupt enable (not present on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[must_use]
        #[inline(always)]
        pub const fn stbiterre(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "STBITERR interrupt enable (not present on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[inline(always)]
        pub const fn set_stbiterre(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data block end interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn dbckendie(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data block end interrupt enable"]
        #[inline(always)]
        pub const fn set_dbckendie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Command acting interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn cmdactie(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Command acting interrupt enable"]
        #[inline(always)]
        pub const fn set_cmdactie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Data transmit acting interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn txactie(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Data transmit acting interrupt enable"]
        #[inline(always)]
        pub const fn set_txactie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Data receive acting interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn rxactie(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Data receive acting interrupt enable"]
        #[inline(always)]
        pub const fn set_rxactie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Tx FIFO half empty interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn txfifoheie(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Tx FIFO half empty interrupt enable"]
        #[inline(always)]
        pub const fn set_txfifoheie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Rx FIFO half full interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn rxfifohfie(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Rx FIFO half full interrupt enable"]
        #[inline(always)]
        pub const fn set_rxfifohfie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Tx FIFO full interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn txfifofie(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Tx FIFO full interrupt enable"]
        #[inline(always)]
        pub const fn set_txfifofie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Rx FIFO full interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn rxfifofie(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Rx FIFO full interrupt enable"]
        #[inline(always)]
        pub const fn set_rxfifofie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Tx FIFO empty interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn txfifoeie(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Tx FIFO empty interrupt enable"]
        #[inline(always)]
        pub const fn set_txfifoeie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Rx FIFO empty interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn rxfifoeie(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Rx FIFO empty interrupt enable"]
        #[inline(always)]
        pub const fn set_rxfifoeie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Data available in Tx FIFO interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn txdavlie(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Data available in Tx FIFO interrupt enable"]
        #[inline(always)]
        pub const fn set_txdavlie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Data available in Rx FIFO interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn rxdavlie(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Data available in Rx FIFO interrupt enable"]
        #[inline(always)]
        pub const fn set_rxdavlie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "SDIO mode interrupt received interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn sdioitie(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "SDIO mode interrupt received interrupt enable"]
        #[inline(always)]
        pub const fn set_sdioitie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "CE-ATA command completion signal received interrupt enable (only on STM32F1/F2/L1/F401/F405/F407/F411/F415/F417/F427/F429/F437/F439; reserved on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[must_use]
        #[inline(always)]
        pub const fn ceataendie(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "CE-ATA command completion signal received interrupt enable (only on STM32F1/F2/L1/F401/F405/F407/F411/F415/F417/F427/F429/F437/F439; reserved on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[inline(always)]
        pub const fn set_ceataendie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
    }
    impl Default for Maskr {
        #[inline(always)]
        fn default() -> Maskr {
            Maskr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Maskr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Maskr")
                .field("ccrcfailie", &self.ccrcfailie())
                .field("dcrcfailie", &self.dcrcfailie())
                .field("ctimeoutie", &self.ctimeoutie())
                .field("dtimeoutie", &self.dtimeoutie())
                .field("txunderrie", &self.txunderrie())
                .field("rxoverrie", &self.rxoverrie())
                .field("cmdrendie", &self.cmdrendie())
                .field("cmdsentie", &self.cmdsentie())
                .field("dataendie", &self.dataendie())
                .field("stbiterre", &self.stbiterre())
                .field("dbckendie", &self.dbckendie())
                .field("cmdactie", &self.cmdactie())
                .field("txactie", &self.txactie())
                .field("rxactie", &self.rxactie())
                .field("txfifoheie", &self.txfifoheie())
                .field("rxfifohfie", &self.rxfifohfie())
                .field("txfifofie", &self.txfifofie())
                .field("rxfifofie", &self.rxfifofie())
                .field("txfifoeie", &self.txfifoeie())
                .field("rxfifoeie", &self.rxfifoeie())
                .field("txdavlie", &self.txdavlie())
                .field("rxdavlie", &self.rxdavlie())
                .field("sdioitie", &self.sdioitie())
                .field("ceataendie", &self.ceataendie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Maskr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Maskr {{ ccrcfailie: {=bool:?}, dcrcfailie: {=bool:?}, ctimeoutie: {=bool:?}, dtimeoutie: {=bool:?}, txunderrie: {=bool:?}, rxoverrie: {=bool:?}, cmdrendie: {=bool:?}, cmdsentie: {=bool:?}, dataendie: {=bool:?}, stbiterre: {=bool:?}, dbckendie: {=bool:?}, cmdactie: {=bool:?}, txactie: {=bool:?}, rxactie: {=bool:?}, txfifoheie: {=bool:?}, rxfifohfie: {=bool:?}, txfifofie: {=bool:?}, rxfifofie: {=bool:?}, txfifoeie: {=bool:?}, rxfifoeie: {=bool:?}, txdavlie: {=bool:?}, rxdavlie: {=bool:?}, sdioitie: {=bool:?}, ceataendie: {=bool:?} }}",
                self.ccrcfailie(),
                self.dcrcfailie(),
                self.ctimeoutie(),
                self.dtimeoutie(),
                self.txunderrie(),
                self.rxoverrie(),
                self.cmdrendie(),
                self.cmdsentie(),
                self.dataendie(),
                self.stbiterre(),
                self.dbckendie(),
                self.cmdactie(),
                self.txactie(),
                self.rxactie(),
                self.txfifoheie(),
                self.rxfifohfie(),
                self.txfifofie(),
                self.rxfifofie(),
                self.txfifoeie(),
                self.rxfifoeie(),
                self.txdavlie(),
                self.rxdavlie(),
                self.sdioitie(),
                self.ceataendie()
            )
        }
    }
    #[doc = "power control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Power(pub u32);
    impl Power {
        #[doc = "Power supply control bits"]
        #[must_use]
        #[inline(always)]
        pub const fn pwrctrl(&self) -> super::vals::Pwrctrl {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Pwrctrl::from_bits(val as u8)
        }
        #[doc = "Power supply control bits"]
        #[inline(always)]
        pub const fn set_pwrctrl(&mut self, val: super::vals::Pwrctrl) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
    }
    impl Default for Power {
        #[inline(always)]
        fn default() -> Power {
            Power(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Power {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Power").field("pwrctrl", &self.pwrctrl()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Power {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Power {{ pwrctrl: {:?} }}", self.pwrctrl())
        }
    }
    #[doc = "response 1..4 register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ResPxR(pub u32);
    impl ResPxR {
        #[doc = "Card status (part of the received response)"]
        #[must_use]
        #[inline(always)]
        pub const fn cardstatus(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Card status (part of the received response)"]
        #[inline(always)]
        pub const fn set_cardstatus(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for ResPxR {
        #[inline(always)]
        fn default() -> ResPxR {
            ResPxR(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for ResPxR {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("ResPxR")
                .field("cardstatus", &self.cardstatus())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ResPxR {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "ResPxR {{ cardstatus: {=u32:?} }}", self.cardstatus())
        }
    }
    #[doc = "command response register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Respcmdr(pub u32);
    impl Respcmdr {
        #[doc = "Response command index"]
        #[must_use]
        #[inline(always)]
        pub const fn respcmd(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "Response command index"]
        #[inline(always)]
        pub const fn set_respcmd(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
    }
    impl Default for Respcmdr {
        #[inline(always)]
        fn default() -> Respcmdr {
            Respcmdr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Respcmdr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Respcmdr").field("respcmd", &self.respcmd()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Respcmdr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Respcmdr {{ respcmd: {=u8:?} }}", self.respcmd())
        }
    }
    #[doc = "status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Star(pub u32);
    impl Star {
        #[doc = "Command response received (CRC check failed)"]
        #[must_use]
        #[inline(always)]
        pub const fn ccrcfail(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Command response received (CRC check failed)"]
        #[inline(always)]
        pub const fn set_ccrcfail(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Data block sent/received (CRC check failed)"]
        #[must_use]
        #[inline(always)]
        pub const fn dcrcfail(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Data block sent/received (CRC check failed)"]
        #[inline(always)]
        pub const fn set_dcrcfail(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Command response timeout"]
        #[must_use]
        #[inline(always)]
        pub const fn ctimeout(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Command response timeout"]
        #[inline(always)]
        pub const fn set_ctimeout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Data timeout"]
        #[must_use]
        #[inline(always)]
        pub const fn dtimeout(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Data timeout"]
        #[inline(always)]
        pub const fn set_dtimeout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Transmit FIFO underrun error"]
        #[must_use]
        #[inline(always)]
        pub const fn txunderr(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit FIFO underrun error"]
        #[inline(always)]
        pub const fn set_txunderr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Received FIFO overrun error"]
        #[must_use]
        #[inline(always)]
        pub const fn rxoverr(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Received FIFO overrun error"]
        #[inline(always)]
        pub const fn set_rxoverr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Command response received (CRC check passed)"]
        #[must_use]
        #[inline(always)]
        pub const fn cmdrend(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Command response received (CRC check passed)"]
        #[inline(always)]
        pub const fn set_cmdrend(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Command sent (no response required)"]
        #[must_use]
        #[inline(always)]
        pub const fn cmdsent(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Command sent (no response required)"]
        #[inline(always)]
        pub const fn set_cmdsent(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Data end (data counter, SDIDCOUNT, is zero)"]
        #[must_use]
        #[inline(always)]
        pub const fn dataend(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Data end (data counter, SDIDCOUNT, is zero)"]
        #[inline(always)]
        pub const fn set_dataend(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Start bit not detected on all data signals in wide bus mode (not present on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[must_use]
        #[inline(always)]
        pub const fn stbiterr(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Start bit not detected on all data signals in wide bus mode (not present on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[inline(always)]
        pub const fn set_stbiterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data block sent/received (CRC check passed)"]
        #[must_use]
        #[inline(always)]
        pub const fn dbckend(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data block sent/received (CRC check passed)"]
        #[inline(always)]
        pub const fn set_dbckend(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Command transfer in progress"]
        #[must_use]
        #[inline(always)]
        pub const fn cmdact(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Command transfer in progress"]
        #[inline(always)]
        pub const fn set_cmdact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Data transmit in progress"]
        #[must_use]
        #[inline(always)]
        pub const fn txact(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Data transmit in progress"]
        #[inline(always)]
        pub const fn set_txact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Data receive in progress"]
        #[must_use]
        #[inline(always)]
        pub const fn rxact(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Data receive in progress"]
        #[inline(always)]
        pub const fn set_rxact(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Transmit FIFO half empty: at least 8 words can be written into the FIFO"]
        #[must_use]
        #[inline(always)]
        pub const fn txfifohe(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit FIFO half empty: at least 8 words can be written into the FIFO"]
        #[inline(always)]
        pub const fn set_txfifohe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Receive FIFO half full: there are at least 8 words in the FIFO"]
        #[must_use]
        #[inline(always)]
        pub const fn rxfifohf(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Receive FIFO half full: there are at least 8 words in the FIFO"]
        #[inline(always)]
        pub const fn set_rxfifohf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Transmit FIFO full"]
        #[must_use]
        #[inline(always)]
        pub const fn txfifof(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit FIFO full"]
        #[inline(always)]
        pub const fn set_txfifof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Receive FIFO full"]
        #[must_use]
        #[inline(always)]
        pub const fn rxfifof(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Receive FIFO full"]
        #[inline(always)]
        pub const fn set_rxfifof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Transmit FIFO empty"]
        #[must_use]
        #[inline(always)]
        pub const fn txfifoe(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit FIFO empty"]
        #[inline(always)]
        pub const fn set_txfifoe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Receive FIFO empty"]
        #[must_use]
        #[inline(always)]
        pub const fn rxfifoe(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Receive FIFO empty"]
        #[inline(always)]
        pub const fn set_rxfifoe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Data available in transmit FIFO"]
        #[must_use]
        #[inline(always)]
        pub const fn txdavl(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Data available in transmit FIFO"]
        #[inline(always)]
        pub const fn set_txdavl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Data available in receive FIFO"]
        #[must_use]
        #[inline(always)]
        pub const fn rxdavl(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Data available in receive FIFO"]
        #[inline(always)]
        pub const fn set_rxdavl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "SDIO interrupt received"]
        #[must_use]
        #[inline(always)]
        pub const fn sdioit(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "SDIO interrupt received"]
        #[inline(always)]
        pub const fn set_sdioit(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "CE-ATA command completion signal received for CMD61 (only on STM32F1/F2/L1/F401/F405/F407/F411/F415/F417/F427/F429/F437/F439; reserved on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[must_use]
        #[inline(always)]
        pub const fn ceataend(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "CE-ATA command completion signal received for CMD61 (only on STM32F1/F2/L1/F401/F405/F407/F411/F415/F417/F427/F429/F437/F439; reserved on STM32F412/F413/F446/F469/F479/F7/L4)"]
        #[inline(always)]
        pub const fn set_ceataend(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
    }
    impl Default for Star {
        #[inline(always)]
        fn default() -> Star {
            Star(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Star {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Star")
                .field("ccrcfail", &self.ccrcfail())
                .field("dcrcfail", &self.dcrcfail())
                .field("ctimeout", &self.ctimeout())
                .field("dtimeout", &self.dtimeout())
                .field("txunderr", &self.txunderr())
                .field("rxoverr", &self.rxoverr())
                .field("cmdrend", &self.cmdrend())
                .field("cmdsent", &self.cmdsent())
                .field("dataend", &self.dataend())
                .field("stbiterr", &self.stbiterr())
                .field("dbckend", &self.dbckend())
                .field("cmdact", &self.cmdact())
                .field("txact", &self.txact())
                .field("rxact", &self.rxact())
                .field("txfifohe", &self.txfifohe())
                .field("rxfifohf", &self.rxfifohf())
                .field("txfifof", &self.txfifof())
                .field("rxfifof", &self.rxfifof())
                .field("txfifoe", &self.txfifoe())
                .field("rxfifoe", &self.rxfifoe())
                .field("txdavl", &self.txdavl())
                .field("rxdavl", &self.rxdavl())
                .field("sdioit", &self.sdioit())
                .field("ceataend", &self.ceataend())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Star {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Star {{ ccrcfail: {=bool:?}, dcrcfail: {=bool:?}, ctimeout: {=bool:?}, dtimeout: {=bool:?}, txunderr: {=bool:?}, rxoverr: {=bool:?}, cmdrend: {=bool:?}, cmdsent: {=bool:?}, dataend: {=bool:?}, stbiterr: {=bool:?}, dbckend: {=bool:?}, cmdact: {=bool:?}, txact: {=bool:?}, rxact: {=bool:?}, txfifohe: {=bool:?}, rxfifohf: {=bool:?}, txfifof: {=bool:?}, rxfifof: {=bool:?}, txfifoe: {=bool:?}, rxfifoe: {=bool:?}, txdavl: {=bool:?}, rxdavl: {=bool:?}, sdioit: {=bool:?}, ceataend: {=bool:?} }}",
                self.ccrcfail(),
                self.dcrcfail(),
                self.ctimeout(),
                self.dtimeout(),
                self.txunderr(),
                self.rxoverr(),
                self.cmdrend(),
                self.cmdsent(),
                self.dataend(),
                self.stbiterr(),
                self.dbckend(),
                self.cmdact(),
                self.txact(),
                self.rxact(),
                self.txfifohe(),
                self.rxfifohf(),
                self.txfifof(),
                self.rxfifof(),
                self.txfifoe(),
                self.rxfifoe(),
                self.txdavl(),
                self.rxdavl(),
                self.sdioit(),
                self.ceataend()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pwrctrl {
        #[doc = "Power-off, the clock to card is stopped"]
        PowerOff = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        #[doc = "Power-on, the card is clocked"]
        PowerOn = 0x03,
    }
    impl Pwrctrl {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pwrctrl {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pwrctrl {
        #[inline(always)]
        fn from(val: u8) -> Pwrctrl {
            Pwrctrl::from_bits(val)
        }
    }
    impl From<Pwrctrl> for u8 {
        #[inline(always)]
        fn from(val: Pwrctrl) -> u8 {
            Pwrctrl::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Waitresp {
        #[doc = "No response, expect CMDSENT flag"]
        NoResponse = 0x0,
        #[doc = "Short response, expect CMDREND or CCRCFAIL flag"]
        ShortResponse = 0x01,
        _RESERVED_2 = 0x02,
        #[doc = "Long response, expect CMDREND or CCRCFAIL flag"]
        LongResponse = 0x03,
    }
    impl Waitresp {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Waitresp {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Waitresp {
        #[inline(always)]
        fn from(val: u8) -> Waitresp {
            Waitresp::from_bits(val)
        }
    }
    impl From<Waitresp> for u8 {
        #[inline(always)]
        fn from(val: Waitresp) -> u8 {
            Waitresp::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Widbus {
        #[doc = "Default bus mode, D0 used"]
        BusWidth1 = 0x0,
        #[doc = "4-wide bus mode, D\\[3:0\\]
used"]
        BusWidth4 = 0x01,
        #[doc = "8-wide bus mode, D\\[7:0\\]
used"]
        BusWidth8 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Widbus {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Widbus {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Widbus {
        #[inline(always)]
        fn from(val: u8) -> Widbus {
            Widbus::from_bits(val)
        }
    }
    impl From<Widbus> for u8 {
        #[inline(always)]
        fn from(val: Widbus) -> u8 {
            Widbus::to_bits(val)
        }
    }
}
