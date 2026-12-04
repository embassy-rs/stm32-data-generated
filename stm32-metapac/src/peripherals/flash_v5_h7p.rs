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
    #[doc = "FLASH access control register (the bank B copy is an alias of the bank A register)."]
    #[inline(always)]
    pub const fn acr(self) -> crate::common::Reg<regs::Acr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "FLASH control key register."]
    #[inline(always)]
    pub const fn keyr(self) -> crate::common::Reg<u32, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "FLASH control register."]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "FLASH status register."]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "FLASH interrupt enable register."]
    #[inline(always)]
    pub const fn ier(self) -> crate::common::Reg<regs::Ier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "FLASH interrupt status register."]
    #[inline(always)]
    pub const fn isr(self) -> crate::common::Reg<regs::Isr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "FLASH interrupt clear register."]
    #[inline(always)]
    pub const fn icr(self) -> crate::common::Reg<regs::Icr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "FLASH CRC control register."]
    #[inline(always)]
    pub const fn crccr(self) -> crate::common::Reg<regs::Crccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "FLASH CRC start address register."]
    #[inline(always)]
    pub const fn crcsaddr(self) -> crate::common::Reg<regs::Crcsaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "FLASH CRC end address register."]
    #[inline(always)]
    pub const fn crceaddr(self) -> crate::common::Reg<regs::Crceaddr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "FLASH CRC data register (the bank B copy is an alias of the bank A register)."]
    #[inline(always)]
    pub const fn crcdatar(self) -> crate::common::Reg<regs::Crcdatar, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "FLASH ECC single error fail address."]
    #[inline(always)]
    pub const fn eccsfaddr(self) -> crate::common::Reg<regs::Eccsfaddr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "FLASH ECC double error fail address."]
    #[inline(always)]
    pub const fn eccdfaddr(self) -> crate::common::Reg<regs::Eccdfaddr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "FLASH write protection status register."]
    #[inline(always)]
    pub const fn wrpsr(self) -> crate::common::Reg<regs::Wrpsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "FLASH write protection status register programming."]
    #[inline(always)]
    pub const fn wrpsrp(self) -> crate::common::Reg<regs::Wrpsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "FLASH hide protection status register."]
    #[inline(always)]
    pub const fn hdpsr(self) -> crate::common::Reg<regs::Hdpsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "FLASH hide protection status register programming."]
    #[inline(always)]
    pub const fn hdpsrp(self) -> crate::common::Reg<regs::Hdpsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "FLASH HDP extension register."]
    #[inline(always)]
    pub const fn hdpextr(self) -> crate::common::Reg<regs::Hdpextr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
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
    #[doc = "Per-bank registers (bank A, bank B)."]
    #[inline(always)]
    pub const fn bank(self, n: usize) -> Bank {
        assert!(n < 2usize);
        unsafe { Bank::from_ptr(self.ptr.wrapping_add(0x0usize + n * 256usize) as _) }
    }
    #[doc = "FLASH options key register."]
    #[inline(always)]
    pub const fn optkeyr(self) -> crate::common::Reg<u32, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize) as _) }
    }
    #[doc = "FLASH options control register."]
    #[inline(always)]
    pub const fn optcr(self) -> crate::common::Reg<regs::Optcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0204usize) as _) }
    }
    #[doc = "FLASH options interrupt status register."]
    #[inline(always)]
    pub const fn optisr(self) -> crate::common::Reg<regs::Optisr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0208usize) as _) }
    }
    #[doc = "FLASH options interrupt clear register."]
    #[inline(always)]
    pub const fn opticr(self) -> crate::common::Reg<regs::Opticr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x020cusize) as _) }
    }
    #[doc = "FLASH OTP lock status register."]
    #[inline(always)]
    pub const fn otplsr(self) -> crate::common::Reg<regs::Otplsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0210usize) as _) }
    }
    #[doc = "FLASH OTP lock status register programming."]
    #[inline(always)]
    pub const fn otplsrp(self) -> crate::common::Reg<regs::Otplsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0214usize) as _) }
    }
    #[doc = "FLASH non-volatile status register."]
    #[inline(always)]
    pub const fn nvsr(self) -> crate::common::Reg<regs::Nvsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0220usize) as _) }
    }
    #[doc = "FLASH non-volatile status register programming."]
    #[inline(always)]
    pub const fn nvsrp(self) -> crate::common::Reg<regs::Nvsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0224usize) as _) }
    }
    #[doc = "FLASH RoT status register."]
    #[inline(always)]
    pub const fn rotsr(self) -> crate::common::Reg<regs::Rotsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0228usize) as _) }
    }
    #[doc = "FLASH RoT status register programming."]
    #[inline(always)]
    pub const fn rotsrp(self) -> crate::common::Reg<regs::Rotsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x022cusize) as _) }
    }
    #[doc = "FLASH option byte key control register."]
    #[inline(always)]
    pub const fn obkcr(self) -> crate::common::Reg<regs::Obkcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0230usize) as _) }
    }
    #[doc = "FLASH option byte key clear register."]
    #[inline(always)]
    pub const fn obkclr(self) -> crate::common::Reg<regs::Obkclr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0234usize) as _) }
    }
    #[doc = "FLASH option bytes key data register."]
    #[inline(always)]
    pub const fn obkdr(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0240usize + n * 4usize) as _) }
    }
    #[doc = "FLASH option byte word 1 status register."]
    #[inline(always)]
    pub const fn obw1sr(self) -> crate::common::Reg<regs::Obw1sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0260usize) as _) }
    }
    #[doc = "FLASH option byte word 1 status register programming."]
    #[inline(always)]
    pub const fn obw1srp(self) -> crate::common::Reg<regs::Obw1sr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0264usize) as _) }
    }
}
pub mod regs {
    #[doc = "FLASH access control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Acr(pub u32);
    impl Acr {
        #[doc = "Read latency (number of wait states)."]
        #[must_use]
        #[inline(always)]
        pub const fn latency(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Read latency (number of wait states)."]
        #[inline(always)]
        pub const fn set_latency(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Flash signal delay."]
        #[must_use]
        #[inline(always)]
        pub const fn wrhighfreq(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x03;
            val as u8
        }
        #[doc = "Flash signal delay."]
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
    #[doc = "FLASH control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Configuration lock bit."]
        #[must_use]
        #[inline(always)]
        pub const fn lock(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Configuration lock bit."]
        #[inline(always)]
        pub const fn set_lock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Internal buffer control bit."]
        #[must_use]
        #[inline(always)]
        pub const fn pg(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Internal buffer control bit."]
        #[inline(always)]
        pub const fn set_pg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Sector erase request."]
        #[must_use]
        #[inline(always)]
        pub const fn per(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Sector erase request."]
        #[inline(always)]
        pub const fn set_per(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Bank erase request."]
        #[must_use]
        #[inline(always)]
        pub const fn ber(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Bank erase request."]
        #[inline(always)]
        pub const fn set_ber(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Force write."]
        #[must_use]
        #[inline(always)]
        pub const fn fw(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Force write."]
        #[inline(always)]
        pub const fn set_fw(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Erase start control bit."]
        #[must_use]
        #[inline(always)]
        pub const fn strt(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Erase start control bit."]
        #[inline(always)]
        pub const fn set_strt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Sector erase selection number."]
        #[must_use]
        #[inline(always)]
        pub const fn pnb(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x7f;
            val as u8
        }
        #[doc = "Sector erase selection number."]
        #[inline(always)]
        pub const fn set_pnb(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 6usize)) | (((val as u32) & 0x7f) << 6usize);
        }
        #[doc = "Program enable for OTP area."]
        #[must_use]
        #[inline(always)]
        pub const fn pg_otp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Program enable for OTP area."]
        #[inline(always)]
        pub const fn set_pg_otp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "CRC enable."]
        #[must_use]
        #[inline(always)]
        pub const fn crc_en(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "CRC enable."]
        #[inline(always)]
        pub const fn set_crc_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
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
                .field("fw", &self.fw())
                .field("strt", &self.strt())
                .field("pnb", &self.pnb())
                .field("pg_otp", &self.pg_otp())
                .field("crc_en", &self.crc_en())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ lock: {=bool:?}, pg: {=bool:?}, per: {=bool:?}, ber: {=bool:?}, fw: {=bool:?}, strt: {=bool:?}, pnb: {=u8:?}, pg_otp: {=bool:?}, crc_en: {=bool:?} }}",
                self.lock(),
                self.pg(),
                self.per(),
                self.ber(),
                self.fw(),
                self.strt(),
                self.pnb(),
                self.pg_otp(),
                self.crc_en()
            )
        }
    }
    #[doc = "FLASH CRC control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Crccr(pub u32);
    impl Crccr {
        #[doc = "CRC sector number."]
        #[must_use]
        #[inline(always)]
        pub const fn crc_sect(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "CRC sector number."]
        #[inline(always)]
        pub const fn set_crc_sect(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
        #[doc = "CRC sector mode select bit."]
        #[must_use]
        #[inline(always)]
        pub const fn crc_by_sect(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "CRC sector mode select bit."]
        #[inline(always)]
        pub const fn set_crc_by_sect(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "CRC sector select bit."]
        #[must_use]
        #[inline(always)]
        pub const fn add_sect(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "CRC sector select bit."]
        #[inline(always)]
        pub const fn set_add_sect(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "CRC sector list clear bit."]
        #[must_use]
        #[inline(always)]
        pub const fn clean_sect(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "CRC sector list clear bit."]
        #[inline(always)]
        pub const fn set_clean_sect(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "CRC start bit."]
        #[must_use]
        #[inline(always)]
        pub const fn start_crc(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "CRC start bit."]
        #[inline(always)]
        pub const fn set_start_crc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "CRC clear bit."]
        #[must_use]
        #[inline(always)]
        pub const fn clean_crc(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "CRC clear bit."]
        #[inline(always)]
        pub const fn set_clean_crc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "CRC burst size."]
        #[must_use]
        #[inline(always)]
        pub const fn crc_burst(&self) -> super::vals::CrcBurst {
            let val = (self.0 >> 20usize) & 0x03;
            super::vals::CrcBurst::from_bits(val as u8)
        }
        #[doc = "CRC burst size."]
        #[inline(always)]
        pub const fn set_crc_burst(&mut self, val: super::vals::CrcBurst) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val.to_bits() as u32) & 0x03) << 20usize);
        }
        #[doc = "All sectors in bank selection."]
        #[must_use]
        #[inline(always)]
        pub const fn all_bank(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "All sectors in bank selection."]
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
    #[doc = "FLASH CRC data register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Crcdatar(pub u32);
    impl Crcdatar {
        #[doc = "CRC result."]
        #[must_use]
        #[inline(always)]
        pub const fn crc_data(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "CRC result."]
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
    #[doc = "FLASH CRC end address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Crceaddr(pub u32);
    impl Crceaddr {
        #[doc = "CRC end address."]
        #[must_use]
        #[inline(always)]
        pub const fn crc_end_addr(&self) -> u32 {
            let val = (self.0 >> 2usize) & 0x0003_ffff;
            val as u32
        }
        #[doc = "CRC end address."]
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
    #[doc = "FLASH CRC start address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Crcsaddr(pub u32);
    impl Crcsaddr {
        #[doc = "CRC start address."]
        #[must_use]
        #[inline(always)]
        pub const fn crc_start_addr(&self) -> u32 {
            let val = (self.0 >> 2usize) & 0x0003_ffff;
            val as u32
        }
        #[doc = "CRC start address."]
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
    #[doc = "FLASH ECC double error fail address."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Eccdfaddr(pub u32);
    impl Eccdfaddr {
        #[doc = "ECC double error detection fail address."]
        #[must_use]
        #[inline(always)]
        pub const fn ded_fadd(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "ECC double error detection fail address."]
        #[inline(always)]
        pub const fn set_ded_fadd(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Eccdfaddr {
        #[inline(always)]
        fn default() -> Eccdfaddr {
            Eccdfaddr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Eccdfaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Eccdfaddr").field("ded_fadd", &self.ded_fadd()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Eccdfaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Eccdfaddr {{ ded_fadd: {=u32:?} }}", self.ded_fadd())
        }
    }
    #[doc = "FLASH ECC single error fail address."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Eccsfaddr(pub u32);
    impl Eccsfaddr {
        #[doc = "ECC single error correction fail address."]
        #[must_use]
        #[inline(always)]
        pub const fn sec_fadd(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "ECC single error correction fail address."]
        #[inline(always)]
        pub const fn set_sec_fadd(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Eccsfaddr {
        #[inline(always)]
        fn default() -> Eccsfaddr {
            Eccsfaddr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Eccsfaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Eccsfaddr").field("sec_fadd", &self.sec_fadd()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Eccsfaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Eccsfaddr {{ sec_fadd: {=u32:?} }}", self.sec_fadd())
        }
    }
    #[doc = "FLASH HDP extension register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hdpextr(pub u32);
    impl Hdpextr {
        #[doc = "HDP extension area end."]
        #[must_use]
        #[inline(always)]
        pub const fn hdp_area_ext(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "HDP extension area end."]
        #[inline(always)]
        pub const fn set_hdp_area_ext(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "HDP extension area access disable."]
        #[must_use]
        #[inline(always)]
        pub const fn hdpext_accdis(&self) -> super::vals::HdpextAccdis {
            let val = (self.0 >> 16usize) & 0xff;
            super::vals::HdpextAccdis::from_bits(val as u8)
        }
        #[doc = "HDP extension area access disable."]
        #[inline(always)]
        pub const fn set_hdpext_accdis(&mut self, val: super::vals::HdpextAccdis) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val.to_bits() as u32) & 0xff) << 16usize);
        }
    }
    impl Default for Hdpextr {
        #[inline(always)]
        fn default() -> Hdpextr {
            Hdpextr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hdpextr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hdpextr")
                .field("hdp_area_ext", &self.hdp_area_ext())
                .field("hdpext_accdis", &self.hdpext_accdis())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hdpextr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hdpextr {{ hdp_area_ext: {=u16:?}, hdpext_accdis: {:?} }}",
                self.hdp_area_ext(),
                self.hdpext_accdis()
            )
        }
    }
    #[doc = "FLASH hide protection status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hdpsr(pub u32);
    impl Hdpsr {
        #[doc = "Hide protection user flash area start."]
        #[must_use]
        #[inline(always)]
        pub const fn hdp_area_start(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Hide protection user flash area start."]
        #[inline(always)]
        pub const fn set_hdp_area_start(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Hide protection user flash area end."]
        #[must_use]
        #[inline(always)]
        pub const fn hdp_area_end(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Hide protection user flash area end."]
        #[inline(always)]
        pub const fn set_hdp_area_end(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Hdpsr {
        #[inline(always)]
        fn default() -> Hdpsr {
            Hdpsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hdpsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hdpsr")
                .field("hdp_area_start", &self.hdp_area_start())
                .field("hdp_area_end", &self.hdp_area_end())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hdpsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hdpsr {{ hdp_area_start: {=u16:?}, hdp_area_end: {=u16:?} }}",
                self.hdp_area_start(),
                self.hdp_area_end()
            )
        }
    }
    #[doc = "FLASH interrupt clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Icr(pub u32);
    impl Icr {
        #[doc = "End-of-program flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn clr_eop(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "End-of-program flag clear."]
        #[inline(always)]
        pub const fn set_clr_eop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Write protection error flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn clr_wrperr(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Write protection error flag clear."]
        #[inline(always)]
        pub const fn set_clr_wrperr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Programming sequence error flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn clr_pgserr(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Programming sequence error flag clear."]
        #[inline(always)]
        pub const fn set_clr_pgserr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Strobe error flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn clr_strberr(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Strobe error flag clear."]
        #[inline(always)]
        pub const fn set_clr_strberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Option byte loading error flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn clr_oblerr(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Option byte loading error flag clear."]
        #[inline(always)]
        pub const fn set_clr_oblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Inconsistency error flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn clr_incerr(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Inconsistency error flag clear."]
        #[inline(always)]
        pub const fn set_clr_incerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Read security error flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn clr_rdserr(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Read security error flag clear."]
        #[inline(always)]
        pub const fn set_clr_rdserr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "ECC single error flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn clr_sneccerr(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "ECC single error flag clear."]
        #[inline(always)]
        pub const fn set_clr_sneccerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "ECC double error flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn clr_dbeccerr(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "ECC double error flag clear."]
        #[inline(always)]
        pub const fn set_clr_dbeccerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "CRC end flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn clr_crcend(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "CRC end flag clear."]
        #[inline(always)]
        pub const fn set_clr_crcend(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "CRC error flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn clr_crcrderr(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "CRC error flag clear."]
        #[inline(always)]
        pub const fn set_clr_crcrderr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("clr_eop", &self.clr_eop())
                .field("clr_wrperr", &self.clr_wrperr())
                .field("clr_pgserr", &self.clr_pgserr())
                .field("clr_strberr", &self.clr_strberr())
                .field("clr_oblerr", &self.clr_oblerr())
                .field("clr_incerr", &self.clr_incerr())
                .field("clr_rdserr", &self.clr_rdserr())
                .field("clr_sneccerr", &self.clr_sneccerr())
                .field("clr_dbeccerr", &self.clr_dbeccerr())
                .field("clr_crcend", &self.clr_crcend())
                .field("clr_crcrderr", &self.clr_crcrderr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Icr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Icr {{ clr_eop: {=bool:?}, clr_wrperr: {=bool:?}, clr_pgserr: {=bool:?}, clr_strberr: {=bool:?}, clr_oblerr: {=bool:?}, clr_incerr: {=bool:?}, clr_rdserr: {=bool:?}, clr_sneccerr: {=bool:?}, clr_dbeccerr: {=bool:?}, clr_crcend: {=bool:?}, clr_crcrderr: {=bool:?} }}",
                self.clr_eop(),
                self.clr_wrperr(),
                self.clr_pgserr(),
                self.clr_strberr(),
                self.clr_oblerr(),
                self.clr_incerr(),
                self.clr_rdserr(),
                self.clr_sneccerr(),
                self.clr_dbeccerr(),
                self.clr_crcend(),
                self.clr_crcrderr()
            )
        }
    }
    #[doc = "FLASH interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ier(pub u32);
    impl Ier {
        #[doc = "End-of-program interrupt control bit."]
        #[must_use]
        #[inline(always)]
        pub const fn eopie(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "End-of-program interrupt control bit."]
        #[inline(always)]
        pub const fn set_eopie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Write protection error interrupt enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn wrperrie(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Write protection error interrupt enable bit."]
        #[inline(always)]
        pub const fn set_wrperrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Programming sequence error interrupt enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn pgserrie(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Programming sequence error interrupt enable bit."]
        #[inline(always)]
        pub const fn set_pgserrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Strobe error interrupt enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn strberrie(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Strobe error interrupt enable bit."]
        #[inline(always)]
        pub const fn set_strberrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Option byte loading error interrupt enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn oblerrie(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Option byte loading error interrupt enable bit."]
        #[inline(always)]
        pub const fn set_oblerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Inconsistency error interrupt enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn incerrie(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Inconsistency error interrupt enable bit."]
        #[inline(always)]
        pub const fn set_incerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Read security error interrupt enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn rdserrie(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Read security error interrupt enable bit."]
        #[inline(always)]
        pub const fn set_rdserrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "ECC single correction error interrupt enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn sneccerrie(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "ECC single correction error interrupt enable bit."]
        #[inline(always)]
        pub const fn set_sneccerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "ECC double detection error interrupt enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn dbeccerrie(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "ECC double detection error interrupt enable bit."]
        #[inline(always)]
        pub const fn set_dbeccerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "CRC end of calculation interrupt enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn crcendie(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "CRC end of calculation interrupt enable bit."]
        #[inline(always)]
        pub const fn set_crcendie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "CRC read error interrupt enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn crcrderrie(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "CRC read error interrupt enable bit."]
        #[inline(always)]
        pub const fn set_crcrderrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("eopie", &self.eopie())
                .field("wrperrie", &self.wrperrie())
                .field("pgserrie", &self.pgserrie())
                .field("strberrie", &self.strberrie())
                .field("oblerrie", &self.oblerrie())
                .field("incerrie", &self.incerrie())
                .field("rdserrie", &self.rdserrie())
                .field("sneccerrie", &self.sneccerrie())
                .field("dbeccerrie", &self.dbeccerrie())
                .field("crcendie", &self.crcendie())
                .field("crcrderrie", &self.crcrderrie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ier {{ eopie: {=bool:?}, wrperrie: {=bool:?}, pgserrie: {=bool:?}, strberrie: {=bool:?}, oblerrie: {=bool:?}, incerrie: {=bool:?}, rdserrie: {=bool:?}, sneccerrie: {=bool:?}, dbeccerrie: {=bool:?}, crcendie: {=bool:?}, crcrderrie: {=bool:?} }}",
                self.eopie(),
                self.wrperrie(),
                self.pgserrie(),
                self.strberrie(),
                self.oblerrie(),
                self.incerrie(),
                self.rdserrie(),
                self.sneccerrie(),
                self.dbeccerrie(),
                self.crcendie(),
                self.crcrderrie()
            )
        }
    }
    #[doc = "FLASH interrupt status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Isr(pub u32);
    impl Isr {
        #[doc = "End-of-program flag."]
        #[must_use]
        #[inline(always)]
        pub const fn eop(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "End-of-program flag."]
        #[inline(always)]
        pub const fn set_eop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Write protection error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn wrperr(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Write protection error flag."]
        #[inline(always)]
        pub const fn set_wrperr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Programming sequence error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn pgserr(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Programming sequence error flag."]
        #[inline(always)]
        pub const fn set_pgserr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Strobe error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn strberr(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Strobe error flag."]
        #[inline(always)]
        pub const fn set_strberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Option byte loading error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn oblerr(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Option byte loading error flag."]
        #[inline(always)]
        pub const fn set_oblerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Inconsistency error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn incerr(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Inconsistency error flag."]
        #[inline(always)]
        pub const fn set_incerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Read security error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn rdserr(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Read security error flag."]
        #[inline(always)]
        pub const fn set_rdserr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "ECC single error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn sneccerr(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "ECC single error flag."]
        #[inline(always)]
        pub const fn set_sneccerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "ECC double error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn dbeccerr(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "ECC double error flag."]
        #[inline(always)]
        pub const fn set_dbeccerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "CRC end flag."]
        #[must_use]
        #[inline(always)]
        pub const fn crcend(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "CRC end flag."]
        #[inline(always)]
        pub const fn set_crcend(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "CRC read error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn crcrderr(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "CRC read error flag."]
        #[inline(always)]
        pub const fn set_crcrderr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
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
                .field("eop", &self.eop())
                .field("wrperr", &self.wrperr())
                .field("pgserr", &self.pgserr())
                .field("strberr", &self.strberr())
                .field("oblerr", &self.oblerr())
                .field("incerr", &self.incerr())
                .field("rdserr", &self.rdserr())
                .field("sneccerr", &self.sneccerr())
                .field("dbeccerr", &self.dbeccerr())
                .field("crcend", &self.crcend())
                .field("crcrderr", &self.crcrderr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Isr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Isr {{ eop: {=bool:?}, wrperr: {=bool:?}, pgserr: {=bool:?}, strberr: {=bool:?}, oblerr: {=bool:?}, incerr: {=bool:?}, rdserr: {=bool:?}, sneccerr: {=bool:?}, dbeccerr: {=bool:?}, crcend: {=bool:?}, crcrderr: {=bool:?} }}",
                self.eop(),
                self.wrperr(),
                self.pgserr(),
                self.strberr(),
                self.oblerr(),
                self.incerr(),
                self.rdserr(),
                self.sneccerr(),
                self.dbeccerr(),
                self.crcend(),
                self.crcrderr()
            )
        }
    }
    #[doc = "FLASH non-volatile status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Nvsr(pub u32);
    impl Nvsr {
        #[doc = "Non-volatile state."]
        #[must_use]
        #[inline(always)]
        pub const fn nvstate(&self) -> super::vals::Nvstate {
            let val = (self.0 >> 0usize) & 0xff;
            super::vals::Nvstate::from_bits(val as u8)
        }
        #[doc = "Non-volatile state."]
        #[inline(always)]
        pub const fn set_nvstate(&mut self, val: super::vals::Nvstate) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Nvsr {
        #[inline(always)]
        fn default() -> Nvsr {
            Nvsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Nvsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Nvsr").field("nvstate", &self.nvstate()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Nvsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Nvsr {{ nvstate: {:?} }}", self.nvstate())
        }
    }
    #[doc = "FLASH option byte key clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Obkclr(pub u32);
    impl Obkclr {
        #[doc = "Erase option byte key n."]
        #[must_use]
        #[inline(always)]
        pub const fn ekey(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Erase option byte key n."]
        #[inline(always)]
        pub const fn set_ekey(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Obkclr {
        #[inline(always)]
        fn default() -> Obkclr {
            Obkclr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Obkclr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Obkclr")
                .field("ekey[0]", &self.ekey(0usize))
                .field("ekey[1]", &self.ekey(1usize))
                .field("ekey[2]", &self.ekey(2usize))
                .field("ekey[3]", &self.ekey(3usize))
                .field("ekey[4]", &self.ekey(4usize))
                .field("ekey[5]", &self.ekey(5usize))
                .field("ekey[6]", &self.ekey(6usize))
                .field("ekey[7]", &self.ekey(7usize))
                .field("ekey[8]", &self.ekey(8usize))
                .field("ekey[9]", &self.ekey(9usize))
                .field("ekey[10]", &self.ekey(10usize))
                .field("ekey[11]", &self.ekey(11usize))
                .field("ekey[12]", &self.ekey(12usize))
                .field("ekey[13]", &self.ekey(13usize))
                .field("ekey[14]", &self.ekey(14usize))
                .field("ekey[15]", &self.ekey(15usize))
                .field("ekey[16]", &self.ekey(16usize))
                .field("ekey[17]", &self.ekey(17usize))
                .field("ekey[18]", &self.ekey(18usize))
                .field("ekey[19]", &self.ekey(19usize))
                .field("ekey[20]", &self.ekey(20usize))
                .field("ekey[21]", &self.ekey(21usize))
                .field("ekey[22]", &self.ekey(22usize))
                .field("ekey[23]", &self.ekey(23usize))
                .field("ekey[24]", &self.ekey(24usize))
                .field("ekey[25]", &self.ekey(25usize))
                .field("ekey[26]", &self.ekey(26usize))
                .field("ekey[27]", &self.ekey(27usize))
                .field("ekey[28]", &self.ekey(28usize))
                .field("ekey[29]", &self.ekey(29usize))
                .field("ekey[30]", &self.ekey(30usize))
                .field("ekey[31]", &self.ekey(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Obkclr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Obkclr {{ ekey[0]: {=bool:?}, ekey[1]: {=bool:?}, ekey[2]: {=bool:?}, ekey[3]: {=bool:?}, ekey[4]: {=bool:?}, ekey[5]: {=bool:?}, ekey[6]: {=bool:?}, ekey[7]: {=bool:?}, ekey[8]: {=bool:?}, ekey[9]: {=bool:?}, ekey[10]: {=bool:?}, ekey[11]: {=bool:?}, ekey[12]: {=bool:?}, ekey[13]: {=bool:?}, ekey[14]: {=bool:?}, ekey[15]: {=bool:?}, ekey[16]: {=bool:?}, ekey[17]: {=bool:?}, ekey[18]: {=bool:?}, ekey[19]: {=bool:?}, ekey[20]: {=bool:?}, ekey[21]: {=bool:?}, ekey[22]: {=bool:?}, ekey[23]: {=bool:?}, ekey[24]: {=bool:?}, ekey[25]: {=bool:?}, ekey[26]: {=bool:?}, ekey[27]: {=bool:?}, ekey[28]: {=bool:?}, ekey[29]: {=bool:?}, ekey[30]: {=bool:?}, ekey[31]: {=bool:?} }}",
                self.ekey(0usize),
                self.ekey(1usize),
                self.ekey(2usize),
                self.ekey(3usize),
                self.ekey(4usize),
                self.ekey(5usize),
                self.ekey(6usize),
                self.ekey(7usize),
                self.ekey(8usize),
                self.ekey(9usize),
                self.ekey(10usize),
                self.ekey(11usize),
                self.ekey(12usize),
                self.ekey(13usize),
                self.ekey(14usize),
                self.ekey(15usize),
                self.ekey(16usize),
                self.ekey(17usize),
                self.ekey(18usize),
                self.ekey(19usize),
                self.ekey(20usize),
                self.ekey(21usize),
                self.ekey(22usize),
                self.ekey(23usize),
                self.ekey(24usize),
                self.ekey(25usize),
                self.ekey(26usize),
                self.ekey(27usize),
                self.ekey(28usize),
                self.ekey(29usize),
                self.ekey(30usize),
                self.ekey(31usize)
            )
        }
    }
    #[doc = "FLASH option byte key control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Obkcr(pub u32);
    impl Obkcr {
        #[doc = "Option byte key index."]
        #[must_use]
        #[inline(always)]
        pub const fn obkindex(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x1f;
            val as u8
        }
        #[doc = "Option byte key index."]
        #[inline(always)]
        pub const fn set_obkindex(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
        }
        #[doc = "Next key level."]
        #[must_use]
        #[inline(always)]
        pub const fn nextkl(&self) -> super::vals::Nextkl {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Nextkl::from_bits(val as u8)
        }
        #[doc = "Next key level."]
        #[inline(always)]
        pub const fn set_nextkl(&mut self, val: super::vals::Nextkl) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "Key erase."]
        #[must_use]
        #[inline(always)]
        pub const fn keyerase(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Key erase."]
        #[inline(always)]
        pub const fn set_keyerase(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Key program."]
        #[must_use]
        #[inline(always)]
        pub const fn keyprog(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Key program."]
        #[inline(always)]
        pub const fn set_keyprog(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Key option start."]
        #[must_use]
        #[inline(always)]
        pub const fn keystart(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Key option start."]
        #[inline(always)]
        pub const fn set_keystart(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Obkcr {
        #[inline(always)]
        fn default() -> Obkcr {
            Obkcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Obkcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Obkcr")
                .field("obkindex", &self.obkindex())
                .field("nextkl", &self.nextkl())
                .field("keyerase", &self.keyerase())
                .field("keyprog", &self.keyprog())
                .field("keystart", &self.keystart())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Obkcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Obkcr {{ obkindex: {=u8:?}, nextkl: {:?}, keyerase: {=bool:?}, keyprog: {=bool:?}, keystart: {=bool:?} }}",
                self.obkindex(),
                self.nextkl(),
                self.keyerase(),
                self.keyprog(),
                self.keystart()
            )
        }
    }
    #[doc = "FLASH option byte word 1 status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Obw1sr(pub u32);
    impl Obw1sr {
        #[doc = "Brownout level."]
        #[must_use]
        #[inline(always)]
        pub const fn bor_lev(&self) -> super::vals::BorLev {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::BorLev::from_bits(val as u8)
        }
        #[doc = "Brownout level."]
        #[inline(always)]
        pub const fn set_bor_lev(&mut self, val: super::vals::BorLev) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "Independent watchdog control (0: controlled by hardware, 1: controlled by software)."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdg_sw(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Independent watchdog control (0: controlled by hardware, 1: controlled by software)."]
        #[inline(always)]
        pub const fn set_iwdg_sw(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Reset on stop mode."]
        #[must_use]
        #[inline(always)]
        pub const fn nrst_stop(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Reset on stop mode."]
        #[inline(always)]
        pub const fn set_nrst_stop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Reset on standby mode."]
        #[must_use]
        #[inline(always)]
        pub const fn nrst_stby(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Reset on standby mode."]
        #[inline(always)]
        pub const fn set_nrst_stby(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "ECC on SRAM."]
        #[must_use]
        #[inline(always)]
        pub const fn ecc_on_sram(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "ECC on SRAM."]
        #[inline(always)]
        pub const fn set_ecc_on_sram(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "IWDG stop mode freeze."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdg_fz_stop(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "IWDG stop mode freeze."]
        #[inline(always)]
        pub const fn set_iwdg_fz_stop(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "IWDG standby mode freeze."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdg_fz_sdby(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "IWDG standby mode freeze."]
        #[inline(always)]
        pub const fn set_iwdg_fz_sdby(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "I/O high-speed at low-voltage."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio_hslv(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "I/O high-speed at low-voltage."]
        #[inline(always)]
        pub const fn set_vddio_hslv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Bank swapping."]
        #[must_use]
        #[inline(always)]
        pub const fn swap_bank(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Bank swapping."]
        #[inline(always)]
        pub const fn set_swap_bank(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Obw1sr {
        #[inline(always)]
        fn default() -> Obw1sr {
            Obw1sr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Obw1sr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Obw1sr")
                .field("bor_lev", &self.bor_lev())
                .field("iwdg_sw", &self.iwdg_sw())
                .field("nrst_stop", &self.nrst_stop())
                .field("nrst_stby", &self.nrst_stby())
                .field("ecc_on_sram", &self.ecc_on_sram())
                .field("iwdg_fz_stop", &self.iwdg_fz_stop())
                .field("iwdg_fz_sdby", &self.iwdg_fz_sdby())
                .field("vddio_hslv", &self.vddio_hslv())
                .field("swap_bank", &self.swap_bank())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Obw1sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Obw1sr {{ bor_lev: {:?}, iwdg_sw: {=bool:?}, nrst_stop: {=bool:?}, nrst_stby: {=bool:?}, ecc_on_sram: {=bool:?}, iwdg_fz_stop: {=bool:?}, iwdg_fz_sdby: {=bool:?}, vddio_hslv: {=bool:?}, swap_bank: {=bool:?} }}",
                self.bor_lev(),
                self.iwdg_sw(),
                self.nrst_stop(),
                self.nrst_stby(),
                self.ecc_on_sram(),
                self.iwdg_fz_stop(),
                self.iwdg_fz_sdby(),
                self.vddio_hslv(),
                self.swap_bank()
            )
        }
    }
    #[doc = "FLASH options control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Optcr(pub u32);
    impl Optcr {
        #[doc = "Options lock."]
        #[must_use]
        #[inline(always)]
        pub const fn optlock(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Options lock."]
        #[inline(always)]
        pub const fn set_optlock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Options update start."]
        #[must_use]
        #[inline(always)]
        pub const fn optstrt(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Options update start."]
        #[inline(always)]
        pub const fn set_optstrt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Option byte key error interrupt enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn obkerrie(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Option byte key error interrupt enable bit."]
        #[inline(always)]
        pub const fn set_obkerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Option byte change error interrupt enable bit."]
        #[must_use]
        #[inline(always)]
        pub const fn opterrie(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Option byte change error interrupt enable bit."]
        #[inline(always)]
        pub const fn set_opterrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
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
                .field("obkerrie", &self.obkerrie())
                .field("opterrie", &self.opterrie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Optcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Optcr {{ optlock: {=bool:?}, optstrt: {=bool:?}, obkerrie: {=bool:?}, opterrie: {=bool:?} }}",
                self.optlock(),
                self.optstrt(),
                self.obkerrie(),
                self.opterrie()
            )
        }
    }
    #[doc = "FLASH options interrupt clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Opticr(pub u32);
    impl Opticr {
        #[doc = "Option byte key error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn clr_obkerrf(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Option byte key error flag."]
        #[inline(always)]
        pub const fn set_clr_obkerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Option byte change error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn clr_opterrf(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Option byte change error flag."]
        #[inline(always)]
        pub const fn set_clr_opterrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Opticr {
        #[inline(always)]
        fn default() -> Opticr {
            Opticr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Opticr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Opticr")
                .field("clr_obkerrf", &self.clr_obkerrf())
                .field("clr_opterrf", &self.clr_opterrf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Opticr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Opticr {{ clr_obkerrf: {=bool:?}, clr_opterrf: {=bool:?} }}",
                self.clr_obkerrf(),
                self.clr_opterrf()
            )
        }
    }
    #[doc = "FLASH options interrupt status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Optisr(pub u32);
    impl Optisr {
        #[doc = "Option byte key error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn obkerrf(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Option byte key error flag."]
        #[inline(always)]
        pub const fn set_obkerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Option byte change error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn opterrf(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Option byte change error flag."]
        #[inline(always)]
        pub const fn set_opterrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Optisr {
        #[inline(always)]
        fn default() -> Optisr {
            Optisr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Optisr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Optisr")
                .field("obkerrf", &self.obkerrf())
                .field("opterrf", &self.opterrf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Optisr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Optisr {{ obkerrf: {=bool:?}, opterrf: {=bool:?} }}",
                self.obkerrf(),
                self.opterrf()
            )
        }
    }
    #[doc = "FLASH OTP lock status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Otplsr(pub u32);
    impl Otplsr {
        #[doc = "OTP block lock (1: the OTP block is locked against programming)."]
        #[must_use]
        #[inline(always)]
        pub const fn otpl(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "OTP block lock (1: the OTP block is locked against programming)."]
        #[inline(always)]
        pub const fn set_otpl(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Otplsr {
        #[inline(always)]
        fn default() -> Otplsr {
            Otplsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Otplsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Otplsr")
                .field("otpl[0]", &self.otpl(0usize))
                .field("otpl[1]", &self.otpl(1usize))
                .field("otpl[2]", &self.otpl(2usize))
                .field("otpl[3]", &self.otpl(3usize))
                .field("otpl[4]", &self.otpl(4usize))
                .field("otpl[5]", &self.otpl(5usize))
                .field("otpl[6]", &self.otpl(6usize))
                .field("otpl[7]", &self.otpl(7usize))
                .field("otpl[8]", &self.otpl(8usize))
                .field("otpl[9]", &self.otpl(9usize))
                .field("otpl[10]", &self.otpl(10usize))
                .field("otpl[11]", &self.otpl(11usize))
                .field("otpl[12]", &self.otpl(12usize))
                .field("otpl[13]", &self.otpl(13usize))
                .field("otpl[14]", &self.otpl(14usize))
                .field("otpl[15]", &self.otpl(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Otplsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Otplsr {{ otpl[0]: {=bool:?}, otpl[1]: {=bool:?}, otpl[2]: {=bool:?}, otpl[3]: {=bool:?}, otpl[4]: {=bool:?}, otpl[5]: {=bool:?}, otpl[6]: {=bool:?}, otpl[7]: {=bool:?}, otpl[8]: {=bool:?}, otpl[9]: {=bool:?}, otpl[10]: {=bool:?}, otpl[11]: {=bool:?}, otpl[12]: {=bool:?}, otpl[13]: {=bool:?}, otpl[14]: {=bool:?}, otpl[15]: {=bool:?} }}",
                self.otpl(0usize),
                self.otpl(1usize),
                self.otpl(2usize),
                self.otpl(3usize),
                self.otpl(4usize),
                self.otpl(5usize),
                self.otpl(6usize),
                self.otpl(7usize),
                self.otpl(8usize),
                self.otpl(9usize),
                self.otpl(10usize),
                self.otpl(11usize),
                self.otpl(12usize),
                self.otpl(13usize),
                self.otpl(14usize),
                self.otpl(15usize)
            )
        }
    }
    #[doc = "FLASH RoT status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rotsr(pub u32);
    impl Rotsr {
        #[doc = "OEM provisioned device."]
        #[must_use]
        #[inline(always)]
        pub const fn oem_provd(&self) -> super::vals::OemProvd {
            let val = (self.0 >> 0usize) & 0xff;
            super::vals::OemProvd::from_bits(val as u8)
        }
        #[doc = "OEM provisioned device."]
        #[inline(always)]
        pub const fn set_oem_provd(&mut self, val: super::vals::OemProvd) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u32) & 0xff) << 0usize);
        }
        #[doc = "Debug authentication method."]
        #[must_use]
        #[inline(always)]
        pub const fn dbg_auth(&self) -> super::vals::DbgAuth {
            let val = (self.0 >> 8usize) & 0xff;
            super::vals::DbgAuth::from_bits(val as u8)
        }
        #[doc = "Debug authentication method."]
        #[inline(always)]
        pub const fn set_dbg_auth(&mut self, val: super::vals::DbgAuth) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val.to_bits() as u32) & 0xff) << 8usize);
        }
        #[doc = "boot lock."]
        #[must_use]
        #[inline(always)]
        pub const fn boot_lock(&self) -> super::vals::BootLock {
            let val = (self.0 >> 24usize) & 0xff;
            super::vals::BootLock::from_bits(val as u8)
        }
        #[doc = "boot lock."]
        #[inline(always)]
        pub const fn set_boot_lock(&mut self, val: super::vals::BootLock) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val.to_bits() as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Rotsr {
        #[inline(always)]
        fn default() -> Rotsr {
            Rotsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rotsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rotsr")
                .field("oem_provd", &self.oem_provd())
                .field("dbg_auth", &self.dbg_auth())
                .field("boot_lock", &self.boot_lock())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rotsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rotsr {{ oem_provd: {:?}, dbg_auth: {:?}, boot_lock: {:?} }}",
                self.oem_provd(),
                self.dbg_auth(),
                self.boot_lock()
            )
        }
    }
    #[doc = "FLASH status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "Busy flag."]
        #[must_use]
        #[inline(always)]
        pub const fn bsy(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Busy flag."]
        #[inline(always)]
        pub const fn set_bsy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Write buffer not empty flag."]
        #[must_use]
        #[inline(always)]
        pub const fn wbne(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Write buffer not empty flag."]
        #[inline(always)]
        pub const fn set_wbne(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Wait queue flag."]
        #[must_use]
        #[inline(always)]
        pub const fn qw(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Wait queue flag."]
        #[inline(always)]
        pub const fn set_qw(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "CRC busy flag."]
        #[must_use]
        #[inline(always)]
        pub const fn crc_busy(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "CRC busy flag."]
        #[inline(always)]
        pub const fn set_crc_busy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Is a program."]
        #[must_use]
        #[inline(always)]
        pub const fn is_program(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Is a program."]
        #[inline(always)]
        pub const fn set_is_program(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Is an erase."]
        #[must_use]
        #[inline(always)]
        pub const fn is_erase(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Is an erase."]
        #[inline(always)]
        pub const fn set_is_erase(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Is an option change."]
        #[must_use]
        #[inline(always)]
        pub const fn is_optchange(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Is an option change."]
        #[inline(always)]
        pub const fn set_is_optchange(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Swapped bank."]
        #[must_use]
        #[inline(always)]
        pub const fn swap_bank(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Swapped bank."]
        #[inline(always)]
        pub const fn set_swap_bank(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
                .field("is_program", &self.is_program())
                .field("is_erase", &self.is_erase())
                .field("is_optchange", &self.is_optchange())
                .field("swap_bank", &self.swap_bank())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ bsy: {=bool:?}, wbne: {=bool:?}, qw: {=bool:?}, crc_busy: {=bool:?}, is_program: {=bool:?}, is_erase: {=bool:?}, is_optchange: {=bool:?}, swap_bank: {=bool:?} }}",
                self.bsy(),
                self.wbne(),
                self.qw(),
                self.crc_busy(),
                self.is_program(),
                self.is_erase(),
                self.is_optchange(),
                self.swap_bank()
            )
        }
    }
    #[doc = "FLASH write protection status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wrpsr(pub u32);
    impl Wrpsr {
        #[doc = "Sector group write protection (0: write protected, 1: not write protected)."]
        #[must_use]
        #[inline(always)]
        pub const fn wrpsg(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Sector group write protection (0: write protected, 1: not write protected)."]
        #[inline(always)]
        pub const fn set_wrpsg(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Wrpsr {
        #[inline(always)]
        fn default() -> Wrpsr {
            Wrpsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wrpsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wrpsr")
                .field("wrpsg[0]", &self.wrpsg(0usize))
                .field("wrpsg[1]", &self.wrpsg(1usize))
                .field("wrpsg[2]", &self.wrpsg(2usize))
                .field("wrpsg[3]", &self.wrpsg(3usize))
                .field("wrpsg[4]", &self.wrpsg(4usize))
                .field("wrpsg[5]", &self.wrpsg(5usize))
                .field("wrpsg[6]", &self.wrpsg(6usize))
                .field("wrpsg[7]", &self.wrpsg(7usize))
                .field("wrpsg[8]", &self.wrpsg(8usize))
                .field("wrpsg[9]", &self.wrpsg(9usize))
                .field("wrpsg[10]", &self.wrpsg(10usize))
                .field("wrpsg[11]", &self.wrpsg(11usize))
                .field("wrpsg[12]", &self.wrpsg(12usize))
                .field("wrpsg[13]", &self.wrpsg(13usize))
                .field("wrpsg[14]", &self.wrpsg(14usize))
                .field("wrpsg[15]", &self.wrpsg(15usize))
                .field("wrpsg[16]", &self.wrpsg(16usize))
                .field("wrpsg[17]", &self.wrpsg(17usize))
                .field("wrpsg[18]", &self.wrpsg(18usize))
                .field("wrpsg[19]", &self.wrpsg(19usize))
                .field("wrpsg[20]", &self.wrpsg(20usize))
                .field("wrpsg[21]", &self.wrpsg(21usize))
                .field("wrpsg[22]", &self.wrpsg(22usize))
                .field("wrpsg[23]", &self.wrpsg(23usize))
                .field("wrpsg[24]", &self.wrpsg(24usize))
                .field("wrpsg[25]", &self.wrpsg(25usize))
                .field("wrpsg[26]", &self.wrpsg(26usize))
                .field("wrpsg[27]", &self.wrpsg(27usize))
                .field("wrpsg[28]", &self.wrpsg(28usize))
                .field("wrpsg[29]", &self.wrpsg(29usize))
                .field("wrpsg[30]", &self.wrpsg(30usize))
                .field("wrpsg[31]", &self.wrpsg(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wrpsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wrpsr {{ wrpsg[0]: {=bool:?}, wrpsg[1]: {=bool:?}, wrpsg[2]: {=bool:?}, wrpsg[3]: {=bool:?}, wrpsg[4]: {=bool:?}, wrpsg[5]: {=bool:?}, wrpsg[6]: {=bool:?}, wrpsg[7]: {=bool:?}, wrpsg[8]: {=bool:?}, wrpsg[9]: {=bool:?}, wrpsg[10]: {=bool:?}, wrpsg[11]: {=bool:?}, wrpsg[12]: {=bool:?}, wrpsg[13]: {=bool:?}, wrpsg[14]: {=bool:?}, wrpsg[15]: {=bool:?}, wrpsg[16]: {=bool:?}, wrpsg[17]: {=bool:?}, wrpsg[18]: {=bool:?}, wrpsg[19]: {=bool:?}, wrpsg[20]: {=bool:?}, wrpsg[21]: {=bool:?}, wrpsg[22]: {=bool:?}, wrpsg[23]: {=bool:?}, wrpsg[24]: {=bool:?}, wrpsg[25]: {=bool:?}, wrpsg[26]: {=bool:?}, wrpsg[27]: {=bool:?}, wrpsg[28]: {=bool:?}, wrpsg[29]: {=bool:?}, wrpsg[30]: {=bool:?}, wrpsg[31]: {=bool:?} }}",
                self.wrpsg(0usize),
                self.wrpsg(1usize),
                self.wrpsg(2usize),
                self.wrpsg(3usize),
                self.wrpsg(4usize),
                self.wrpsg(5usize),
                self.wrpsg(6usize),
                self.wrpsg(7usize),
                self.wrpsg(8usize),
                self.wrpsg(9usize),
                self.wrpsg(10usize),
                self.wrpsg(11usize),
                self.wrpsg(12usize),
                self.wrpsg(13usize),
                self.wrpsg(14usize),
                self.wrpsg(15usize),
                self.wrpsg(16usize),
                self.wrpsg(17usize),
                self.wrpsg(18usize),
                self.wrpsg(19usize),
                self.wrpsg(20usize),
                self.wrpsg(21usize),
                self.wrpsg(22usize),
                self.wrpsg(23usize),
                self.wrpsg(24usize),
                self.wrpsg(25usize),
                self.wrpsg(26usize),
                self.wrpsg(27usize),
                self.wrpsg(28usize),
                self.wrpsg(29usize),
                self.wrpsg(30usize),
                self.wrpsg(31usize)
            )
        }
    }
}
pub mod vals {
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct BootLock(u8);
    impl BootLock {
        #[doc = "Change to the SWAP_BANK option bit is allowed."]
        pub const Unlocked: Self = Self(0x6a);
        #[doc = "Change to the SWAP_BANK option bit is always ignored (default)."]
        pub const Locked: Self = Self(0xb4);
    }
    impl BootLock {
        pub const fn from_bits(val: u8) -> BootLock {
            Self(val & 0xff)
        }
        pub const fn to_bits(self) -> u8 {
            self.0
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for BootLock {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x6a => f.write_str("Unlocked"),
                0xb4 => f.write_str("Locked"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for BootLock {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x6a => defmt::write!(f, "Unlocked"),
                0xb4 => defmt::write!(f, "Locked"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u8> for BootLock {
        #[inline(always)]
        fn from(val: u8) -> BootLock {
            BootLock::from_bits(val)
        }
    }
    impl From<BootLock> for u8 {
        #[inline(always)]
        fn from(val: BootLock) -> u8 {
            BootLock::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum BorLev {
        #[doc = "BOR off, POR/PDR reset threshold level is applied."]
        Disabled = 0x0,
        #[doc = "BOR level 1, the threshold level is low (around 2.1 V)."]
        Level1 = 0x01,
        #[doc = "BOR level 2, the threshold level is medium (around 2.4 V)."]
        Level2 = 0x02,
        #[doc = "BOR level 3, the threshold level is high (around 2.7 V)."]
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
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct DbgAuth(u8);
    impl DbgAuth {
        #[doc = "No debug out of reset, regression with password (Closed device)."]
        pub const NoDebugPassword: Self = Self(0x6f);
        #[doc = "No debug allowed, regression with password (Closed device)."]
        pub const Password: Self = Self(0x8a);
        #[doc = "No debug allowed, no regression (Locked device, default)."]
        pub const Locked: Self = Self(0xb4);
    }
    impl DbgAuth {
        pub const fn from_bits(val: u8) -> DbgAuth {
            Self(val & 0xff)
        }
        pub const fn to_bits(self) -> u8 {
            self.0
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for DbgAuth {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x6f => f.write_str("NoDebugPassword"),
                0x8a => f.write_str("Password"),
                0xb4 => f.write_str("Locked"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for DbgAuth {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x6f => defmt::write!(f, "NoDebugPassword"),
                0x8a => defmt::write!(f, "Password"),
                0xb4 => defmt::write!(f, "Locked"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u8> for DbgAuth {
        #[inline(always)]
        fn from(val: u8) -> DbgAuth {
            DbgAuth::from_bits(val)
        }
    }
    impl From<DbgAuth> for u8 {
        #[inline(always)]
        fn from(val: DbgAuth) -> u8 {
            DbgAuth::to_bits(val)
        }
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct HdpextAccdis(u8);
    impl HdpextAccdis {
        #[doc = "HDP extension area is active, and can be increased (not decreased) with HDP_AREA_EXT."]
        pub const Active: Self = Self(0x5c);
        #[doc = "HDP extension area is not active and can be configured with HDP_AREA_EXT."]
        pub const Inactive: Self = Self(0xa3);
    }
    impl HdpextAccdis {
        pub const fn from_bits(val: u8) -> HdpextAccdis {
            Self(val & 0xff)
        }
        pub const fn to_bits(self) -> u8 {
            self.0
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HdpextAccdis {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x5c => f.write_str("Active"),
                0xa3 => f.write_str("Inactive"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HdpextAccdis {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x5c => defmt::write!(f, "Active"),
                0xa3 => defmt::write!(f, "Inactive"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u8> for HdpextAccdis {
        #[inline(always)]
        fn from(val: u8) -> HdpextAccdis {
            HdpextAccdis::from_bits(val)
        }
    }
    impl From<HdpextAccdis> for u8 {
        #[inline(always)]
        fn from(val: HdpextAccdis) -> u8 {
            HdpextAccdis::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Nextkl {
        #[doc = "OBKINDEX represents the index of the option byte key stored for the hide protection level indicated in SBS_HDPLSR."]
        Plus0 = 0x0,
        #[doc = "OBKINDEX represents the index of the option byte key stored for the hide protection level indicated in SBS_HDPLSR plus one."]
        Plus1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Nextkl {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Nextkl {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Nextkl {
        #[inline(always)]
        fn from(val: u8) -> Nextkl {
            Nextkl::from_bits(val)
        }
    }
    impl From<Nextkl> for u8 {
        #[inline(always)]
        fn from(val: Nextkl) -> u8 {
            Nextkl::to_bits(val)
        }
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Nvstate(u8);
    impl Nvstate {
        #[doc = "CLOSED device (default)."]
        pub const Closed: Self = Self(0x51);
        #[doc = "OPEN device."]
        pub const Open: Self = Self(0xb4);
    }
    impl Nvstate {
        pub const fn from_bits(val: u8) -> Nvstate {
            Self(val & 0xff)
        }
        pub const fn to_bits(self) -> u8 {
            self.0
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Nvstate {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x51 => f.write_str("Closed"),
                0xb4 => f.write_str("Open"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Nvstate {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x51 => defmt::write!(f, "Closed"),
                0xb4 => defmt::write!(f, "Open"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u8> for Nvstate {
        #[inline(always)]
        fn from(val: u8) -> Nvstate {
            Nvstate::from_bits(val)
        }
    }
    impl From<Nvstate> for u8 {
        #[inline(always)]
        fn from(val: Nvstate) -> u8 {
            Nvstate::to_bits(val)
        }
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct OemProvd(u8);
    impl OemProvd {
        #[doc = "Device is not provisioned by the OEM (default)."]
        pub const NotProvisioned: Self = Self(0x6a);
        #[doc = "Device has been provisioned by the OEM."]
        pub const Provisioned: Self = Self(0xb4);
    }
    impl OemProvd {
        pub const fn from_bits(val: u8) -> OemProvd {
            Self(val & 0xff)
        }
        pub const fn to_bits(self) -> u8 {
            self.0
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for OemProvd {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x6a => f.write_str("NotProvisioned"),
                0xb4 => f.write_str("Provisioned"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for OemProvd {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x6a => defmt::write!(f, "NotProvisioned"),
                0xb4 => defmt::write!(f, "Provisioned"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u8> for OemProvd {
        #[inline(always)]
        fn from(val: u8) -> OemProvd {
            OemProvd::from_bits(val)
        }
    }
    impl From<OemProvd> for u8 {
        #[inline(always)]
        fn from(val: OemProvd) -> u8 {
            OemProvd::to_bits(val)
        }
    }
}
