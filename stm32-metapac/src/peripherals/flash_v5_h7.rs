#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Per-bank registers."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Bank {
    ptr: *mut u8,
}
unsafe impl Send for Bank {}
unsafe impl Sync for Bank {}
impl Bank {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "FLASH key register for bank 1"]
    #[inline(always)]
    pub const fn keyr(self) -> crate::common::Reg<u32, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "FLASH control register for bank 1"]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "FLASH status register for bank 1"]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "FLASH clear control register for bank 1"]
    #[inline(always)]
    pub const fn ccr(self) -> crate::common::Reg<regs::Ccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "FLASH protection address for bank 1"]
    #[inline(always)]
    pub const fn prar_cur(self) -> crate::common::Reg<regs::Prar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "FLASH protection address for bank 1"]
    #[inline(always)]
    pub const fn prar_prg(self) -> crate::common::Reg<regs::Prar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "FLASH secure address for bank 1"]
    #[inline(always)]
    pub const fn scar_cur(self) -> crate::common::Reg<regs::Scar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "FLASH secure address for bank 1"]
    #[inline(always)]
    pub const fn scar_prg(self) -> crate::common::Reg<regs::Scar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "FLASH write sector protection for bank 1"]
    #[inline(always)]
    pub const fn wpsn_cur(self) -> crate::common::Reg<regs::Wpsn, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "FLASH write sector protection for bank 1"]
    #[inline(always)]
    pub const fn wpsn_prg(self) -> crate::common::Reg<regs::Wpsn, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "FLASH CRC control register for bank 1"]
    #[inline(always)]
    pub const fn crccr(self) -> crate::common::Reg<regs::Crccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "FLASH CRC start address register for bank 1"]
    #[inline(always)]
    pub const fn crcsaddr(self) -> crate::common::Reg<regs::Crcsaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "FLASH CRC end address register for bank 1"]
    #[inline(always)]
    pub const fn crceaddr(self) -> crate::common::Reg<regs::Crceaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "FLASH ECC fail address for bank 1"]
    #[inline(always)]
    pub const fn far(self) -> crate::common::Reg<regs::Far, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
}
#[doc = "Flash"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Flash {
    ptr: *mut u8,
}
unsafe impl Send for Flash {}
unsafe impl Sync for Flash {}
impl Flash {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Access control register"]
    #[inline(always)]
    pub const fn acr(self) -> crate::common::Reg<regs::Acr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Per-bank registers (bank 1, bank 2). Bank 2 is not present on STM32H72x/H73x (RM0468)."]
    #[inline(always)]
    pub const fn bank(self, n: usize) -> Bank {
        assert!(n < 2usize);
        unsafe { Bank::from_ptr(self.ptr.wrapping_add(0x04usize + n * 256usize) as _) }
    }
    #[doc = "FLASH option key register"]
    #[inline(always)]
    pub const fn optkeyr(self) -> crate::common::Reg<u32, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "FLASH option control register"]
    #[inline(always)]
    pub const fn optcr(self) -> crate::common::Reg<regs::Optcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "FLASH option status register"]
    #[inline(always)]
    pub const fn optsr_cur(self) -> crate::common::Reg<regs::OptsrCur, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "FLASH option status register"]
    #[inline(always)]
    pub const fn optsr_prg(self) -> crate::common::Reg<regs::OptsrPrg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "FLASH option clear control register"]
    #[inline(always)]
    pub const fn optccr(self) -> crate::common::Reg<regs::Optccr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "FLASH register with boot address"]
    #[inline(always)]
    pub const fn boot_cur(self) -> crate::common::Reg<regs::Boot, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "FLASH register with boot address"]
    #[inline(always)]
    pub const fn boot_prg(self) -> crate::common::Reg<regs::Boot, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "FLASH register with boot address. Cortex-M4 boot addresses, only on dual-core devices (RM0399)."]
    #[inline(always)]
    pub const fn boot4_cur(self) -> crate::common::Reg<regs::Boot, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "FLASH register with boot address. Cortex-M4 boot addresses, only on dual-core devices (RM0399)."]
    #[inline(always)]
    pub const fn boot4_prg(self) -> crate::common::Reg<regs::Boot, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "FLASH CRC data register"]
    #[inline(always)]
    pub const fn crcdatar(self) -> crate::common::Reg<regs::Crcdatar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "FLASH option status register 2. Only on STM32H72x/H73x (RM0468)."]
    #[inline(always)]
    pub const fn optsr2_cur(self) -> crate::common::Reg<regs::Optsr2, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "FLASH option status register 2. Only on STM32H72x/H73x (RM0468)."]
    #[inline(always)]
    pub const fn optsr2_prg(self) -> crate::common::Reg<regs::Optsr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x74usize) as _) }
    }
}
pub mod regs {
    #[doc = "Access control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Acr(pub u32);
    impl Acr {
        #[doc = "Read latency"]
        #[must_use]
        #[inline(always)]
        pub const fn latency(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Read latency"]
        #[inline(always)]
        pub const fn set_latency(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Flash signal delay"]
        #[must_use]
        #[inline(always)]
        pub const fn wrhighfreq(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x03;
            val as u8
        }
        #[doc = "Flash signal delay"]
        #[inline(always)]
        pub const fn set_wrhighfreq(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val as u32) & 0x03) << 4usize);
        }
    }
    impl Default for Acr {
        #[inline(always)]
        fn default() -> Acr {
            Acr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Acr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Acr")
                .field("latency", &self.latency())
                .field("wrhighfreq", &self.wrhighfreq())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Acr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Acr {{ latency: {=u8:?}, wrhighfreq: {=u8:?} }}",
                self.latency(),
                self.wrhighfreq()
            )
        }
    }
    #[doc = "FLASH boot address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Boot(pub u32);
    impl Boot {
        #[doc = "Boot address 0"]
        #[must_use]
        #[inline(always)]
        pub const fn boot_add0(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Boot address 0"]
        #[inline(always)]
        pub const fn set_boot_add0(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Boot address 1"]
        #[must_use]
        #[inline(always)]
        pub const fn boot_add1(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Boot address 1"]
        #[inline(always)]
        pub const fn set_boot_add1(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Boot {
        #[inline(always)]
        fn default() -> Boot {
            Boot(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Boot {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Boot")
                .field("boot_add0", &self.boot_add0())
                .field("boot_add1", &self.boot_add1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Boot {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Boot {{ boot_add0: {=u16:?}, boot_add1: {=u16:?} }}",
                self.boot_add0(),
                self.boot_add1()
            )
        }
    }
    #[doc = "FLASH clear control register for bank 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ccr(pub u32);
    impl Ccr {
        #[doc = "Bank 1 EOP1 flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clr_eop(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 EOP1 flag clear bit"]
        #[inline(always)]
        pub const fn set_clr_eop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Bank 1 WRPERR1 flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clr_wrperr(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 WRPERR1 flag clear bit"]
        #[inline(always)]
        pub const fn set_clr_wrperr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Bank 1 PGSERR1 flag clear bi"]
        #[must_use]
        #[inline(always)]
        pub const fn clr_pgserr(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 PGSERR1 flag clear bi"]
        #[inline(always)]
        pub const fn set_clr_pgserr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Bank 1 STRBERR1 flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clr_strberr(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 STRBERR1 flag clear bit"]
        #[inline(always)]
        pub const fn set_clr_strberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Bank 1 INCERR1 flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clr_incerr(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 INCERR1 flag clear bit"]
        #[inline(always)]
        pub const fn set_clr_incerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Bank 1 OPERR1 flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clr_operr(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 OPERR1 flag clear bit"]
        #[inline(always)]
        pub const fn set_clr_operr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Bank 1 RDPERR1 flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clr_rdperr(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 RDPERR1 flag clear bit"]
        #[inline(always)]
        pub const fn set_clr_rdperr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Bank 1 RDSERR1 flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clr_rdserr(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 RDSERR1 flag clear bit"]
        #[inline(always)]
        pub const fn set_clr_rdserr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Bank 1 SNECCERR1 flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clr_sneccerr(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 SNECCERR1 flag clear bit"]
        #[inline(always)]
        pub const fn set_clr_sneccerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Bank 1 DBECCERR1 flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clr_dbeccerr(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 DBECCERR1 flag clear bit"]
        #[inline(always)]
        pub const fn set_clr_dbeccerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Bank 1 CRCEND1 flag clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clr_crcend(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 CRCEND1 flag clear bit"]
        #[inline(always)]
        pub const fn set_clr_crcend(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Bank 1 CRC read error clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clr_crcrderr(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 CRC read error clear bit"]
        #[inline(always)]
        pub const fn set_clr_crcrderr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
    }
    impl Default for Ccr {
        #[inline(always)]
        fn default() -> Ccr {
            Ccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ccr")
                .field("clr_eop", &self.clr_eop())
                .field("clr_wrperr", &self.clr_wrperr())
                .field("clr_pgserr", &self.clr_pgserr())
                .field("clr_strberr", &self.clr_strberr())
                .field("clr_incerr", &self.clr_incerr())
                .field("clr_operr", &self.clr_operr())
                .field("clr_rdperr", &self.clr_rdperr())
                .field("clr_rdserr", &self.clr_rdserr())
                .field("clr_sneccerr", &self.clr_sneccerr())
                .field("clr_dbeccerr", &self.clr_dbeccerr())
                .field("clr_crcend", &self.clr_crcend())
                .field("clr_crcrderr", &self.clr_crcrderr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ccr {{ clr_eop: {=bool:?}, clr_wrperr: {=bool:?}, clr_pgserr: {=bool:?}, clr_strberr: {=bool:?}, clr_incerr: {=bool:?}, clr_operr: {=bool:?}, clr_rdperr: {=bool:?}, clr_rdserr: {=bool:?}, clr_sneccerr: {=bool:?}, clr_dbeccerr: {=bool:?}, clr_crcend: {=bool:?}, clr_crcrderr: {=bool:?} }}",
                self.clr_eop(),
                self.clr_wrperr(),
                self.clr_pgserr(),
                self.clr_strberr(),
                self.clr_incerr(),
                self.clr_operr(),
                self.clr_rdperr(),
                self.clr_rdserr(),
                self.clr_sneccerr(),
                self.clr_dbeccerr(),
                self.clr_crcend(),
                self.clr_crcrderr()
            )
        }
    }
    #[doc = "FLASH control register for bank 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Bank 1 configuration lock bit"]
        #[must_use]
        #[inline(always)]
        pub const fn lock(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 configuration lock bit"]
        #[inline(always)]
        pub const fn set_lock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Bank 1 program enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn pg(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 program enable bit"]
        #[inline(always)]
        pub const fn set_pg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Bank 1 sector erase request"]
        #[must_use]
        #[inline(always)]
        pub const fn per(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 sector erase request"]
        #[inline(always)]
        pub const fn set_per(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Bank 1 erase request"]
        #[must_use]
        #[inline(always)]
        pub const fn ber(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 erase request"]
        #[inline(always)]
        pub const fn set_ber(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Program and erase parallelism size."]
        #[must_use]
        #[inline(always)]
        pub const fn psize(&self) -> super::vals::Psize {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Psize::from_bits(val as u8)
        }
        #[doc = "Program and erase parallelism size."]
        #[inline(always)]
        pub const fn set_psize(&mut self, val: super::vals::Psize) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "Bank 1 write forcing control bit"]
        #[must_use]
        #[inline(always)]
        pub const fn fw(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 write forcing control bit"]
        #[inline(always)]
        pub const fn set_fw(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Bank 1 bank or sector erase start control bit"]
        #[must_use]
        #[inline(always)]
        pub const fn strt(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 bank or sector erase start control bit"]
        #[inline(always)]
        pub const fn set_strt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Bank 1 sector erase selection number"]
        #[must_use]
        #[inline(always)]
        pub const fn pnb(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x07;
            val as u8
        }
        #[doc = "Bank 1 sector erase selection number"]
        #[inline(always)]
        pub const fn set_pnb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val as u32) & 0x07) << 8usize);
        }
        #[doc = "Special sector selection (1: non-user, special sectors selected). Only in the bank 2 register (FLASH_CR2), reserved in FLASH_CR1. Not on RM0468 devices."]
        #[must_use]
        #[inline(always)]
        pub const fn spss(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Special sector selection (1: non-user, special sectors selected). Only in the bank 2 register (FLASH_CR2), reserved in FLASH_CR1. Not on RM0468 devices."]
        #[inline(always)]
        pub const fn set_spss(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Bank 1 CRC control bit"]
        #[must_use]
        #[inline(always)]
        pub const fn crc_en(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 CRC control bit"]
        #[inline(always)]
        pub const fn set_crc_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Bank 1 end-of-program interrupt control bit"]
        #[must_use]
        #[inline(always)]
        pub const fn eopie(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 end-of-program interrupt control bit"]
        #[inline(always)]
        pub const fn set_eopie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Bank 1 write protection error interrupt enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn wrperrie(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 write protection error interrupt enable bit"]
        #[inline(always)]
        pub const fn set_wrperrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Bank 1 programming sequence error interrupt enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn pgserrie(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 programming sequence error interrupt enable bit"]
        #[inline(always)]
        pub const fn set_pgserrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Bank 1 strobe error interrupt enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn strberrie(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 strobe error interrupt enable bit"]
        #[inline(always)]
        pub const fn set_strberrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Bank 1 inconsistency error interrupt enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn incerrie(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 inconsistency error interrupt enable bit"]
        #[inline(always)]
        pub const fn set_incerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Bank 1 write/erase error interrupt enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn operrie(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 write/erase error interrupt enable bit"]
        #[inline(always)]
        pub const fn set_operrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Bank 1 read protection error interrupt enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn rdperrie(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 read protection error interrupt enable bit"]
        #[inline(always)]
        pub const fn set_rdperrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Bank 1 secure error interrupt enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn rdserrie(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 secure error interrupt enable bit"]
        #[inline(always)]
        pub const fn set_rdserrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Bank 1 ECC single correction error interrupt enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn sneccerrie(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 ECC single correction error interrupt enable bit"]
        #[inline(always)]
        pub const fn set_sneccerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Bank 1 ECC double detection error interrupt enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn dbeccerrie(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 ECC double detection error interrupt enable bit"]
        #[inline(always)]
        pub const fn set_dbeccerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Bank 1 end of CRC calculation interrupt enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn crcendie(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 end of CRC calculation interrupt enable bit"]
        #[inline(always)]
        pub const fn set_crcendie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Bank 1 CRC read error interrupt enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn crcrderrie(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 CRC read error interrupt enable bit"]
        #[inline(always)]
        pub const fn set_crcrderrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("lock", &self.lock())
                .field("pg", &self.pg())
                .field("per", &self.per())
                .field("ber", &self.ber())
                .field("psize", &self.psize())
                .field("fw", &self.fw())
                .field("strt", &self.strt())
                .field("pnb", &self.pnb())
                .field("spss", &self.spss())
                .field("crc_en", &self.crc_en())
                .field("eopie", &self.eopie())
                .field("wrperrie", &self.wrperrie())
                .field("pgserrie", &self.pgserrie())
                .field("strberrie", &self.strberrie())
                .field("incerrie", &self.incerrie())
                .field("operrie", &self.operrie())
                .field("rdperrie", &self.rdperrie())
                .field("rdserrie", &self.rdserrie())
                .field("sneccerrie", &self.sneccerrie())
                .field("dbeccerrie", &self.dbeccerrie())
                .field("crcendie", &self.crcendie())
                .field("crcrderrie", &self.crcrderrie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ lock: {=bool:?}, pg: {=bool:?}, per: {=bool:?}, ber: {=bool:?}, psize: {:?}, fw: {=bool:?}, strt: {=bool:?}, pnb: {=u8:?}, spss: {=bool:?}, crc_en: {=bool:?}, eopie: {=bool:?}, wrperrie: {=bool:?}, pgserrie: {=bool:?}, strberrie: {=bool:?}, incerrie: {=bool:?}, operrie: {=bool:?}, rdperrie: {=bool:?}, rdserrie: {=bool:?}, sneccerrie: {=bool:?}, dbeccerrie: {=bool:?}, crcendie: {=bool:?}, crcrderrie: {=bool:?} }}",
                self.lock(),
                self.pg(),
                self.per(),
                self.ber(),
                self.psize(),
                self.fw(),
                self.strt(),
                self.pnb(),
                self.spss(),
                self.crc_en(),
                self.eopie(),
                self.wrperrie(),
                self.pgserrie(),
                self.strberrie(),
                self.incerrie(),
                self.operrie(),
                self.rdperrie(),
                self.rdserrie(),
                self.sneccerrie(),
                self.dbeccerrie(),
                self.crcendie(),
                self.crcrderrie()
            )
        }
    }
    #[doc = "FLASH CRC control register for bank 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Crccr(pub u32);
    impl Crccr {
        #[doc = "Bank 1 CRC sector number"]
        #[must_use]
        #[inline(always)]
        pub const fn crc_sect(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Bank 1 CRC sector number"]
        #[inline(always)]
        pub const fn set_crc_sect(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
        #[doc = "Bank 1 CRC sector mode select bit"]
        #[must_use]
        #[inline(always)]
        pub const fn crc_by_sect(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 CRC sector mode select bit"]
        #[inline(always)]
        pub const fn set_crc_by_sect(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Bank 1 CRC sector select bit"]
        #[must_use]
        #[inline(always)]
        pub const fn add_sect(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 CRC sector select bit"]
        #[inline(always)]
        pub const fn set_add_sect(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Bank 1 CRC sector list clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clean_sect(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 CRC sector list clear bit"]
        #[inline(always)]
        pub const fn set_clean_sect(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Bank 1 CRC start bit"]
        #[must_use]
        #[inline(always)]
        pub const fn start_crc(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 CRC start bit"]
        #[inline(always)]
        pub const fn set_start_crc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Bank 1 CRC clear bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clean_crc(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 CRC clear bit"]
        #[inline(always)]
        pub const fn set_clean_crc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Bank 1 CRC burst size"]
        #[must_use]
        #[inline(always)]
        pub const fn crc_burst(&self) -> super::vals::CrcBurst {
            let val = (self.0 >> 20usize) & 0x03;
            super::vals::CrcBurst::from_bits(val as u8)
        }
        #[doc = "Bank 1 CRC burst size"]
        #[inline(always)]
        pub const fn set_crc_burst(&mut self, val: super::vals::CrcBurst) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val.to_bits() as u32) & 0x03) << 20usize);
        }
        #[doc = "Bank 1 CRC select bit"]
        #[must_use]
        #[inline(always)]
        pub const fn all_bank(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 CRC select bit"]
        #[inline(always)]
        pub const fn set_all_bank(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
    }
    impl Default for Crccr {
        #[inline(always)]
        fn default() -> Crccr {
            Crccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Crccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Crccr")
                .field("crc_sect", &self.crc_sect())
                .field("crc_by_sect", &self.crc_by_sect())
                .field("add_sect", &self.add_sect())
                .field("clean_sect", &self.clean_sect())
                .field("start_crc", &self.start_crc())
                .field("clean_crc", &self.clean_crc())
                .field("crc_burst", &self.crc_burst())
                .field("all_bank", &self.all_bank())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Crccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Crccr {{ crc_sect: {=u8:?}, crc_by_sect: {=bool:?}, add_sect: {=bool:?}, clean_sect: {=bool:?}, start_crc: {=bool:?}, clean_crc: {=bool:?}, crc_burst: {:?}, all_bank: {=bool:?} }}",
                self.crc_sect(),
                self.crc_by_sect(),
                self.add_sect(),
                self.clean_sect(),
                self.start_crc(),
                self.clean_crc(),
                self.crc_burst(),
                self.all_bank()
            )
        }
    }
    #[doc = "FLASH CRC data register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Crcdatar(pub u32);
    impl Crcdatar {
        #[doc = "CRC result"]
        #[must_use]
        #[inline(always)]
        pub const fn crc_data(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "CRC result"]
        #[inline(always)]
        pub const fn set_crc_data(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Crcdatar {
        #[inline(always)]
        fn default() -> Crcdatar {
            Crcdatar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Crcdatar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Crcdatar").field("crc_data", &self.crc_data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Crcdatar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Crcdatar {{ crc_data: {=u32:?} }}", self.crc_data())
        }
    }
    #[doc = "FLASH CRC end address register for bank 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Crceaddr(pub u32);
    impl Crceaddr {
        #[doc = "CRC end address (bits 19:2 of the byte offset in the bank)."]
        #[must_use]
        #[inline(always)]
        pub const fn crc_end_addr(&self) -> u32 {
            let val = (self.0 >> 2usize) & 0x0003_ffff;
            val as u32
        }
        #[doc = "CRC end address (bits 19:2 of the byte offset in the bank)."]
        #[inline(always)]
        pub const fn set_crc_end_addr(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0003_ffff << 2usize)) | (((val as u32) & 0x0003_ffff) << 2usize);
        }
    }
    impl Default for Crceaddr {
        #[inline(always)]
        fn default() -> Crceaddr {
            Crceaddr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Crceaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Crceaddr")
                .field("crc_end_addr", &self.crc_end_addr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Crceaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Crceaddr {{ crc_end_addr: {=u32:?} }}", self.crc_end_addr())
        }
    }
    #[doc = "FLASH CRC start address register for bank 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Crcsaddr(pub u32);
    impl Crcsaddr {
        #[doc = "CRC start address (bits 19:2 of the byte offset in the bank)."]
        #[must_use]
        #[inline(always)]
        pub const fn crc_start_addr(&self) -> u32 {
            let val = (self.0 >> 2usize) & 0x0003_ffff;
            val as u32
        }
        #[doc = "CRC start address (bits 19:2 of the byte offset in the bank)."]
        #[inline(always)]
        pub const fn set_crc_start_addr(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0003_ffff << 2usize)) | (((val as u32) & 0x0003_ffff) << 2usize);
        }
    }
    impl Default for Crcsaddr {
        #[inline(always)]
        fn default() -> Crcsaddr {
            Crcsaddr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Crcsaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Crcsaddr")
                .field("crc_start_addr", &self.crc_start_addr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Crcsaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Crcsaddr {{ crc_start_addr: {=u32:?} }}", self.crc_start_addr())
        }
    }
    #[doc = "FLASH ECC fail address for bank 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Far(pub u32);
    impl Far {
        #[doc = "Bank 1 ECC error address"]
        #[must_use]
        #[inline(always)]
        pub const fn fail_ecc_addr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x7fff;
            val as u16
        }
        #[doc = "Bank 1 ECC error address"]
        #[inline(always)]
        pub const fn set_fail_ecc_addr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x7fff << 0usize)) | (((val as u32) & 0x7fff) << 0usize);
        }
    }
    impl Default for Far {
        #[inline(always)]
        fn default() -> Far {
            Far(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Far {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Far")
                .field("fail_ecc_addr", &self.fail_ecc_addr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Far {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Far {{ fail_ecc_addr: {=u16:?} }}", self.fail_ecc_addr())
        }
    }
    #[doc = "FLASH option clear control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Optccr(pub u32);
    impl Optccr {
        #[doc = "OPTCHANGEERR reset bit"]
        #[must_use]
        #[inline(always)]
        pub const fn clr_optchangeerr(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "OPTCHANGEERR reset bit"]
        #[inline(always)]
        pub const fn set_clr_optchangeerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Optccr {
        #[inline(always)]
        fn default() -> Optccr {
            Optccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Optccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Optccr")
                .field("clr_optchangeerr", &self.clr_optchangeerr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Optccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Optccr {{ clr_optchangeerr: {=bool:?} }}", self.clr_optchangeerr())
        }
    }
    #[doc = "FLASH option control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Optcr(pub u32);
    impl Optcr {
        #[doc = "FLASH_OPTCR lock option configuration bit"]
        #[must_use]
        #[inline(always)]
        pub const fn optlock(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "FLASH_OPTCR lock option configuration bit"]
        #[inline(always)]
        pub const fn set_optlock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Option byte start change option configuration bit"]
        #[must_use]
        #[inline(always)]
        pub const fn optstrt(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Option byte start change option configuration bit"]
        #[inline(always)]
        pub const fn set_optstrt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Flash mass erase enable bit (not on STM32H72x/H73x)."]
        #[must_use]
        #[inline(always)]
        pub const fn mer(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Flash mass erase enable bit (not on STM32H72x/H73x)."]
        #[inline(always)]
        pub const fn set_mer(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Option byte change error interrupt enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn optchangeerrie(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Option byte change error interrupt enable bit"]
        #[inline(always)]
        pub const fn set_optchangeerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Bank swapping configuration bit (not on STM32H72x/H73x)."]
        #[must_use]
        #[inline(always)]
        pub const fn swap_bank(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Bank swapping configuration bit (not on STM32H72x/H73x)."]
        #[inline(always)]
        pub const fn set_swap_bank(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Optcr {
        #[inline(always)]
        fn default() -> Optcr {
            Optcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Optcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Optcr")
                .field("optlock", &self.optlock())
                .field("optstrt", &self.optstrt())
                .field("mer", &self.mer())
                .field("optchangeerrie", &self.optchangeerrie())
                .field("swap_bank", &self.swap_bank())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Optcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Optcr {{ optlock: {=bool:?}, optstrt: {=bool:?}, mer: {=bool:?}, optchangeerrie: {=bool:?}, swap_bank: {=bool:?} }}",
                self.optlock(),
                self.optstrt(),
                self.mer(),
                self.optchangeerrie(),
                self.swap_bank()
            )
        }
    }
    #[doc = "FLASH option status register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Optsr2(pub u32);
    impl Optsr2 {
        #[doc = "TCM RAM sharing (ITCM / AXI system RAM split)."]
        #[must_use]
        #[inline(always)]
        pub const fn tcm_axi_shared(&self) -> super::vals::TcmAxiShared {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::TcmAxiShared::from_bits(val as u8)
        }
        #[doc = "TCM RAM sharing (ITCM / AXI system RAM split)."]
        #[inline(always)]
        pub const fn set_tcm_axi_shared(&mut self, val: super::vals::TcmAxiShared) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "CPU frequency boost (when set, ECC on ITCM and DTCM is not used)."]
        #[must_use]
        #[inline(always)]
        pub const fn cpufreq_boost(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "CPU frequency boost (when set, ECC on ITCM and DTCM is not used)."]
        #[inline(always)]
        pub const fn set_cpufreq_boost(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Optsr2 {
        #[inline(always)]
        fn default() -> Optsr2 {
            Optsr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Optsr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Optsr2")
                .field("tcm_axi_shared", &self.tcm_axi_shared())
                .field("cpufreq_boost", &self.cpufreq_boost())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Optsr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Optsr2 {{ tcm_axi_shared: {:?}, cpufreq_boost: {=bool:?} }}",
                self.tcm_axi_shared(),
                self.cpufreq_boost()
            )
        }
    }
    #[doc = "FLASH option status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct OptsrCur(pub u32);
    impl OptsrCur {
        #[doc = "Option byte change ongoing flag"]
        #[must_use]
        #[inline(always)]
        pub const fn opt_busy(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Option byte change ongoing flag"]
        #[inline(always)]
        pub const fn set_opt_busy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Brownout level option status bit"]
        #[must_use]
        #[inline(always)]
        pub const fn bor_lev(&self) -> super::vals::BorLev {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::BorLev::from_bits(val as u8)
        }
        #[doc = "Brownout level option status bit"]
        #[inline(always)]
        pub const fn set_bor_lev(&mut self, val: super::vals::BorLev) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "IWDG1 control mode option status bit (0: controlled by hardware, 1: controlled by software)."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdg1_sw(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "IWDG1 control mode option status bit (0: controlled by hardware, 1: controlled by software)."]
        #[inline(always)]
        pub const fn set_iwdg1_sw(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IWDG2 control mode option status bit (0: controlled by hardware, 1: controlled by software). Only on dual-core devices (RM0399)."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdg2_sw(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "IWDG2 control mode option status bit (0: controlled by hardware, 1: controlled by software). Only on dual-core devices (RM0399)."]
        #[inline(always)]
        pub const fn set_iwdg2_sw(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "D1 domain DStop entry reset option status bit (0: reset generated when entering DStop mode on D1 domain, 1: no reset)."]
        #[must_use]
        #[inline(always)]
        pub const fn nrst_stop_d1(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "D1 domain DStop entry reset option status bit (0: reset generated when entering DStop mode on D1 domain, 1: no reset)."]
        #[inline(always)]
        pub const fn set_nrst_stop_d1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "D1 domain DStandby entry reset option status bit (0: reset generated when entering DStandby mode on D1 domain, 1: no reset)."]
        #[must_use]
        #[inline(always)]
        pub const fn nrst_stby_d1(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "D1 domain DStandby entry reset option status bit (0: reset generated when entering DStandby mode on D1 domain, 1: no reset)."]
        #[inline(always)]
        pub const fn set_nrst_stby_d1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Readout protection level option status byte."]
        #[must_use]
        #[inline(always)]
        pub const fn rdp(&self) -> super::vals::Rdp {
            let val = (self.0 >> 8usize) & 0xff;
            super::vals::Rdp::from_bits(val as u8)
        }
        #[doc = "Readout protection level option status byte."]
        #[inline(always)]
        pub const fn set_rdp(&mut self, val: super::vals::Rdp) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val.to_bits() as u32) & 0xff) << 8usize);
        }
        #[doc = "IWDG Stop mode freeze option status bit (0: IWDG frozen in Stop mode, 1: IWDG running)."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdg_fz_stop(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "IWDG Stop mode freeze option status bit (0: IWDG frozen in Stop mode, 1: IWDG running)."]
        #[inline(always)]
        pub const fn set_iwdg_fz_stop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "IWDG Standby mode freeze option status bit (0: IWDG frozen in Standby mode, 1: IWDG running)."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdg_fz_sdby(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "IWDG Standby mode freeze option status bit (0: IWDG frozen in Standby mode, 1: IWDG running)."]
        #[inline(always)]
        pub const fn set_iwdg_fz_sdby(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "ST RAM size option status bits (RAM reserved to ST secure code)."]
        #[must_use]
        #[inline(always)]
        pub const fn st_ram_size(&self) -> super::vals::StRamSize {
            let val = (self.0 >> 19usize) & 0x03;
            super::vals::StRamSize::from_bits(val as u8)
        }
        #[doc = "ST RAM size option status bits (RAM reserved to ST secure code)."]
        #[inline(always)]
        pub const fn set_st_ram_size(&mut self, val: super::vals::StRamSize) {
            self.0 = (self.0 & !(0x03 << 19usize)) | (((val.to_bits() as u32) & 0x03) << 19usize);
        }
        #[doc = "Security enable option status bit"]
        #[must_use]
        #[inline(always)]
        pub const fn security(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Security enable option status bit"]
        #[inline(always)]
        pub const fn set_security(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Arm Cortex-M4 boot enable. Only on dual-core devices (RM0399)."]
        #[must_use]
        #[inline(always)]
        pub const fn boot_cm4(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Arm Cortex-M4 boot enable. Only on dual-core devices (RM0399)."]
        #[inline(always)]
        pub const fn set_boot_cm4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Arm Cortex-M7 boot enable. Only on dual-core devices (RM0399)."]
        #[must_use]
        #[inline(always)]
        pub const fn boot_cm7(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Arm Cortex-M7 boot enable. Only on dual-core devices (RM0399)."]
        #[inline(always)]
        pub const fn set_boot_cm7(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "D2 domain DStop entry reset option status bit (0: reset generated when entering DStop mode on D2 domain, 1: no reset). Only on dual-core devices (RM0399)."]
        #[must_use]
        #[inline(always)]
        pub const fn nrst_stop_d2(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "D2 domain DStop entry reset option status bit (0: reset generated when entering DStop mode on D2 domain, 1: no reset). Only on dual-core devices (RM0399)."]
        #[inline(always)]
        pub const fn set_nrst_stop_d2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "D2 domain DStandby entry reset option status bit (0: reset generated when entering DStandby mode on D2 domain, 1: no reset). Only on dual-core devices (RM0399)."]
        #[must_use]
        #[inline(always)]
        pub const fn nrst_stby_d2(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "D2 domain DStandby entry reset option status bit (0: reset generated when entering DStandby mode on D2 domain, 1: no reset). Only on dual-core devices (RM0399)."]
        #[inline(always)]
        pub const fn set_nrst_stby_d2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "I/O high-speed at low-voltage status bit (PRODUCT_BELOW_25V)"]
        #[must_use]
        #[inline(always)]
        pub const fn io_hslv(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "I/O high-speed at low-voltage status bit (PRODUCT_BELOW_25V)"]
        #[inline(always)]
        pub const fn set_io_hslv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Option byte change error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn optchangeerr(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Option byte change error flag"]
        #[inline(always)]
        pub const fn set_optchangeerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Bank swapping option status bit (not on STM32H72x/H73x)."]
        #[must_use]
        #[inline(always)]
        pub const fn swap_bank_opt(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Bank swapping option status bit (not on STM32H72x/H73x)."]
        #[inline(always)]
        pub const fn set_swap_bank_opt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for OptsrCur {
        #[inline(always)]
        fn default() -> OptsrCur {
            OptsrCur(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for OptsrCur {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("OptsrCur")
                .field("opt_busy", &self.opt_busy())
                .field("bor_lev", &self.bor_lev())
                .field("iwdg1_sw", &self.iwdg1_sw())
                .field("iwdg2_sw", &self.iwdg2_sw())
                .field("nrst_stop_d1", &self.nrst_stop_d1())
                .field("nrst_stby_d1", &self.nrst_stby_d1())
                .field("rdp", &self.rdp())
                .field("iwdg_fz_stop", &self.iwdg_fz_stop())
                .field("iwdg_fz_sdby", &self.iwdg_fz_sdby())
                .field("st_ram_size", &self.st_ram_size())
                .field("security", &self.security())
                .field("boot_cm4", &self.boot_cm4())
                .field("boot_cm7", &self.boot_cm7())
                .field("nrst_stop_d2", &self.nrst_stop_d2())
                .field("nrst_stby_d2", &self.nrst_stby_d2())
                .field("io_hslv", &self.io_hslv())
                .field("optchangeerr", &self.optchangeerr())
                .field("swap_bank_opt", &self.swap_bank_opt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for OptsrCur {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "OptsrCur {{ opt_busy: {=bool:?}, bor_lev: {:?}, iwdg1_sw: {=bool:?}, iwdg2_sw: {=bool:?}, nrst_stop_d1: {=bool:?}, nrst_stby_d1: {=bool:?}, rdp: {:?}, iwdg_fz_stop: {=bool:?}, iwdg_fz_sdby: {=bool:?}, st_ram_size: {:?}, security: {=bool:?}, boot_cm4: {=bool:?}, boot_cm7: {=bool:?}, nrst_stop_d2: {=bool:?}, nrst_stby_d2: {=bool:?}, io_hslv: {=bool:?}, optchangeerr: {=bool:?}, swap_bank_opt: {=bool:?} }}",
                self.opt_busy(),
                self.bor_lev(),
                self.iwdg1_sw(),
                self.iwdg2_sw(),
                self.nrst_stop_d1(),
                self.nrst_stby_d1(),
                self.rdp(),
                self.iwdg_fz_stop(),
                self.iwdg_fz_sdby(),
                self.st_ram_size(),
                self.security(),
                self.boot_cm4(),
                self.boot_cm7(),
                self.nrst_stop_d2(),
                self.nrst_stby_d2(),
                self.io_hslv(),
                self.optchangeerr(),
                self.swap_bank_opt()
            )
        }
    }
    #[doc = "FLASH option status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct OptsrPrg(pub u32);
    impl OptsrPrg {
        #[doc = "Brownout level option configuration bits."]
        #[must_use]
        #[inline(always)]
        pub const fn bor_lev(&self) -> super::vals::BorLev {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::BorLev::from_bits(val as u8)
        }
        #[doc = "Brownout level option configuration bits."]
        #[inline(always)]
        pub const fn set_bor_lev(&mut self, val: super::vals::BorLev) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "IWDG1 control mode option configuration bit (0: controlled by hardware, 1: controlled by software)."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdg1_sw(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "IWDG1 control mode option configuration bit (0: controlled by hardware, 1: controlled by software)."]
        #[inline(always)]
        pub const fn set_iwdg1_sw(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IWDG2 control mode option configuration bit (0: controlled by hardware, 1: controlled by software). Only on dual-core devices (RM0399)."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdg2_sw(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "IWDG2 control mode option configuration bit (0: controlled by hardware, 1: controlled by software). Only on dual-core devices (RM0399)."]
        #[inline(always)]
        pub const fn set_iwdg2_sw(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "D1 domain DStop entry reset option configuration bit (0: reset generated when entering DStop mode on D1 domain, 1: no reset)."]
        #[must_use]
        #[inline(always)]
        pub const fn nrst_stop_d1(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "D1 domain DStop entry reset option configuration bit (0: reset generated when entering DStop mode on D1 domain, 1: no reset)."]
        #[inline(always)]
        pub const fn set_nrst_stop_d1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "D1 domain DStandby entry reset option configuration bit (0: reset generated when entering DStandby mode on D1 domain, 1: no reset)."]
        #[must_use]
        #[inline(always)]
        pub const fn nrst_stby_d1(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "D1 domain DStandby entry reset option configuration bit (0: reset generated when entering DStandby mode on D1 domain, 1: no reset)."]
        #[inline(always)]
        pub const fn set_nrst_stby_d1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Readout protection level option configuration byte."]
        #[must_use]
        #[inline(always)]
        pub const fn rdp(&self) -> super::vals::Rdp {
            let val = (self.0 >> 8usize) & 0xff;
            super::vals::Rdp::from_bits(val as u8)
        }
        #[doc = "Readout protection level option configuration byte."]
        #[inline(always)]
        pub const fn set_rdp(&mut self, val: super::vals::Rdp) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val.to_bits() as u32) & 0xff) << 8usize);
        }
        #[doc = "IWDG Stop mode freeze option configuration bit (0: IWDG frozen in Stop mode, 1: IWDG running)."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdg_fz_stop(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "IWDG Stop mode freeze option configuration bit (0: IWDG frozen in Stop mode, 1: IWDG running)."]
        #[inline(always)]
        pub const fn set_iwdg_fz_stop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "IWDG Standby mode freeze option configuration bit (0: IWDG frozen in Standby mode, 1: IWDG running)."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdg_fz_sdby(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "IWDG Standby mode freeze option configuration bit (0: IWDG frozen in Standby mode, 1: IWDG running)."]
        #[inline(always)]
        pub const fn set_iwdg_fz_sdby(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "ST RAM size option configuration bits (RAM reserved to ST secure code)."]
        #[must_use]
        #[inline(always)]
        pub const fn st_ram_size(&self) -> super::vals::StRamSize {
            let val = (self.0 >> 19usize) & 0x03;
            super::vals::StRamSize::from_bits(val as u8)
        }
        #[doc = "ST RAM size option configuration bits (RAM reserved to ST secure code)."]
        #[inline(always)]
        pub const fn set_st_ram_size(&mut self, val: super::vals::StRamSize) {
            self.0 = (self.0 & !(0x03 << 19usize)) | (((val.to_bits() as u32) & 0x03) << 19usize);
        }
        #[doc = "Security option configuration bit"]
        #[must_use]
        #[inline(always)]
        pub const fn security(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Security option configuration bit"]
        #[inline(always)]
        pub const fn set_security(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Arm Cortex-M4 boot enable. Only on dual-core devices (RM0399)."]
        #[must_use]
        #[inline(always)]
        pub const fn boot_cm4(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Arm Cortex-M4 boot enable. Only on dual-core devices (RM0399)."]
        #[inline(always)]
        pub const fn set_boot_cm4(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Arm Cortex-M7 boot enable. Only on dual-core devices (RM0399)."]
        #[must_use]
        #[inline(always)]
        pub const fn boot_cm7(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Arm Cortex-M7 boot enable. Only on dual-core devices (RM0399)."]
        #[inline(always)]
        pub const fn set_boot_cm7(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "D2 domain DStop entry reset option configuration bit (0: reset generated when entering DStop mode on D2 domain, 1: no reset). Only on dual-core devices (RM0399)."]
        #[must_use]
        #[inline(always)]
        pub const fn nrst_stop_d2(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "D2 domain DStop entry reset option configuration bit (0: reset generated when entering DStop mode on D2 domain, 1: no reset). Only on dual-core devices (RM0399)."]
        #[inline(always)]
        pub const fn set_nrst_stop_d2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "D2 domain DStandby entry reset option configuration bit (0: reset generated when entering DStandby mode on D2 domain, 1: no reset). Only on dual-core devices (RM0399)."]
        #[must_use]
        #[inline(always)]
        pub const fn nrst_stby_d2(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "D2 domain DStandby entry reset option configuration bit (0: reset generated when entering DStandby mode on D2 domain, 1: no reset). Only on dual-core devices (RM0399)."]
        #[inline(always)]
        pub const fn set_nrst_stby_d2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "I/O high-speed at low-voltage (PRODUCT_BELOW_25V)"]
        #[must_use]
        #[inline(always)]
        pub const fn io_hslv(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "I/O high-speed at low-voltage (PRODUCT_BELOW_25V)"]
        #[inline(always)]
        pub const fn set_io_hslv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Bank swapping option configuration bit (not on STM32H72x/H73x)."]
        #[must_use]
        #[inline(always)]
        pub const fn swap_bank_opt(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Bank swapping option configuration bit (not on STM32H72x/H73x)."]
        #[inline(always)]
        pub const fn set_swap_bank_opt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for OptsrPrg {
        #[inline(always)]
        fn default() -> OptsrPrg {
            OptsrPrg(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for OptsrPrg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("OptsrPrg")
                .field("bor_lev", &self.bor_lev())
                .field("iwdg1_sw", &self.iwdg1_sw())
                .field("iwdg2_sw", &self.iwdg2_sw())
                .field("nrst_stop_d1", &self.nrst_stop_d1())
                .field("nrst_stby_d1", &self.nrst_stby_d1())
                .field("rdp", &self.rdp())
                .field("iwdg_fz_stop", &self.iwdg_fz_stop())
                .field("iwdg_fz_sdby", &self.iwdg_fz_sdby())
                .field("st_ram_size", &self.st_ram_size())
                .field("security", &self.security())
                .field("boot_cm4", &self.boot_cm4())
                .field("boot_cm7", &self.boot_cm7())
                .field("nrst_stop_d2", &self.nrst_stop_d2())
                .field("nrst_stby_d2", &self.nrst_stby_d2())
                .field("io_hslv", &self.io_hslv())
                .field("swap_bank_opt", &self.swap_bank_opt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for OptsrPrg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "OptsrPrg {{ bor_lev: {:?}, iwdg1_sw: {=bool:?}, iwdg2_sw: {=bool:?}, nrst_stop_d1: {=bool:?}, nrst_stby_d1: {=bool:?}, rdp: {:?}, iwdg_fz_stop: {=bool:?}, iwdg_fz_sdby: {=bool:?}, st_ram_size: {:?}, security: {=bool:?}, boot_cm4: {=bool:?}, boot_cm7: {=bool:?}, nrst_stop_d2: {=bool:?}, nrst_stby_d2: {=bool:?}, io_hslv: {=bool:?}, swap_bank_opt: {=bool:?} }}",
                self.bor_lev(),
                self.iwdg1_sw(),
                self.iwdg2_sw(),
                self.nrst_stop_d1(),
                self.nrst_stby_d1(),
                self.rdp(),
                self.iwdg_fz_stop(),
                self.iwdg_fz_sdby(),
                self.st_ram_size(),
                self.security(),
                self.boot_cm4(),
                self.boot_cm7(),
                self.nrst_stop_d2(),
                self.nrst_stby_d2(),
                self.io_hslv(),
                self.swap_bank_opt()
            )
        }
    }
    #[doc = "FLASH protection address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Prar(pub u32);
    impl Prar {
        #[doc = "Bank 1 lowest PCROP protected address"]
        #[must_use]
        #[inline(always)]
        pub const fn prot_area_start(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Bank 1 lowest PCROP protected address"]
        #[inline(always)]
        pub const fn set_prot_area_start(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Bank 1 highest PCROP protected address"]
        #[must_use]
        #[inline(always)]
        pub const fn prot_area_end(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Bank 1 highest PCROP protected address"]
        #[inline(always)]
        pub const fn set_prot_area_end(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
        #[doc = "Bank 1 PCROP protected erase enable option status bit"]
        #[must_use]
        #[inline(always)]
        pub const fn dmep(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 PCROP protected erase enable option status bit"]
        #[inline(always)]
        pub const fn set_dmep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Prar {
        #[inline(always)]
        fn default() -> Prar {
            Prar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Prar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Prar")
                .field("prot_area_start", &self.prot_area_start())
                .field("prot_area_end", &self.prot_area_end())
                .field("dmep", &self.dmep())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Prar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Prar {{ prot_area_start: {=u16:?}, prot_area_end: {=u16:?}, dmep: {=bool:?} }}",
                self.prot_area_start(),
                self.prot_area_end(),
                self.dmep()
            )
        }
    }
    #[doc = "FLASH secure address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Scar(pub u32);
    impl Scar {
        #[doc = "Bank 1 lowest secure protected address"]
        #[must_use]
        #[inline(always)]
        pub const fn sec_area_start(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Bank 1 lowest secure protected address"]
        #[inline(always)]
        pub const fn set_sec_area_start(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Bank 1 highest secure protected address"]
        #[must_use]
        #[inline(always)]
        pub const fn sec_area_end(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Bank 1 highest secure protected address"]
        #[inline(always)]
        pub const fn set_sec_area_end(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
        #[doc = "Bank 1 secure protected erase enable option status bit"]
        #[must_use]
        #[inline(always)]
        pub const fn dmes(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 secure protected erase enable option status bit"]
        #[inline(always)]
        pub const fn set_dmes(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Scar {
        #[inline(always)]
        fn default() -> Scar {
            Scar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Scar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Scar")
                .field("sec_area_start", &self.sec_area_start())
                .field("sec_area_end", &self.sec_area_end())
                .field("dmes", &self.dmes())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Scar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Scar {{ sec_area_start: {=u16:?}, sec_area_end: {=u16:?}, dmes: {=bool:?} }}",
                self.sec_area_start(),
                self.sec_area_end(),
                self.dmes()
            )
        }
    }
    #[doc = "FLASH status register for bank 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "Bank 1 ongoing program flag"]
        #[must_use]
        #[inline(always)]
        pub const fn bsy(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 ongoing program flag"]
        #[inline(always)]
        pub const fn set_bsy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Bank 1 write buffer not empty flag"]
        #[must_use]
        #[inline(always)]
        pub const fn wbne(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 write buffer not empty flag"]
        #[inline(always)]
        pub const fn set_wbne(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Bank 1 wait queue flag"]
        #[must_use]
        #[inline(always)]
        pub const fn qw(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 wait queue flag"]
        #[inline(always)]
        pub const fn set_qw(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Bank 1 CRC busy flag"]
        #[must_use]
        #[inline(always)]
        pub const fn crc_busy(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 CRC busy flag"]
        #[inline(always)]
        pub const fn set_crc_busy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Bank 1 end-of-program flag"]
        #[must_use]
        #[inline(always)]
        pub const fn eop(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 end-of-program flag"]
        #[inline(always)]
        pub const fn set_eop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Bank 1 write protection error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn wrperr(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 write protection error flag"]
        #[inline(always)]
        pub const fn set_wrperr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Bank 1 programming sequence error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn pgserr(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 programming sequence error flag"]
        #[inline(always)]
        pub const fn set_pgserr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Bank 1 strobe error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn strberr(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 strobe error flag"]
        #[inline(always)]
        pub const fn set_strberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Bank 1 inconsistency error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn incerr(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 inconsistency error flag"]
        #[inline(always)]
        pub const fn set_incerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Bank 1 write/erase error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn operr(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 write/erase error flag"]
        #[inline(always)]
        pub const fn set_operr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Bank 1 read protection error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn rdperr(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 read protection error flag"]
        #[inline(always)]
        pub const fn set_rdperr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Bank 1 secure error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn rdserr(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 secure error flag"]
        #[inline(always)]
        pub const fn set_rdserr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Single correction error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn sneccerr(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Single correction error flag."]
        #[inline(always)]
        pub const fn set_sneccerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Bank 1 ECC double detection error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn dbeccerr(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 ECC double detection error flag"]
        #[inline(always)]
        pub const fn set_dbeccerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Bank 1 CRC-complete flag"]
        #[must_use]
        #[inline(always)]
        pub const fn crcend(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 CRC-complete flag"]
        #[inline(always)]
        pub const fn set_crcend(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Bank 1 CRC read error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn crcrderr(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Bank 1 CRC read error flag"]
        #[inline(always)]
        pub const fn set_crcrderr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("bsy", &self.bsy())
                .field("wbne", &self.wbne())
                .field("qw", &self.qw())
                .field("crc_busy", &self.crc_busy())
                .field("eop", &self.eop())
                .field("wrperr", &self.wrperr())
                .field("pgserr", &self.pgserr())
                .field("strberr", &self.strberr())
                .field("incerr", &self.incerr())
                .field("operr", &self.operr())
                .field("rdperr", &self.rdperr())
                .field("rdserr", &self.rdserr())
                .field("sneccerr", &self.sneccerr())
                .field("dbeccerr", &self.dbeccerr())
                .field("crcend", &self.crcend())
                .field("crcrderr", &self.crcrderr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ bsy: {=bool:?}, wbne: {=bool:?}, qw: {=bool:?}, crc_busy: {=bool:?}, eop: {=bool:?}, wrperr: {=bool:?}, pgserr: {=bool:?}, strberr: {=bool:?}, incerr: {=bool:?}, operr: {=bool:?}, rdperr: {=bool:?}, rdserr: {=bool:?}, sneccerr: {=bool:?}, dbeccerr: {=bool:?}, crcend: {=bool:?}, crcrderr: {=bool:?} }}",
                self.bsy(),
                self.wbne(),
                self.qw(),
                self.crc_busy(),
                self.eop(),
                self.wrperr(),
                self.pgserr(),
                self.strberr(),
                self.incerr(),
                self.operr(),
                self.rdperr(),
                self.rdserr(),
                self.sneccerr(),
                self.dbeccerr(),
                self.crcend(),
                self.crcrderr()
            )
        }
    }
    #[doc = "FLASH write sector protection register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wpsn(pub u32);
    impl Wpsn {
        #[doc = "Sector write protection (0: write protected, 1: not write protected)."]
        #[must_use]
        #[inline(always)]
        pub const fn wrps(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Sector write protection (0: write protected, 1: not write protected)."]
        #[inline(always)]
        pub const fn set_wrps(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Wpsn {
        #[inline(always)]
        fn default() -> Wpsn {
            Wpsn(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wpsn {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wpsn")
                .field("wrps[0]", &self.wrps(0usize))
                .field("wrps[1]", &self.wrps(1usize))
                .field("wrps[2]", &self.wrps(2usize))
                .field("wrps[3]", &self.wrps(3usize))
                .field("wrps[4]", &self.wrps(4usize))
                .field("wrps[5]", &self.wrps(5usize))
                .field("wrps[6]", &self.wrps(6usize))
                .field("wrps[7]", &self.wrps(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wpsn {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wpsn {{ wrps[0]: {=bool:?}, wrps[1]: {=bool:?}, wrps[2]: {=bool:?}, wrps[3]: {=bool:?}, wrps[4]: {=bool:?}, wrps[5]: {=bool:?}, wrps[6]: {=bool:?}, wrps[7]: {=bool:?} }}",
                self.wrps(0usize),
                self.wrps(1usize),
                self.wrps(2usize),
                self.wrps(3usize),
                self.wrps(4usize),
                self.wrps(5usize),
                self.wrps(6usize),
                self.wrps(7usize)
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum BorLev {
        #[doc = "BOR off (VBOR0), POR/PDR reset threshold level is applied."]
        Disabled = 0x0,
        #[doc = "BOR level 1 (VBOR1), the threshold level is low (around 2.1 V)."]
        Level1 = 0x01,
        #[doc = "BOR level 2 (VBOR2), the threshold level is medium (around 2.4 V)."]
        Level2 = 0x02,
        #[doc = "BOR level 3 (VBOR3), the threshold level is high (around 2.7 V)."]
        Level3 = 0x03,
    }
    impl BorLev {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> BorLev {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for BorLev {
        #[inline(always)]
        fn from(val: u8) -> BorLev {
            BorLev::from_bits(val)
        }
    }
    impl From<BorLev> for u8 {
        #[inline(always)]
        fn from(val: BorLev) -> u8 {
            BorLev::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum CrcBurst {
        #[doc = "Every burst has a size of 4 flash words."]
        Word4 = 0x0,
        #[doc = "Every burst has a size of 16 flash words."]
        Word16 = 0x01,
        #[doc = "Every burst has a size of 64 flash words."]
        Word64 = 0x02,
        #[doc = "Every burst has a size of 256 flash words."]
        Word256 = 0x03,
    }
    impl CrcBurst {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> CrcBurst {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for CrcBurst {
        #[inline(always)]
        fn from(val: u8) -> CrcBurst {
            CrcBurst::from_bits(val)
        }
    }
    impl From<CrcBurst> for u8 {
        #[inline(always)]
        fn from(val: CrcBurst) -> u8 {
            CrcBurst::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Psize {
        #[doc = "Program/erase x8"]
        Psize8 = 0x0,
        #[doc = "Program/erase x16"]
        Psize16 = 0x01,
        #[doc = "Program/erase x32"]
        Psize32 = 0x02,
        #[doc = "Program/erase x64"]
        Psize64 = 0x03,
    }
    impl Psize {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Psize {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Psize {
        #[inline(always)]
        fn from(val: u8) -> Psize {
            Psize::from_bits(val)
        }
    }
    impl From<Psize> for u8 {
        #[inline(always)]
        fn from(val: Psize) -> u8 {
            Psize::to_bits(val)
        }
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Rdp(u8);
    impl Rdp {
        #[doc = "Level 0 (readout protection not active)."]
        pub const Level0: Self = Self(0xaa);
        #[doc = "Level 1 (memories readout protection active). Any value other than 0xAA and 0xCC also selects level 1."]
        pub const Level1: Self = Self(0xbb);
        #[doc = "Level 2 (chip readout protection active)."]
        pub const Level2: Self = Self(0xcc);
    }
    impl Rdp {
        pub const fn from_bits(val: u8) -> Rdp {
            Self(val & 0xff)
        }
        pub const fn to_bits(self) -> u8 {
            self.0
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rdp {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0xaa => f.write_str("Level0"),
                0xbb => f.write_str("Level1"),
                0xcc => f.write_str("Level2"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rdp {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0xaa => defmt::write!(f, "Level0"),
                0xbb => defmt::write!(f, "Level1"),
                0xcc => defmt::write!(f, "Level2"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u8> for Rdp {
        #[inline(always)]
        fn from(val: u8) -> Rdp {
            Rdp::from_bits(val)
        }
    }
    impl From<Rdp> for u8 {
        #[inline(always)]
        fn from(val: Rdp) -> u8 {
            Rdp::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum StRamSize {
        #[doc = "2 Kbytes reserved to ST code."]
        Kb2 = 0x0,
        #[doc = "4 Kbytes reserved to ST code."]
        Kb4 = 0x01,
        #[doc = "8 Kbytes reserved to ST code."]
        Kb8 = 0x02,
        #[doc = "16 Kbytes reserved to ST code."]
        Kb16 = 0x03,
    }
    impl StRamSize {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> StRamSize {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for StRamSize {
        #[inline(always)]
        fn from(val: u8) -> StRamSize {
            StRamSize::from_bits(val)
        }
    }
    impl From<StRamSize> for u8 {
        #[inline(always)]
        fn from(val: StRamSize) -> u8 {
            StRamSize::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum TcmAxiShared {
        #[doc = "64 Kbytes ITCM, 320 Kbytes system AXI RAM."]
        Itcm64k = 0x0,
        #[doc = "128 Kbytes ITCM, 256 Kbytes system AXI RAM."]
        Itcm128k = 0x01,
        #[doc = "192 Kbytes ITCM, 192 Kbytes system AXI RAM."]
        Itcm192k = 0x02,
        #[doc = "256 Kbytes ITCM, 128 Kbytes system AXI RAM."]
        Itcm256k = 0x03,
    }
    impl TcmAxiShared {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> TcmAxiShared {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for TcmAxiShared {
        #[inline(always)]
        fn from(val: u8) -> TcmAxiShared {
            TcmAxiShared::from_bits(val)
        }
    }
    impl From<TcmAxiShared> for u8 {
        #[inline(always)]
        fn from(val: TcmAxiShared) -> u8 {
            TcmAxiShared::to_bits(val)
        }
    }
}
