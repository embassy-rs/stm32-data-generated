#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "RCC address block description."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Rcc {
    ptr: *mut u8,
}
unsafe impl Send for Rcc {}
unsafe impl Sync for Rcc {}
impl Rcc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "CR register."]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Internal clock sources calibration register. Undocumented in RM0511 (0x04 reserved there), from the CMSIS header and SVD."]
    #[inline(always)]
    pub const fn icscr(self) -> crate::common::Reg<regs::Icscr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "CFGR register."]
    #[inline(always)]
    pub const fn cfgr(self) -> crate::common::Reg<regs::Cfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "CSSWCR register."]
    #[inline(always)]
    pub const fn csswcr(self) -> crate::common::Reg<regs::Csswcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "KRMR register."]
    #[inline(always)]
    pub const fn krmr(self) -> crate::common::Reg<regs::Krmr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "CIER register."]
    #[inline(always)]
    pub const fn cier(self) -> crate::common::Reg<regs::Cier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "CIFR register."]
    #[inline(always)]
    pub const fn cifr(self) -> crate::common::Reg<regs::Cifr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "CSCMDR register."]
    #[inline(always)]
    pub const fn cscmdr(self) -> crate::common::Reg<regs::Cscmdr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "AHBRSTR register."]
    #[inline(always)]
    pub const fn ahbrstr(self) -> crate::common::Reg<regs::Ahbrstr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "APB0RSTR register."]
    #[inline(always)]
    pub const fn apb0rstr(self) -> crate::common::Reg<regs::Apb0rstr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "APB1RSTR register."]
    #[inline(always)]
    pub const fn apb1rstr(self) -> crate::common::Reg<regs::Apb1rstr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "APB2RSTR register."]
    #[inline(always)]
    pub const fn apb2rstr(self) -> crate::common::Reg<regs::Apb2rstr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "AHBENR register."]
    #[inline(always)]
    pub const fn ahbenr(self) -> crate::common::Reg<regs::Ahbenr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "APB0ENR register."]
    #[inline(always)]
    pub const fn apb0enr(self) -> crate::common::Reg<regs::Apb0enr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "APB1ENR register."]
    #[inline(always)]
    pub const fn apb1enr(self) -> crate::common::Reg<regs::Apb1enr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "APB2ENR register."]
    #[inline(always)]
    pub const fn apb2enr(self) -> crate::common::Reg<regs::Apb2enr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "Clock debug register. Undocumented in RM0511 (0x64-0x90 reserved there), from the SVD."]
    #[inline(always)]
    pub const fn dbgr(self) -> crate::common::Reg<regs::Dbgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "CSR register."]
    #[inline(always)]
    pub const fn csr(self) -> crate::common::Reg<regs::Csr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x94usize) as _) }
    }
    #[doc = "RFSWHSECR register."]
    #[inline(always)]
    pub const fn rfswhsecr(self) -> crate::common::Reg<regs::Rfswhsecr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x98usize) as _) }
    }
    #[doc = "RFHSECR register."]
    #[inline(always)]
    pub const fn rfhsecr(self) -> crate::common::Reg<regs::Rfhsecr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x9cusize) as _) }
    }
    #[doc = "AHBSMENR register."]
    #[inline(always)]
    pub const fn ahbsmenr(self) -> crate::common::Reg<regs::Ahbsmenr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa0usize) as _) }
    }
    #[doc = "APB0SMENR register."]
    #[inline(always)]
    pub const fn apb0smenr(self) -> crate::common::Reg<regs::Apb0smenr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa4usize) as _) }
    }
    #[doc = "APB1SMENR register."]
    #[inline(always)]
    pub const fn apb1smenr(self) -> crate::common::Reg<regs::Apb1smenr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xa8usize) as _) }
    }
}
pub mod regs {
    #[doc = "AHBENR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ahbenr(pub u32);
    impl Ahbenr {
        #[doc = "DMA and DMAMUX enable Set and enable by software. 0: does not enable 1: enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dmaen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DMA and DMAMUX enable Set and enable by software. 0: does not enable 1: enable."]
        #[inline(always)]
        pub const fn set_dmaen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "GPIOA enable. It must be enabled by default."]
        #[must_use]
        #[inline(always)]
        pub const fn gpioaen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "GPIOA enable. It must be enabled by default."]
        #[inline(always)]
        pub const fn set_gpioaen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "GPIOB enable. It must be enabled by default."]
        #[must_use]
        #[inline(always)]
        pub const fn gpioben(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "GPIOB enable. It must be enabled by default."]
        #[inline(always)]
        pub const fn set_gpioben(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "CRC enable Set and enable by software. 0: does not enable 1: enable."]
        #[must_use]
        #[inline(always)]
        pub const fn crcen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "CRC enable Set and enable by software. 0: does not enable 1: enable."]
        #[inline(always)]
        pub const fn set_crcen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "RNG clock enable Set and enable by software. 0: does not enable 1: enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rngen(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "RNG clock enable Set and enable by software. 0: does not enable 1: enable."]
        #[inline(always)]
        pub const fn set_rngen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "AESEN: AES clock enable. 0: AES IP is clock gated. 1: AES IP is clocked."]
        #[must_use]
        #[inline(always)]
        pub const fn aesen(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "AESEN: AES clock enable. 0: AES IP is clock gated. 1: AES IP is clocked."]
        #[inline(always)]
        pub const fn set_aesen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
    }
    impl Default for Ahbenr {
        #[inline(always)]
        fn default() -> Ahbenr {
            Ahbenr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ahbenr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ahbenr")
                .field("dmaen", &self.dmaen())
                .field("gpioaen", &self.gpioaen())
                .field("gpioben", &self.gpioben())
                .field("crcen", &self.crcen())
                .field("rngen", &self.rngen())
                .field("aesen", &self.aesen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ahbenr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ahbenr {{ dmaen: {=bool:?}, gpioaen: {=bool:?}, gpioben: {=bool:?}, crcen: {=bool:?}, rngen: {=bool:?}, aesen: {=bool:?} }}",
                self.dmaen(),
                self.gpioaen(),
                self.gpioben(),
                self.crcen(),
                self.rngen(),
                self.aesen()
            )
        }
    }
    #[doc = "AHBRSTR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ahbrstr(pub u32);
    impl Ahbrstr {
        #[doc = "DMA and DMAMUX reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn dmarst(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DMA and DMAMUX reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_dmarst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "GPIOA reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn gpioarst(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "GPIOA reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_gpioarst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "GPIOB reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn gpiobrst(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "GPIOB reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_gpiobrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "CRC reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn crcrst(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "CRC reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_crcrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "RNG reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn rngrst(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "RNG reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_rngrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "AES reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn aesrst(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "AES reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_aesrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
    }
    impl Default for Ahbrstr {
        #[inline(always)]
        fn default() -> Ahbrstr {
            Ahbrstr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ahbrstr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ahbrstr")
                .field("dmarst", &self.dmarst())
                .field("gpioarst", &self.gpioarst())
                .field("gpiobrst", &self.gpiobrst())
                .field("crcrst", &self.crcrst())
                .field("rngrst", &self.rngrst())
                .field("aesrst", &self.aesrst())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ahbrstr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ahbrstr {{ dmarst: {=bool:?}, gpioarst: {=bool:?}, gpiobrst: {=bool:?}, crcrst: {=bool:?}, rngrst: {=bool:?}, aesrst: {=bool:?} }}",
                self.dmarst(),
                self.gpioarst(),
                self.gpiobrst(),
                self.crcrst(),
                self.rngrst(),
                self.aesrst()
            )
        }
    }
    #[doc = "AHBSMENR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ahbsmenr(pub u32);
    impl Ahbsmenr {
        #[doc = "DMA clock enable during Sleep mode bit This bit is set and reset by software. - 0: DMA clock disabled in Sleep mode - 1: DMA clock enabled in Sleep mode (if enabled in DMAEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn dmasmen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "DMA clock enable during Sleep mode bit This bit is set and reset by software. - 0: DMA clock disabled in Sleep mode - 1: DMA clock enabled in Sleep mode (if enabled in DMAEN)."]
        #[inline(always)]
        pub const fn set_dmasmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Flash clocks enable during Flash Sleep PD and CPU Sleep mode bit This bit is set and reset by software. - 0: Flash clocks are disabled in Flash Sleep PD* and CPU Sleep mode - 1: Flash clocks are enabled in Sleep mode Note: Flash Sleep PD is enabled through nvm_control register CONFIG.SLEEP_PD."]
        #[must_use]
        #[inline(always)]
        pub const fn flashsmen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Flash clocks enable during Flash Sleep PD and CPU Sleep mode bit This bit is set and reset by software. - 0: Flash clocks are disabled in Flash Sleep PD* and CPU Sleep mode - 1: Flash clocks are enabled in Sleep mode Note: Flash Sleep PD is enabled through nvm_control register CONFIG.SLEEP_PD."]
        #[inline(always)]
        pub const fn set_flashsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "GPIOA clock enable during Sleep mode bit This bit is set and reset by software. - 0: GPIOA clock disabled in Sleep mode - 1: GPIOA clock enabled in Sleep mode (if enabled by GPIOAEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn gpioasmen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "GPIOA clock enable during Sleep mode bit This bit is set and reset by software. - 0: GPIOA clock disabled in Sleep mode - 1: GPIOA clock enabled in Sleep mode (if enabled by GPIOAEN)."]
        #[inline(always)]
        pub const fn set_gpioasmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "GPIOB clock enable during Sleep mode bit This bit is set and reset by software. - 0: GPIOB clock disabled in Sleep mode - 1: GPIOB clock enabled in Sleep mode (if enabled in GPIOBEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn gpiobsmen(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "GPIOB clock enable during Sleep mode bit This bit is set and reset by software. - 0: GPIOB clock disabled in Sleep mode - 1: GPIOB clock enabled in Sleep mode (if enabled in GPIOBEN)."]
        #[inline(always)]
        pub const fn set_gpiobsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "SRAM0 clock enable during Sleep mode bit This bit is set and reset by software. - 0: SRAM0 clock disabled in Sleep mode - 1: SRAM0 clock enabled in Sleep mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sram0smen(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "SRAM0 clock enable during Sleep mode bit This bit is set and reset by software. - 0: SRAM0 clock disabled in Sleep mode - 1: SRAM0 clock enabled in Sleep mode."]
        #[inline(always)]
        pub const fn set_sram0smen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "SRAM1 clock enable during Sleep mode bit This bit is set and reset by software. - 0: SRAM1 clock disabled in Sleep mode - 1: SRAM1 clock enabled in Sleep mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sram1smen(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "SRAM1 clock enable during Sleep mode bit This bit is set and reset by software. - 0: SRAM1 clock disabled in Sleep mode - 1: SRAM1 clock enabled in Sleep mode."]
        #[inline(always)]
        pub const fn set_sram1smen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "CRC clock enable during Sleep mode bit This bit is set and reset by software. - 0: CRC clock disabled in Sleep mode - 1: CRC clock enabled in Sleep mode (if enabled in CRCEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn crcsmen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "CRC clock enable during Sleep mode bit This bit is set and reset by software. - 0: CRC clock disabled in Sleep mode - 1: CRC clock enabled in Sleep mode (if enabled in CRCEN)."]
        #[inline(always)]
        pub const fn set_crcsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "RNG bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: RNG bus clock disabled in Sleep mode - 1: RNG bus clock enabled in Sleep mode (if enabled in RNGEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn rngsmen(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "RNG bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: RNG bus clock disabled in Sleep mode - 1: RNG bus clock enabled in Sleep mode (if enabled in RNGEN)."]
        #[inline(always)]
        pub const fn set_rngsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "AES bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: AES bus clock disabled in Sleep mode - 1: AES bus clock enabled in Sleep mode (if enabled in AESEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn aessmen(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "AES bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: AES bus clock disabled in Sleep mode - 1: AES bus clock enabled in Sleep mode (if enabled in AESEN)."]
        #[inline(always)]
        pub const fn set_aessmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
    }
    impl Default for Ahbsmenr {
        #[inline(always)]
        fn default() -> Ahbsmenr {
            Ahbsmenr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ahbsmenr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ahbsmenr")
                .field("dmasmen", &self.dmasmen())
                .field("flashsmen", &self.flashsmen())
                .field("gpioasmen", &self.gpioasmen())
                .field("gpiobsmen", &self.gpiobsmen())
                .field("sram0smen", &self.sram0smen())
                .field("sram1smen", &self.sram1smen())
                .field("crcsmen", &self.crcsmen())
                .field("rngsmen", &self.rngsmen())
                .field("aessmen", &self.aessmen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ahbsmenr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ahbsmenr {{ dmasmen: {=bool:?}, flashsmen: {=bool:?}, gpioasmen: {=bool:?}, gpiobsmen: {=bool:?}, sram0smen: {=bool:?}, sram1smen: {=bool:?}, crcsmen: {=bool:?}, rngsmen: {=bool:?}, aessmen: {=bool:?} }}",
                self.dmasmen(),
                self.flashsmen(),
                self.gpioasmen(),
                self.gpiobsmen(),
                self.sram0smen(),
                self.sram1smen(),
                self.crcsmen(),
                self.rngsmen(),
                self.aessmen()
            )
        }
    }
    #[doc = "APB0ENR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb0enr(pub u32);
    impl Apb0enr {
        #[doc = "TIM2: Advanced Timer clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn tim2en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TIM2: Advanced Timer clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_tim2en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "TIM16: Advanced Timer clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn tim16en(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "TIM16: Advanced Timer clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_tim16en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "SYSTEM CONFIG clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn syscfgen(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SYSTEM CONFIG clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_syscfgen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "LCD clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lcden(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "LCD clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_lcden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "COMP clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn compen(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "COMP clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_compen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "DAC clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dacen(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "DAC clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_dacen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "RTC clock enable Set and enable by software. Reset source only for this field: PORESETn 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn rtcen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "RTC clock enable Set and enable by software. Reset source only for this field: PORESETn 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_rtcen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "LCSC clock enable. Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lcscen(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "LCSC clock enable. Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_lcscen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Watchdog clock enable. Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn wdgen(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Watchdog clock enable. Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_wdgen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "DBG MCU clock enable. Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dbgmcuen(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "DBG MCU clock enable. Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_dbgmcuen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Apb0enr {
        #[inline(always)]
        fn default() -> Apb0enr {
            Apb0enr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb0enr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb0enr")
                .field("tim2en", &self.tim2en())
                .field("tim16en", &self.tim16en())
                .field("syscfgen", &self.syscfgen())
                .field("lcden", &self.lcden())
                .field("compen", &self.compen())
                .field("dacen", &self.dacen())
                .field("rtcen", &self.rtcen())
                .field("lcscen", &self.lcscen())
                .field("wdgen", &self.wdgen())
                .field("dbgmcuen", &self.dbgmcuen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb0enr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb0enr {{ tim2en: {=bool:?}, tim16en: {=bool:?}, syscfgen: {=bool:?}, lcden: {=bool:?}, compen: {=bool:?}, dacen: {=bool:?}, rtcen: {=bool:?}, lcscen: {=bool:?}, wdgen: {=bool:?}, dbgmcuen: {=bool:?} }}",
                self.tim2en(),
                self.tim16en(),
                self.syscfgen(),
                self.lcden(),
                self.compen(),
                self.dacen(),
                self.rtcen(),
                self.lcscen(),
                self.wdgen(),
                self.dbgmcuen()
            )
        }
    }
    #[doc = "APB0RSTR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb0rstr(pub u32);
    impl Apb0rstr {
        #[doc = "TIM2RST: TIM2 reset. 0: TIM2 IP is not under reset. 1: TIM2 IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn tim2rst(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TIM2RST: TIM2 reset. 0: TIM2 IP is not under reset. 1: TIM2 IP is under reset."]
        #[inline(always)]
        pub const fn set_tim2rst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "TIM16RST: TIM16 reset. 0: TIM16 IP is not under reset. 1: TIM16 IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn tim16rst(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "TIM16RST: TIM16 reset. 0: TIM16 IP is not under reset. 1: TIM16 IP is under reset."]
        #[inline(always)]
        pub const fn set_tim16rst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "SYSCFGRST: system controller reset. 0: system controller IP is not under reset. 1: system controller IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn syscfgrst(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SYSCFGRST: system controller reset. 0: system controller IP is not under reset. 1: system controller IP is under reset."]
        #[inline(always)]
        pub const fn set_syscfgrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "LCDRST: LCD controller reset. 0: LCD controller IP is not under reset. 1: LCD controller IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn lcdrst(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "LCDRST: LCD controller reset. 0: LCD controller IP is not under reset. 1: LCD controller IP is under reset."]
        #[inline(always)]
        pub const fn set_lcdrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "COMPRST: COMP reset. 0: COMP IP is not under reset. 1: COMP IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn comprst(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "COMPRST: COMP reset. 0: COMP IP is not under reset. 1: COMP IP is under reset."]
        #[inline(always)]
        pub const fn set_comprst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "DACRST: DAC reset. 0: DAC IP is not under reset. 1: DAC IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn dacrst(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "DACRST: DAC reset. 0: DAC IP is not under reset. 1: DAC IP is under reset."]
        #[inline(always)]
        pub const fn set_dacrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "RTCRST: RTC reset. 0: RTC IP is not under reset. 1: RTC IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn rtcrst(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "RTCRST: RTC reset. 0: RTC IP is not under reset. 1: RTC IP is under reset."]
        #[inline(always)]
        pub const fn set_rtcrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "LCSCRST: LCSC reset. 0: LCSC IP is not under reset. 1: LCSC IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn lcscrst(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "LCSCRST: LCSC reset. 0: LCSC IP is not under reset. 1: LCSC IP is under reset."]
        #[inline(always)]
        pub const fn set_lcscrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "WDGRST: Watchdog reset. 0: Watchdog IP is not under reset. 1: Watchdog IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn wdgrst(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "WDGRST: Watchdog reset. 0: Watchdog IP is not under reset. 1: Watchdog IP is under reset."]
        #[inline(always)]
        pub const fn set_wdgrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "DBGMCURST: DBGMCU reset. 0: DBGMCU IP is not under reset. 1: DBGMCU IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn dbgmcurst(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "DBGMCURST: DBGMCU reset. 0: DBGMCU IP is not under reset. 1: DBGMCU IP is under reset."]
        #[inline(always)]
        pub const fn set_dbgmcurst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Apb0rstr {
        #[inline(always)]
        fn default() -> Apb0rstr {
            Apb0rstr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb0rstr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb0rstr")
                .field("tim2rst", &self.tim2rst())
                .field("tim16rst", &self.tim16rst())
                .field("syscfgrst", &self.syscfgrst())
                .field("lcdrst", &self.lcdrst())
                .field("comprst", &self.comprst())
                .field("dacrst", &self.dacrst())
                .field("rtcrst", &self.rtcrst())
                .field("lcscrst", &self.lcscrst())
                .field("wdgrst", &self.wdgrst())
                .field("dbgmcurst", &self.dbgmcurst())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb0rstr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb0rstr {{ tim2rst: {=bool:?}, tim16rst: {=bool:?}, syscfgrst: {=bool:?}, lcdrst: {=bool:?}, comprst: {=bool:?}, dacrst: {=bool:?}, rtcrst: {=bool:?}, lcscrst: {=bool:?}, wdgrst: {=bool:?}, dbgmcurst: {=bool:?} }}",
                self.tim2rst(),
                self.tim16rst(),
                self.syscfgrst(),
                self.lcdrst(),
                self.comprst(),
                self.dacrst(),
                self.rtcrst(),
                self.lcscrst(),
                self.wdgrst(),
                self.dbgmcurst()
            )
        }
    }
    #[doc = "APB0SMENR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb0smenr(pub u32);
    impl Apb0smenr {
        #[doc = "TIM2 bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: TIM2 bus clock disabled in Sleep mode - 1: TIM2 bus clock enabled in Sleep mode (if enabled in TIM2EN)."]
        #[must_use]
        #[inline(always)]
        pub const fn tim2smen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TIM2 bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: TIM2 bus clock disabled in Sleep mode - 1: TIM2 bus clock enabled in Sleep mode (if enabled in TIM2EN)."]
        #[inline(always)]
        pub const fn set_tim2smen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "TIM16 bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: TIM16 bus clock disabled in Sleep mode - 1: TIM16 bus clock enabled in Sleep mode (if enabled in TIM16EN)."]
        #[must_use]
        #[inline(always)]
        pub const fn tim16smen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "TIM16 bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: TIM16 bus clock disabled in Sleep mode - 1: TIM16 bus clock enabled in Sleep mode (if enabled in TIM16EN)."]
        #[inline(always)]
        pub const fn set_tim16smen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "SYSCFG bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: SYSCFG bus clock disabled in Sleep mode - 1: SYSCFG bus clock enabled in Sleep mode (if enabled in SYSCFGEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn syscfgsmen(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SYSCFG bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: SYSCFG bus clock disabled in Sleep mode - 1: SYSCFG bus clock enabled in Sleep mode (if enabled in SYSCFGEN)."]
        #[inline(always)]
        pub const fn set_syscfgsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "LCDC bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: LCDC bus clock disabled in Sleep mode - 1: LCDC bus clock enabled in Sleep mode (if enabled in LCDCEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn lcdsmen(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "LCDC bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: LCDC bus clock disabled in Sleep mode - 1: LCDC bus clock enabled in Sleep mode (if enabled in LCDCEN)."]
        #[inline(always)]
        pub const fn set_lcdsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "COMP bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: COMP bus clock disabled in Sleep mode - 1: COMP bus clock enabled in Sleep mode (if enabled in COMPEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn compsmen(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "COMP bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: COMP bus clock disabled in Sleep mode - 1: COMP bus clock enabled in Sleep mode (if enabled in COMPEN)."]
        #[inline(always)]
        pub const fn set_compsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "DAC bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: DAC bus clock disabled in Sleep mode - 1: DAC bus clock enabled in Sleep mode (if enabled in DACEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn dacsmen(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "DAC bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: DAC bus clock disabled in Sleep mode - 1: DAC bus clock enabled in Sleep mode (if enabled in DACEN)."]
        #[inline(always)]
        pub const fn set_dacsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "RTC bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: RTC bus clock disabled in Sleep mode - 1: RTC bus clock enabled in Sleep mode (if enabled in RTCEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn rtcsmen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "RTC bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: RTC bus clock disabled in Sleep mode - 1: RTC bus clock enabled in Sleep mode (if enabled in RTCEN)."]
        #[inline(always)]
        pub const fn set_rtcsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "LCSC bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: LCSC bus clock disabled in Sleep mode - 1: LCSC bus clock enabled in Sleep mode (if enabled in LCSCEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn lcscsmen(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "LCSC bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: LCSC bus clock disabled in Sleep mode - 1: LCSC bus clock enabled in Sleep mode (if enabled in LCSCEN)."]
        #[inline(always)]
        pub const fn set_lcscsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "WDG clock enable during Sleep mode bit This bit is set and reset by software. - 0: WDG clock disabled in Sleep mode - 1: WDG clock enabled in Sleep mode (if enabled in WDGEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn wdgsmen(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "WDG clock enable during Sleep mode bit This bit is set and reset by software. - 0: WDG clock disabled in Sleep mode - 1: WDG clock enabled in Sleep mode (if enabled in WDGEN)."]
        #[inline(always)]
        pub const fn set_wdgsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "DBGMCU clock enable during Sleep mode bit This bit is set and reset by software. - 0: DBGMCU clock disabled in Sleep mode - 1: DBGMCU clock enabled in Sleep mode (if enabled in DBGMCUEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn dbgmcusmen(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "DBGMCU clock enable during Sleep mode bit This bit is set and reset by software. - 0: DBGMCU clock disabled in Sleep mode - 1: DBGMCU clock enabled in Sleep mode (if enabled in DBGMCUEN)."]
        #[inline(always)]
        pub const fn set_dbgmcusmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Apb0smenr {
        #[inline(always)]
        fn default() -> Apb0smenr {
            Apb0smenr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb0smenr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb0smenr")
                .field("tim2smen", &self.tim2smen())
                .field("tim16smen", &self.tim16smen())
                .field("syscfgsmen", &self.syscfgsmen())
                .field("lcdsmen", &self.lcdsmen())
                .field("compsmen", &self.compsmen())
                .field("dacsmen", &self.dacsmen())
                .field("rtcsmen", &self.rtcsmen())
                .field("lcscsmen", &self.lcscsmen())
                .field("wdgsmen", &self.wdgsmen())
                .field("dbgmcusmen", &self.dbgmcusmen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb0smenr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb0smenr {{ tim2smen: {=bool:?}, tim16smen: {=bool:?}, syscfgsmen: {=bool:?}, lcdsmen: {=bool:?}, compsmen: {=bool:?}, dacsmen: {=bool:?}, rtcsmen: {=bool:?}, lcscsmen: {=bool:?}, wdgsmen: {=bool:?}, dbgmcusmen: {=bool:?} }}",
                self.tim2smen(),
                self.tim16smen(),
                self.syscfgsmen(),
                self.lcdsmen(),
                self.compsmen(),
                self.dacsmen(),
                self.rtcsmen(),
                self.lcscsmen(),
                self.wdgsmen(),
                self.dbgmcusmen()
            )
        }
    }
    #[doc = "APB1ENR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb1enr(pub u32);
    impl Apb1enr {
        #[doc = "SPI1 clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn spi1en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "SPI1 clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_spi1en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "AUXADC clock enable for Aux-ADC digital clock Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn adcdigen(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "AUXADC clock enable for Aux-ADC digital clock Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_adcdigen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ADC clock enable for Aux-ADC analog clock Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn adcanaen(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ADC clock enable for Aux-ADC analog clock Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_adcanaen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "LPUART clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lpuarten(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "LPUART clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_lpuarten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "USART clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn usarten(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "USART clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_usarten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "SPI3 clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn spi3en(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "SPI3 clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_spi3en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "I2C1 clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1en(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "I2C1 clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_i2c1en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "I2C2 clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c2en(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "I2C2 clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_i2c2en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
    }
    impl Default for Apb1enr {
        #[inline(always)]
        fn default() -> Apb1enr {
            Apb1enr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb1enr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb1enr")
                .field("spi1en", &self.spi1en())
                .field("adcdigen", &self.adcdigen())
                .field("adcanaen", &self.adcanaen())
                .field("lpuarten", &self.lpuarten())
                .field("usarten", &self.usarten())
                .field("spi3en", &self.spi3en())
                .field("i2c1en", &self.i2c1en())
                .field("i2c2en", &self.i2c2en())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb1enr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb1enr {{ spi1en: {=bool:?}, adcdigen: {=bool:?}, adcanaen: {=bool:?}, lpuarten: {=bool:?}, usarten: {=bool:?}, spi3en: {=bool:?}, i2c1en: {=bool:?}, i2c2en: {=bool:?} }}",
                self.spi1en(),
                self.adcdigen(),
                self.adcanaen(),
                self.lpuarten(),
                self.usarten(),
                self.spi3en(),
                self.i2c1en(),
                self.i2c2en()
            )
        }
    }
    #[doc = "APB1RSTR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb1rstr(pub u32);
    impl Apb1rstr {
        #[doc = "SPI1 reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn spi1rst(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "SPI1 reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_spi1rst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "ADC reset for Aux-ADC IP Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn adcrst(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "ADC reset for Aux-ADC IP Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_adcrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "LPUART reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn lpuartrst(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "LPUART reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_lpuartrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "USART reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn usartrst(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "USART reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_usartrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "SPI3 reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn spi3rst(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "SPI3 reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_spi3rst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "I2C1 reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1rst(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "I2C1 reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_i2c1rst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "I2C2 reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c2rst(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "I2C2 reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_i2c2rst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
    }
    impl Default for Apb1rstr {
        #[inline(always)]
        fn default() -> Apb1rstr {
            Apb1rstr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb1rstr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb1rstr")
                .field("spi1rst", &self.spi1rst())
                .field("adcrst", &self.adcrst())
                .field("lpuartrst", &self.lpuartrst())
                .field("usartrst", &self.usartrst())
                .field("spi3rst", &self.spi3rst())
                .field("i2c1rst", &self.i2c1rst())
                .field("i2c2rst", &self.i2c2rst())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb1rstr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb1rstr {{ spi1rst: {=bool:?}, adcrst: {=bool:?}, lpuartrst: {=bool:?}, usartrst: {=bool:?}, spi3rst: {=bool:?}, i2c1rst: {=bool:?}, i2c2rst: {=bool:?} }}",
                self.spi1rst(),
                self.adcrst(),
                self.lpuartrst(),
                self.usartrst(),
                self.spi3rst(),
                self.i2c1rst(),
                self.i2c2rst()
            )
        }
    }
    #[doc = "APB1SMENR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb1smenr(pub u32);
    impl Apb1smenr {
        #[doc = "SPI1 bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: SPI1 bus clock disabled in Sleep mode - 1: SPI1 bus clock enabled in Sleep mode (if enabled in SPI1EN)."]
        #[must_use]
        #[inline(always)]
        pub const fn spi1smen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "SPI1 bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: SPI1 bus clock disabled in Sleep mode - 1: SPI1 bus clock enabled in Sleep mode (if enabled in SPI1EN)."]
        #[inline(always)]
        pub const fn set_spi1smen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "ADCDIG bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: ADCDIG bus clock disabled in Sleep mode - 1: ADCDIG bus clock enabled in Sleep mode (if enabled by ADCDIGEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn adcdigsmen(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "ADCDIG bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: ADCDIG bus clock disabled in Sleep mode - 1: ADCDIG bus clock enabled in Sleep mode (if enabled by ADCDIGEN)."]
        #[inline(always)]
        pub const fn set_adcdigsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "LPUART bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: LPUART bus clock disabled in Sleep mode - 1: LPUART bus clock enabled in Sleep mode (if enabled in LPUARTEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn lpuartsmen(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "LPUART bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: LPUART bus clock disabled in Sleep mode - 1: LPUART bus clock enabled in Sleep mode (if enabled in LPUARTEN)."]
        #[inline(always)]
        pub const fn set_lpuartsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "USART bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: USART bus clock disabled in Sleep mode - 1: USART bus clock enabled in Sleep mode (if enabled in USARTEN)."]
        #[must_use]
        #[inline(always)]
        pub const fn usartsmen(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "USART bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: USART bus clock disabled in Sleep mode - 1: USART bus clock enabled in Sleep mode (if enabled in USARTEN)."]
        #[inline(always)]
        pub const fn set_usartsmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "SPI3 bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: SPI3 bus clock disabled in Sleep mode - 1: SPI3 bus clock enabled in Sleep mode (if enabled in SPI3EN)."]
        #[must_use]
        #[inline(always)]
        pub const fn spi3smen(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "SPI3 bus clock enable during Sleep mode bit This bit is set and reset by software. - 0: SPI3 bus clock disabled in Sleep mode - 1: SPI3 bus clock enabled in Sleep mode (if enabled in SPI3EN)."]
        #[inline(always)]
        pub const fn set_spi3smen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "I2C1 clock enable during Sleep mode bit This bit is set and reset by software. - 0: I2C1 clock disabled in Sleep mode - 1: I2C1 clock enabled in Sleep mode (if enabled in I2C1EN)."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1smen(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "I2C1 clock enable during Sleep mode bit This bit is set and reset by software. - 0: I2C1 clock disabled in Sleep mode - 1: I2C1 clock enabled in Sleep mode (if enabled in I2C1EN)."]
        #[inline(always)]
        pub const fn set_i2c1smen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "I2C2 clock enable during Sleep mode bit This bit is set and reset by software. - 0: I2C2 clock disabled in Sleep mode - 1: I2C2 clock enabled in Sleep mode (if enabled in I2C2EN)."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c2smen(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "I2C2 clock enable during Sleep mode bit This bit is set and reset by software. - 0: I2C2 clock disabled in Sleep mode - 1: I2C2 clock enabled in Sleep mode (if enabled in I2C2EN)."]
        #[inline(always)]
        pub const fn set_i2c2smen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
    }
    impl Default for Apb1smenr {
        #[inline(always)]
        fn default() -> Apb1smenr {
            Apb1smenr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb1smenr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb1smenr")
                .field("spi1smen", &self.spi1smen())
                .field("adcdigsmen", &self.adcdigsmen())
                .field("lpuartsmen", &self.lpuartsmen())
                .field("usartsmen", &self.usartsmen())
                .field("spi3smen", &self.spi3smen())
                .field("i2c1smen", &self.i2c1smen())
                .field("i2c2smen", &self.i2c2smen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb1smenr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb1smenr {{ spi1smen: {=bool:?}, adcdigsmen: {=bool:?}, lpuartsmen: {=bool:?}, usartsmen: {=bool:?}, spi3smen: {=bool:?}, i2c1smen: {=bool:?}, i2c2smen: {=bool:?} }}",
                self.spi1smen(),
                self.adcdigsmen(),
                self.lpuartsmen(),
                self.usartsmen(),
                self.spi3smen(),
                self.i2c1smen(),
                self.i2c2smen()
            )
        }
    }
    #[doc = "APB2ENR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb2enr(pub u32);
    impl Apb2enr {
        #[doc = "MRSUBG clock enable. Note: when this bit is '1', it must prevent clk_sys different from 16, 32, 64. If the configured clock is lower than 16MHz (1, 2, 4 or 8 MHz) or equal to 24MHz, clk_sys must be 16MHz 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn mrsubgen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "MRSUBG clock enable. Note: when this bit is '1', it must prevent clk_sys different from 16, 32, 64. If the configured clock is lower than 16MHz (1, 2, 4 or 8 MHz) or equal to 24MHz, clk_sys must be 16MHz 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_mrsubgen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Bubble clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn lpawuren(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Bubble clock enable Set and enable by software. 0: clock disable 1: clock enable."]
        #[inline(always)]
        pub const fn set_lpawuren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Apb2enr {
        #[inline(always)]
        fn default() -> Apb2enr {
            Apb2enr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb2enr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb2enr")
                .field("mrsubgen", &self.mrsubgen())
                .field("lpawuren", &self.lpawuren())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb2enr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb2enr {{ mrsubgen: {=bool:?}, lpawuren: {=bool:?} }}",
                self.mrsubgen(),
                self.lpawuren()
            )
        }
    }
    #[doc = "APB2RSTR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apb2rstr(pub u32);
    impl Apb2rstr {
        #[doc = "Radio MRSUBG reset. Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn mrsubgrst(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Radio MRSUBG reset. Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_mrsubgrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Bubble reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[must_use]
        #[inline(always)]
        pub const fn lpawurrst(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Bubble reset Set and reset by software. 0: IP is not under reset. 1: IP is under reset."]
        #[inline(always)]
        pub const fn set_lpawurrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Apb2rstr {
        #[inline(always)]
        fn default() -> Apb2rstr {
            Apb2rstr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apb2rstr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apb2rstr")
                .field("mrsubgrst", &self.mrsubgrst())
                .field("lpawurrst", &self.lpawurrst())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apb2rstr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Apb2rstr {{ mrsubgrst: {=bool:?}, lpawurrst: {=bool:?} }}",
                self.mrsubgrst(),
                self.lpawurrst()
            )
        }
    }
    #[doc = "CFGR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfgr(pub u32);
    impl Cfgr {
        #[doc = "Clock source selection request: 0: HSI clock source is requested (default) 1: HSE clock source is requested."]
        #[must_use]
        #[inline(always)]
        pub const fn hsesel(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Clock source selection request: 0: HSI clock source is requested (default) 1: HSE clock source is requested."]
        #[inline(always)]
        pub const fn set_hsesel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Stop HSI clock source request 0: HSI is enabled (default) 1: disable HSI is requested."]
        #[must_use]
        #[inline(always)]
        pub const fn stophsi(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Stop HSI clock source request 0: HSI is enabled (default) 1: disable HSI is requested."]
        #[inline(always)]
        pub const fn set_stophsi(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Clock source selection Status 0: HSI clock source is selected 1: HSE clock source is selected Mirror the actual system clock source, depending on clock switching mechanism and limitations."]
        #[must_use]
        #[inline(always)]
        pub const fn hsesel_status(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Clock source selection Status 0: HSI clock source is selected 1: HSE clock source is selected Mirror the actual system clock source, depending on clock switching mechanism and limitations."]
        #[inline(always)]
        pub const fn set_hsesel_status(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "system clock frequency selection request 000: div1 (HSI 64M / HSE 48M) 001: div2 (HSI 32M / HSE 24M) 010: div4/div3 (HSI/HSE) (16M) 011: div8/div6 (HSI/HSE) (8M) * 100: div16/div12 (HSI/HSE) (4M) * 101: div32/div24 (HSI/HSE) (2M) * 110: div64/div48 (HSI/HSE) (1M) * Note: behavior depends on depending on CFGR.HSESEL and (*) APB2ENR.MRSUBGEN or LPAWUREN register."]
        #[must_use]
        #[inline(always)]
        pub const fn clksysdiv(&self) -> super::vals::Clksysdiv {
            let val = (self.0 >> 5usize) & 0x07;
            super::vals::Clksysdiv::from_bits(val as u8)
        }
        #[doc = "system clock frequency selection request 000: div1 (HSI 64M / HSE 48M) 001: div2 (HSI 32M / HSE 24M) 010: div4/div3 (HSI/HSE) (16M) 011: div8/div6 (HSI/HSE) (8M) * 100: div16/div12 (HSI/HSE) (4M) * 101: div32/div24 (HSI/HSE) (2M) * 110: div64/div48 (HSI/HSE) (1M) * Note: behavior depends on depending on CFGR.HSESEL and (*) APB2ENR.MRSUBGEN or LPAWUREN register."]
        #[inline(always)]
        pub const fn set_clksysdiv(&mut self, val: super::vals::Clksysdiv) {
            self.0 = (self.0 & !(0x07 << 5usize)) | (((val.to_bits() as u32) & 0x07) << 5usize);
        }
        #[doc = "system clock frequency selection status 000: div1 (HSI 64M / HSE 48M) 001: div2 (HSI 32M / HSE 24M) 010: div4/div3 (HSI/HSE) (16M) 011: div8/div6 (HSI/HSE) (8M) 100: div16/div12 (HSI/HSE) (4M) 101: div32/div24 (HSI/HSE) (2M) 110: div64/div48 (HSI/HSE) (1M) Note: behavior depends on depending on CFGR.HSESEL and APB2ENR.MRSUBGEN register."]
        #[must_use]
        #[inline(always)]
        pub const fn clksysdiv_status(&self) -> super::vals::Clksysdiv {
            let val = (self.0 >> 8usize) & 0x07;
            super::vals::Clksysdiv::from_bits(val as u8)
        }
        #[doc = "system clock frequency selection status 000: div1 (HSI 64M / HSE 48M) 001: div2 (HSI 32M / HSE 24M) 010: div4/div3 (HSI/HSE) (16M) 011: div8/div6 (HSI/HSE) (8M) 100: div16/div12 (HSI/HSE) (4M) 101: div32/div24 (HSI/HSE) (2M) 110: div64/div48 (HSI/HSE) (1M) Note: behavior depends on depending on CFGR.HSESEL and APB2ENR.MRSUBGEN register."]
        #[inline(always)]
        pub const fn set_clksysdiv_status(&mut self, val: super::vals::Clksysdiv) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val.to_bits() as u32) & 0x07) << 8usize);
        }
        #[doc = "SMPS clock prescaling factor to generate 4MHz or 8MHz 0: SMPS clock 8MHz (default ) 1: SMPS clock 4MHz."]
        #[must_use]
        #[inline(always)]
        pub const fn smpsdiv(&self) -> super::vals::Smpsdiv {
            let val = (self.0 >> 12usize) & 0x01;
            super::vals::Smpsdiv::from_bits(val as u8)
        }
        #[doc = "SMPS clock prescaling factor to generate 4MHz or 8MHz 0: SMPS clock 8MHz (default ) 1: SMPS clock 4MHz."]
        #[inline(always)]
        pub const fn set_smpsdiv(&mut self, val: super::vals::Smpsdiv) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val.to_bits() as u32) & 0x01) << 12usize);
        }
        #[doc = "Selection of LPUART clock. 0: CLK_ROOT_DIV clock (default) 1: LSE clock."]
        #[must_use]
        #[inline(always)]
        pub const fn lpuclksel(&self) -> super::vals::Lpuclksel {
            let val = (self.0 >> 13usize) & 0x01;
            super::vals::Lpuclksel::from_bits(val as u8)
        }
        #[doc = "Selection of LPUART clock. 0: CLK_ROOT_DIV clock (default) 1: LSE clock."]
        #[inline(always)]
        pub const fn set_lpuclksel(&mut self, val: super::vals::Lpuclksel) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val.to_bits() as u32) & 0x01) << 13usize);
        }
        #[doc = "Low speed clock source selection. 00: not used 01: LSE (external oscillator), can be kept during Deepstop 10: LSI (internal RC), can be kept during Deepstop 11: CLK_ROOT_DIV divided by 512. Note: no glitch-free mechanism, glitches may appear on the slow clock when the source is changed."]
        #[must_use]
        #[inline(always)]
        pub const fn clkslowsel(&self) -> super::vals::Clkslowsel {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Clkslowsel::from_bits(val as u8)
        }
        #[doc = "Low speed clock source selection. 00: not used 01: LSE (external oscillator), can be kept during Deepstop 10: LSI (internal RC), can be kept during Deepstop 11: CLK_ROOT_DIV divided by 512. Note: no glitch-free mechanism, glitches may appear on the slow clock when the source is changed."]
        #[inline(always)]
        pub const fn set_clkslowsel(&mut self, val: super::vals::Clkslowsel) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "IOBOOSTEN: IO BOOSTER enable 0: IO BOOSTER block is disabled 1: IO BOOSTER block is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn ioboosten(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "IOBOOSTEN: IO BOOSTER enable 0: IO BOOSTER block is disabled 1: IO BOOSTER block is enabled."]
        #[inline(always)]
        pub const fn set_ioboosten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "LCOEN: LCO enable on PA10 also in deepstop. 0: LCO output on PA10 is disabled 1: LCO output on PA10 is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn lcoen(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "LCOEN: LCO enable on PA10 also in deepstop. 0: LCO output on PA10 is disabled 1: LCO output on PA10 is enabled."]
        #[inline(always)]
        pub const fn set_lcoen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Selection of I2S clock for SPI3. 00: CLK_ROOT/2 clock 01: CLK_ROOT_DIV clock (default) 1x: CLK_SYS. Note: the I2S clock frequency must be higher than or equal to the system clock (configured through RCC_CFGR.CLKSYSDIV)."]
        #[must_use]
        #[inline(always)]
        pub const fn spi3i2sclksel(&self) -> super::vals::Spi3i2sclksel {
            let val = (self.0 >> 22usize) & 0x03;
            super::vals::Spi3i2sclksel::from_bits(val as u8)
        }
        #[doc = "Selection of I2S clock for SPI3. 00: CLK_ROOT/2 clock 01: CLK_ROOT_DIV clock (default) 1x: CLK_SYS. Note: the I2S clock frequency must be higher than or equal to the system clock (configured through RCC_CFGR.CLKSYSDIV)."]
        #[inline(always)]
        pub const fn set_spi3i2sclksel(&mut self, val: super::vals::Spi3i2sclksel) {
            self.0 = (self.0 & !(0x03 << 22usize)) | (((val.to_bits() as u32) & 0x03) << 22usize);
        }
        #[doc = "Low speed Configurable Clock Output Selection. Set and reset by software. Glitches propagation possible. Reset source only for this field: PORESETn 00: LCO output disabled, no clock on LCO 01: not used 10: internal 32 KHz (LSI) oscillator clock selected 11: external 32 KHz (LSE) oscillator clock selected."]
        #[must_use]
        #[inline(always)]
        pub const fn lcosel(&self) -> super::vals::Lcosel {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Lcosel::from_bits(val as u8)
        }
        #[doc = "Low speed Configurable Clock Output Selection. Set and reset by software. Glitches propagation possible. Reset source only for this field: PORESETn 00: LCO output disabled, no clock on LCO 01: not used 10: internal 32 KHz (LSI) oscillator clock selected 11: external 32 KHz (LSE) oscillator clock selected."]
        #[inline(always)]
        pub const fn set_lcosel(&mut self, val: super::vals::Lcosel) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Main Configurable Clock Output Selection. 000: MCO output disabled, no clock on MCO pad 001: system clock 010: reserved 011: RC64MPLL block output clock (internal RC 64 MHz or PLL output) 100: HSE (external 48 MHz or 50 MHz oscillator) 101: CLK_ROOT_DIV divided by 512 110: SMPS clock 111: ADC clock. Note: glitches possible if modified while MCO output is enabled on the IO."]
        #[must_use]
        #[inline(always)]
        pub const fn mcosel(&self) -> super::vals::Mcosel {
            let val = (self.0 >> 26usize) & 0x07;
            super::vals::Mcosel::from_bits(val as u8)
        }
        #[doc = "Main Configurable Clock Output Selection. 000: MCO output disabled, no clock on MCO pad 001: system clock 010: reserved 011: RC64MPLL block output clock (internal RC 64 MHz or PLL output) 100: HSE (external 48 MHz or 50 MHz oscillator) 101: CLK_ROOT_DIV divided by 512 110: SMPS clock 111: ADC clock. Note: glitches possible if modified while MCO output is enabled on the IO."]
        #[inline(always)]
        pub const fn set_mcosel(&mut self, val: super::vals::Mcosel) {
            self.0 = (self.0 & !(0x07 << 26usize)) | (((val.to_bits() as u32) & 0x07) << 26usize);
        }
        #[doc = "Configurable Clock Output Prescaler. Set and reset by software. Glitches propagation if CCOPRE is modified after CCO output is enabled. 000: CCO clock is divided by 1 001: CCO clock is divided by 2 010: CCO clock is divided by 4 011: CCO clock is divided by 8 100: CCO clock is divided by 16 101: CCO clock is divided by 32 Others: not used."]
        #[must_use]
        #[inline(always)]
        pub const fn ccopre(&self) -> super::vals::Ccopre {
            let val = (self.0 >> 29usize) & 0x07;
            super::vals::Ccopre::from_bits(val as u8)
        }
        #[doc = "Configurable Clock Output Prescaler. Set and reset by software. Glitches propagation if CCOPRE is modified after CCO output is enabled. 000: CCO clock is divided by 1 001: CCO clock is divided by 2 010: CCO clock is divided by 4 011: CCO clock is divided by 8 100: CCO clock is divided by 16 101: CCO clock is divided by 32 Others: not used."]
        #[inline(always)]
        pub const fn set_ccopre(&mut self, val: super::vals::Ccopre) {
            self.0 = (self.0 & !(0x07 << 29usize)) | (((val.to_bits() as u32) & 0x07) << 29usize);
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
                .field("hsesel", &self.hsesel())
                .field("stophsi", &self.stophsi())
                .field("hsesel_status", &self.hsesel_status())
                .field("clksysdiv", &self.clksysdiv())
                .field("clksysdiv_status", &self.clksysdiv_status())
                .field("smpsdiv", &self.smpsdiv())
                .field("lpuclksel", &self.lpuclksel())
                .field("clkslowsel", &self.clkslowsel())
                .field("ioboosten", &self.ioboosten())
                .field("lcoen", &self.lcoen())
                .field("spi3i2sclksel", &self.spi3i2sclksel())
                .field("lcosel", &self.lcosel())
                .field("mcosel", &self.mcosel())
                .field("ccopre", &self.ccopre())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfgr {{ hsesel: {=bool:?}, stophsi: {=bool:?}, hsesel_status: {=bool:?}, clksysdiv: {:?}, clksysdiv_status: {:?}, smpsdiv: {:?}, lpuclksel: {:?}, clkslowsel: {:?}, ioboosten: {=bool:?}, lcoen: {=bool:?}, spi3i2sclksel: {:?}, lcosel: {:?}, mcosel: {:?}, ccopre: {:?} }}",
                self.hsesel(),
                self.stophsi(),
                self.hsesel_status(),
                self.clksysdiv(),
                self.clksysdiv_status(),
                self.smpsdiv(),
                self.lpuclksel(),
                self.clkslowsel(),
                self.ioboosten(),
                self.lcoen(),
                self.spi3i2sclksel(),
                self.lcosel(),
                self.mcosel(),
                self.ccopre()
            )
        }
    }
    #[doc = "CIER register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cier(pub u32);
    impl Cier {
        #[doc = "LSI Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by internal RC 32 kHz oscillator stabilization. 0: LSI ready interrupt disabled 1: LSI ready interrupt enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn lsirdyie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "LSI Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by internal RC 32 kHz oscillator stabilization. 0: LSI ready interrupt disabled 1: LSI ready interrupt enabled."]
        #[inline(always)]
        pub const fn set_lsirdyie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "LSE Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the external 32 kHz oscillator stabilization. 0: LSE ready interrupt disabled 1: LSE ready interrupt enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn lserdyie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "LSE Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the external 32 kHz oscillator stabilization. 0: LSE ready interrupt disabled 1: LSE ready interrupt enabled."]
        #[inline(always)]
        pub const fn set_lserdyie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "HSI Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the internal RC 64MHz oscillator stabilization. 0: HSI ready interrupt disabled 1: HSI ready interrupt enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn hsirdyie(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "HSI Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the internal RC 64MHz oscillator stabilization. 0: HSI ready interrupt disabled 1: HSI ready interrupt enabled."]
        #[inline(always)]
        pub const fn set_hsirdyie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "HSE Ready Interrupt Enable Set and reset by software to enable/disable interrupt caused by the external HSE oscillator stabilization. 0: HSE ready interrupt disabled 1: HSE ready interrupt enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn hserdyie(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "HSE Ready Interrupt Enable Set and reset by software to enable/disable interrupt caused by the external HSE oscillator stabilization. 0: HSE ready interrupt disabled 1: HSE ready interrupt enabled."]
        #[inline(always)]
        pub const fn set_hserdyie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "HSI PLL Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the HSI 64MHz PLL locked on HSE. 0: HSI PLL ready interrupt disabled 1: HSI PLL ready interrupt enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn hsipllrdyie(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "HSI PLL Ready Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the HSI 64MHz PLL locked on HSE. 0: HSI PLL ready interrupt disabled 1: HSI PLL ready interrupt enabled."]
        #[inline(always)]
        pub const fn set_hsipllrdyie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "HSIPLLUNLOCKDETIE: HSI PLL unlock detection Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the HSI 64MHz PLL unlock. 0: HSI PLL unlock detection interrupt disabled 1: HSI PLL unlock detection interrupt enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn hsipllunlockdetie(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "HSIPLLUNLOCKDETIE: HSI PLL unlock detection Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the HSI 64MHz PLL unlock. 0: HSI PLL unlock detection interrupt disabled 1: HSI PLL unlock detection interrupt enabled."]
        #[inline(always)]
        pub const fn set_hsipllunlockdetie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "RTCRSTIE: RTC reset end Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the RTC reset end. 0: HSI PLL unlock detection interrupt disabled 1: HSI PLL unlock detection interrupt enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn rtcrstie(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "RTCRSTIE: RTC reset end Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the RTC reset end. 0: HSI PLL unlock detection interrupt disabled 1: HSI PLL unlock detection interrupt enabled."]
        #[inline(always)]
        pub const fn set_rtcrstie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "WDGRSTIE: Watchdog reset end Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the watchdog reset end. 0: interrupt disabled 1: interrupt enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn wdgrstie(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "WDGRSTIE: Watchdog reset end Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the watchdog reset end. 0: interrupt disabled 1: interrupt enabled."]
        #[inline(always)]
        pub const fn set_wdgrstie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "LPURSTIE: LPUART reset end Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the LPUART reset end. 0: interrupt disabled 1: interrupt enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn lpurstie(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "LPURSTIE: LPUART reset end Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the LPUART reset end. 0: interrupt disabled 1: interrupt enabled."]
        #[inline(always)]
        pub const fn set_lpurstie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "LCDRSTIE: LCD reset end Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the LCD reset end. 0: interrupt disabled 1: interrupt enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn lcdrstie(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "LCDRSTIE: LCD reset end Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the LCD reset end. 0: interrupt disabled 1: interrupt enabled."]
        #[inline(always)]
        pub const fn set_lcdrstie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "LCSCRSTIE: LCSC reset release interrupt enable. 0: LCSC reset release interrupt is disabled. 1: LCSC reset release interrupt is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn lcscrstie(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "LCSCRSTIE: LCSC reset release interrupt enable. 0: LCSC reset release interrupt is disabled. 1: LCSC reset release interrupt is enabled."]
        #[inline(always)]
        pub const fn set_lcscrstie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Cier {
        #[inline(always)]
        fn default() -> Cier {
            Cier(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cier {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cier")
                .field("lsirdyie", &self.lsirdyie())
                .field("lserdyie", &self.lserdyie())
                .field("hsirdyie", &self.hsirdyie())
                .field("hserdyie", &self.hserdyie())
                .field("hsipllrdyie", &self.hsipllrdyie())
                .field("hsipllunlockdetie", &self.hsipllunlockdetie())
                .field("rtcrstie", &self.rtcrstie())
                .field("wdgrstie", &self.wdgrstie())
                .field("lpurstie", &self.lpurstie())
                .field("lcdrstie", &self.lcdrstie())
                .field("lcscrstie", &self.lcscrstie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cier {{ lsirdyie: {=bool:?}, lserdyie: {=bool:?}, hsirdyie: {=bool:?}, hserdyie: {=bool:?}, hsipllrdyie: {=bool:?}, hsipllunlockdetie: {=bool:?}, rtcrstie: {=bool:?}, wdgrstie: {=bool:?}, lpurstie: {=bool:?}, lcdrstie: {=bool:?}, lcscrstie: {=bool:?} }}",
                self.lsirdyie(),
                self.lserdyie(),
                self.hsirdyie(),
                self.hserdyie(),
                self.hsipllrdyie(),
                self.hsipllunlockdetie(),
                self.rtcrstie(),
                self.wdgrstie(),
                self.lpurstie(),
                self.lcdrstie(),
                self.lcscrstie()
            )
        }
    }
    #[doc = "CIFR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cifr(pub u32);
    impl Cifr {
        #[doc = "LSI Ready Interrupt flag Set by hardware when LSI clock becomes stable. 0: No clock ready interrupt caused by the internal RC 32 KHz oscillator 1: Clock ready interrupt caused by the internal RC 32 kHz oscillator."]
        #[must_use]
        #[inline(always)]
        pub const fn lsirdyf(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "LSI Ready Interrupt flag Set by hardware when LSI clock becomes stable. 0: No clock ready interrupt caused by the internal RC 32 KHz oscillator 1: Clock ready interrupt caused by the internal RC 32 kHz oscillator."]
        #[inline(always)]
        pub const fn set_lsirdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "LSE Ready Interrupt Flag. Set by hardware when LSE clock becomes stable. 0: No clock ready interrupt caused by the LSE oscillator 1: Clock ready interrupt caused by the LSE oscillator."]
        #[must_use]
        #[inline(always)]
        pub const fn lserdyf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "LSE Ready Interrupt Flag. Set by hardware when LSE clock becomes stable. 0: No clock ready interrupt caused by the LSE oscillator 1: Clock ready interrupt caused by the LSE oscillator."]
        #[inline(always)]
        pub const fn set_lserdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "HSI Ready Interrupt Flag. Set by hardware when HSI becomes stable. 0: No clock ready interrupt caused by the HSI oscillator 1: Clock ready interrupt caused by the HSI oscillator."]
        #[must_use]
        #[inline(always)]
        pub const fn hsirdyf(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "HSI Ready Interrupt Flag. Set by hardware when HSI becomes stable. 0: No clock ready interrupt caused by the HSI oscillator 1: Clock ready interrupt caused by the HSI oscillator."]
        #[inline(always)]
        pub const fn set_hsirdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "HSE Ready Interrupt Flag. Set by hardware when HSE becomes stable. 0: No clock ready interrupt caused by the HSE oscillator 1: Clock ready interrupt caused by the HSE oscillator."]
        #[must_use]
        #[inline(always)]
        pub const fn hserdyf(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "HSE Ready Interrupt Flag. Set by hardware when HSE becomes stable. 0: No clock ready interrupt caused by the HSE oscillator 1: Clock ready interrupt caused by the HSE oscillator."]
        #[inline(always)]
        pub const fn set_hserdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "HSI PLL Ready Interrupt Flag. Set by hardware when HSI PLL 64MHz becomes stable. 0: No clock ready interrupt caused by the HSI PLL64 MHz oscillator 1: Clock ready interrupt caused by the HSI PLL64 MHz oscillator."]
        #[must_use]
        #[inline(always)]
        pub const fn hsipllrdyf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "HSI PLL Ready Interrupt Flag. Set by hardware when HSI PLL 64MHz becomes stable. 0: No clock ready interrupt caused by the HSI PLL64 MHz oscillator 1: Clock ready interrupt caused by the HSI PLL64 MHz oscillator."]
        #[inline(always)]
        pub const fn set_hsipllrdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "HSIPLLUNLOCKDETF: HSI PLL unlock detection Interrupt Flag."]
        #[must_use]
        #[inline(always)]
        pub const fn hsipllunlockdetf(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "HSIPLLUNLOCKDETF: HSI PLL unlock detection Interrupt Flag."]
        #[inline(always)]
        pub const fn set_hsipllunlockdetf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "RTC reset end Interrupt Flag. Raised when reset is released on 32kHz clock."]
        #[must_use]
        #[inline(always)]
        pub const fn rtcrstf(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "RTC reset end Interrupt Flag. Raised when reset is released on 32kHz clock."]
        #[inline(always)]
        pub const fn set_rtcrstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "WDG reset end Interrupt Flag. Raised when reset is released on 32kHz clock."]
        #[must_use]
        #[inline(always)]
        pub const fn wdgrstf(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "WDG reset end Interrupt Flag. Raised when reset is released on 32kHz clock."]
        #[inline(always)]
        pub const fn set_wdgrstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "LPUART reset end Interrupt Flag. Raised when reset is released on 32kHz clock."]
        #[must_use]
        #[inline(always)]
        pub const fn lpurstf(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "LPUART reset end Interrupt Flag. Raised when reset is released on 32kHz clock."]
        #[inline(always)]
        pub const fn set_lpurstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "LCD reset end Interrupt Flag. Raised when reset is released on 32kHz clock."]
        #[must_use]
        #[inline(always)]
        pub const fn lcdrstf(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "LCD reset end Interrupt Flag. Raised when reset is released on 32kHz clock."]
        #[inline(always)]
        pub const fn set_lcdrstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "LCSC reset end Interrupt Flag. Raised when reset is released on 32kHz clock."]
        #[must_use]
        #[inline(always)]
        pub const fn lcscrstf(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "LCSC reset end Interrupt Flag. Raised when reset is released on 32kHz clock."]
        #[inline(always)]
        pub const fn set_lcscrstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Cifr {
        #[inline(always)]
        fn default() -> Cifr {
            Cifr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cifr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cifr")
                .field("lsirdyf", &self.lsirdyf())
                .field("lserdyf", &self.lserdyf())
                .field("hsirdyf", &self.hsirdyf())
                .field("hserdyf", &self.hserdyf())
                .field("hsipllrdyf", &self.hsipllrdyf())
                .field("hsipllunlockdetf", &self.hsipllunlockdetf())
                .field("rtcrstf", &self.rtcrstf())
                .field("wdgrstf", &self.wdgrstf())
                .field("lpurstf", &self.lpurstf())
                .field("lcdrstf", &self.lcdrstf())
                .field("lcscrstf", &self.lcscrstf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cifr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cifr {{ lsirdyf: {=bool:?}, lserdyf: {=bool:?}, hsirdyf: {=bool:?}, hserdyf: {=bool:?}, hsipllrdyf: {=bool:?}, hsipllunlockdetf: {=bool:?}, rtcrstf: {=bool:?}, wdgrstf: {=bool:?}, lpurstf: {=bool:?}, lcdrstf: {=bool:?}, lcscrstf: {=bool:?} }}",
                self.lsirdyf(),
                self.lserdyf(),
                self.hsirdyf(),
                self.hserdyf(),
                self.hsipllrdyf(),
                self.hsipllunlockdetf(),
                self.rtcrstf(),
                self.wdgrstf(),
                self.lpurstf(),
                self.lcdrstf(),
                self.lcscrstf()
            )
        }
    }
    #[doc = "CR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Internal Low Speed oscillator enable Set and reset by software. Reset source only for this field: PORESETn 0: LSI RC oscillator OFF 1: LSI RC oscillator ON."]
        #[must_use]
        #[inline(always)]
        pub const fn lsion(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Internal Low Speed oscillator enable Set and reset by software. Reset source only for this field: PORESETn 0: LSI RC oscillator OFF 1: LSI RC oscillator ON."]
        #[inline(always)]
        pub const fn set_lsion(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Internal Low Speed oscillator Ready Set and reset by hardware to indicate when the Low Speed Internal RC oscillator is stable. Reset source only for this field: PORESETn 0: LSI RC oscillator not ready 1: LSI RC oscillator ready."]
        #[must_use]
        #[inline(always)]
        pub const fn lsirdy(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Internal Low Speed oscillator Ready Set and reset by hardware to indicate when the Low Speed Internal RC oscillator is stable. Reset source only for this field: PORESETn 0: LSI RC oscillator not ready 1: LSI RC oscillator ready."]
        #[inline(always)]
        pub const fn set_lsirdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "External Low Speed Clock enable. Set and reset by software. Reset source only for this field: PORESETn 0: LSE oscillator OFF 1: LSE oscillator ON Note that enablng this bit, the configuration of PB12 and PB13 will be bypassed (whatever DFTMUX or AF selection)."]
        #[must_use]
        #[inline(always)]
        pub const fn lseon(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "External Low Speed Clock enable. Set and reset by software. Reset source only for this field: PORESETn 0: LSE oscillator OFF 1: LSE oscillator ON Note that enablng this bit, the configuration of PB12 and PB13 will be bypassed (whatever DFTMUX or AF selection)."]
        #[inline(always)]
        pub const fn set_lseon(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "External Low Speed Clock ready flag. Set by hardware to indicate that LSE oscillator is stable. 0: LSE oscillator not ready 1: LSE oscillator ready."]
        #[must_use]
        #[inline(always)]
        pub const fn lserdy(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "External Low Speed Clock ready flag. Set by hardware to indicate that LSE oscillator is stable. 0: LSE oscillator not ready 1: LSE oscillator ready."]
        #[inline(always)]
        pub const fn set_lserdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "External Low Speed Clock bypass. Set and reset by software. Reset source only for this field: PORESETn 0: LSE oscillator bypass OFF 1: LSE oscillator bypass ON Note that enablng this bit, the configuration of PB13 will be bypassed (whatever DFTMUX or AF selection)."]
        #[must_use]
        #[inline(always)]
        pub const fn lsebyp(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "External Low Speed Clock bypass. Set and reset by software. Reset source only for this field: PORESETn 0: LSE oscillator bypass OFF 1: LSE oscillator bypass ON Note that enablng this bit, the configuration of PB13 will be bypassed (whatever DFTMUX or AF selection)."]
        #[inline(always)]
        pub const fn set_lsebyp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Lock detector Nstop value When start_stop signal is high; a counter is incremented every 16 MHz clock cycle. When the counter reaches (NSTOP+1) x 64 value, the lock_det signal is set high indicating that the PLL is locked. As soon as the start_stop signal is low the counter is reset to 0."]
        #[must_use]
        #[inline(always)]
        pub const fn lockdet_nstop(&self) -> u8 {
            let val = (self.0 >> 7usize) & 0x07;
            val as u8
        }
        #[doc = "Lock detector Nstop value When start_stop signal is high; a counter is incremented every 16 MHz clock cycle. When the counter reaches (NSTOP+1) x 64 value, the lock_det signal is set high indicating that the PLL is locked. As soon as the start_stop signal is low the counter is reset to 0."]
        #[inline(always)]
        pub const fn set_lockdet_nstop(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 7usize)) | (((val as u32) & 0x07) << 7usize);
        }
        #[doc = "Internal High Speed clock ready flag. Set by hardware to indicate that internal RC 64MHz oscillator is stable. This bit is activated only if the RC is enabled by HSION (it is not activated if the RC is enabled by an IP request). 0: internal RC 64 MHz oscillator not ready 1: internal RC 64 MHz oscillator ready."]
        #[must_use]
        #[inline(always)]
        pub const fn hsirdy(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Internal High Speed clock ready flag. Set by hardware to indicate that internal RC 64MHz oscillator is stable. This bit is activated only if the RC is enabled by HSION (it is not activated if the RC is enabled by an IP request). 0: internal RC 64 MHz oscillator not ready 1: internal RC 64 MHz oscillator ready."]
        #[inline(always)]
        pub const fn set_hsirdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "External High Speed Clock Buffer for PLL RF enable. Set and reset by software. 0: HSE PLL Buffer OFF 1: HSE PLL Buffer ON (default)."]
        #[must_use]
        #[inline(always)]
        pub const fn hsepllbufon(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "External High Speed Clock Buffer for PLL RF enable. Set and reset by software. 0: HSE PLL Buffer OFF 1: HSE PLL Buffer ON (default)."]
        #[inline(always)]
        pub const fn set_hsepllbufon(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Internal High Speed Clock PLL enable 0: PLL is OFF 1: PLL is ON."]
        #[must_use]
        #[inline(always)]
        pub const fn hsipllon(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Internal High Speed Clock PLL enable 0: PLL is OFF 1: PLL is ON."]
        #[inline(always)]
        pub const fn set_hsipllon(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Internal High Speed Clock PLL ready flag. 0: PLL is unlocked 1: PLL is locked."]
        #[must_use]
        #[inline(always)]
        pub const fn hsipllrdy(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Internal High Speed Clock PLL ready flag. 0: PLL is unlocked 1: PLL is locked."]
        #[inline(always)]
        pub const fn set_hsipllrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Force MRSUBG accurate clock ready status (for debug purpose) 0: no effect 1: active_transmission is force to '1' whatever the HSIPLLRDY/HSE status."]
        #[must_use]
        #[inline(always)]
        pub const fn fmrat(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Force MRSUBG accurate clock ready status (for debug purpose) 0: no effect 1: active_transmission is force to '1' whatever the HSIPLLRDY/HSE status."]
        #[inline(always)]
        pub const fn set_fmrat(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "External High Speed Clock enable. Set and reset by software. in low power mode, HSE is turned off. HSE is turned ON only when RFSUBG LDO is Ready 0: HSE oscillator OFF 1: HSE oscillator ON."]
        #[must_use]
        #[inline(always)]
        pub const fn hseon(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "External High Speed Clock enable. Set and reset by software. in low power mode, HSE is turned off. HSE is turned ON only when RFSUBG LDO is Ready 0: HSE oscillator OFF 1: HSE oscillator ON."]
        #[inline(always)]
        pub const fn set_hseon(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "External High Speed Clock ready flag. Set by hardware to indicate that HSE oscillator is stable. 0: HSE oscillator not ready 1: HSE oscillator ready."]
        #[must_use]
        #[inline(always)]
        pub const fn hserdy(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "External High Speed Clock ready flag. Set by hardware to indicate that HSE oscillator is stable. 0: HSE oscillator not ready 1: HSE oscillator ready."]
        #[inline(always)]
        pub const fn set_hserdy(&mut self, val: bool) {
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
                .field("lsion", &self.lsion())
                .field("lsirdy", &self.lsirdy())
                .field("lseon", &self.lseon())
                .field("lserdy", &self.lserdy())
                .field("lsebyp", &self.lsebyp())
                .field("lockdet_nstop", &self.lockdet_nstop())
                .field("hsirdy", &self.hsirdy())
                .field("hsepllbufon", &self.hsepllbufon())
                .field("hsipllon", &self.hsipllon())
                .field("hsipllrdy", &self.hsipllrdy())
                .field("fmrat", &self.fmrat())
                .field("hseon", &self.hseon())
                .field("hserdy", &self.hserdy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ lsion: {=bool:?}, lsirdy: {=bool:?}, lseon: {=bool:?}, lserdy: {=bool:?}, lsebyp: {=bool:?}, lockdet_nstop: {=u8:?}, hsirdy: {=bool:?}, hsepllbufon: {=bool:?}, hsipllon: {=bool:?}, hsipllrdy: {=bool:?}, fmrat: {=bool:?}, hseon: {=bool:?}, hserdy: {=bool:?} }}",
                self.lsion(),
                self.lsirdy(),
                self.lseon(),
                self.lserdy(),
                self.lsebyp(),
                self.lockdet_nstop(),
                self.hsirdy(),
                self.hsepllbufon(),
                self.hsipllon(),
                self.hsipllrdy(),
                self.fmrat(),
                self.hseon(),
                self.hserdy()
            )
        }
    }
    #[doc = "CSCMDR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cscmdr(pub u32);
    impl Cscmdr {
        #[doc = "Request for system clock switching Cleared by hardware when system clock frequency switch is done 0: To cancel an ongiong request - still possible until IRQ assertion 1: To update the system clock frequency."]
        #[must_use]
        #[inline(always)]
        pub const fn request(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Request for system clock switching Cleared by hardware when system clock frequency switch is done 0: To cancel an ongiong request - still possible until IRQ assertion 1: To update the system clock frequency."]
        #[inline(always)]
        pub const fn set_request(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "system clock frequency selection request 000: div1 (HSI 64M / HSE) (48M) 001: div2 (HSI 32M / HSE (24M*) 010: div4/div3 (HSI/HSE) (16M) 011: div8/div6 (HSI/HSE) (8M) * 100: div16/div12 (HSI/HSE) (4M) * 101: div32/div24 (HSI/HSE) (2M) * 110: div64/div48 (HSI/HSE) (1M) * Note: behavior depends on depending on CFGR.HSESEL and (*) APB2ENR.MRSUBGEN or LPAWUREN."]
        #[must_use]
        #[inline(always)]
        pub const fn clksysdiv_req(&self) -> super::vals::Clksysdiv {
            let val = (self.0 >> 1usize) & 0x07;
            super::vals::Clksysdiv::from_bits(val as u8)
        }
        #[doc = "system clock frequency selection request 000: div1 (HSI 64M / HSE) (48M) 001: div2 (HSI 32M / HSE (24M*) 010: div4/div3 (HSI/HSE) (16M) 011: div8/div6 (HSI/HSE) (8M) * 100: div16/div12 (HSI/HSE) (4M) * 101: div32/div24 (HSI/HSE) (2M) * 110: div64/div48 (HSI/HSE) (1M) * Note: behavior depends on depending on CFGR.HSESEL and (*) APB2ENR.MRSUBGEN or LPAWUREN."]
        #[inline(always)]
        pub const fn set_clksysdiv_req(&mut self, val: super::vals::Clksysdiv) {
            self.0 = (self.0 & !(0x07 << 1usize)) | (((val.to_bits() as u32) & 0x07) << 1usize);
        }
        #[doc = "Status of clock switch sequence 00: IDLE no switch requested 01: ONGOING clock frequency switch is ongoing 10: DONE clock frequency switch done 11: Reserved."]
        #[must_use]
        #[inline(always)]
        pub const fn status(&self) -> super::vals::Status {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Status::from_bits(val as u8)
        }
        #[doc = "Status of clock switch sequence 00: IDLE no switch requested 01: ONGOING clock frequency switch is ongoing 10: DONE clock frequency switch done 11: Reserved."]
        #[inline(always)]
        pub const fn set_status(&mut self, val: super::vals::Status) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "End of sequence Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the clock system switch. 0: End of sequence interrupt disabled 1: End of sequence interrupt enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn eofseq_ie(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "End of sequence Interrupt Enable. Set and reset by software to enable/disable interrupt caused by the clock system switch. 0: End of sequence interrupt disabled 1: End of sequence interrupt enabled."]
        #[inline(always)]
        pub const fn set_eofseq_ie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "End of Sequence flag Set by hardware when clock system swtich is ended 0: No end of sequence event occured 1: End of sequece event occured."]
        #[must_use]
        #[inline(always)]
        pub const fn eofseq_irq(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "End of Sequence flag Set by hardware when clock system swtich is ended 0: No end of sequence event occured 1: End of sequece event occured."]
        #[inline(always)]
        pub const fn set_eofseq_irq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for Cscmdr {
        #[inline(always)]
        fn default() -> Cscmdr {
            Cscmdr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cscmdr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cscmdr")
                .field("request", &self.request())
                .field("clksysdiv_req", &self.clksysdiv_req())
                .field("status", &self.status())
                .field("eofseq_ie", &self.eofseq_ie())
                .field("eofseq_irq", &self.eofseq_irq())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cscmdr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cscmdr {{ request: {=bool:?}, clksysdiv_req: {:?}, status: {:?}, eofseq_ie: {=bool:?}, eofseq_irq: {=bool:?} }}",
                self.request(),
                self.clksysdiv_req(),
                self.status(),
                self.eofseq_ie(),
                self.eofseq_irq()
            )
        }
    }
    #[doc = "CSR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csr(pub u32);
    impl Csr {
        #[doc = "Remove reset flag Set by software to clear the value of the reset flags. It auto clears by HW after clearing reason flags 0: Nothing done 1: Reset the value of the reset flags."]
        #[must_use]
        #[inline(always)]
        pub const fn rmvf(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Remove reset flag Set by software to clear the value of the reset flags. It auto clears by HW after clearing reason flags 0: Nothing done 1: Reset the value of the reset flags."]
        #[inline(always)]
        pub const fn set_rmvf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "SYSTEM reset flag Reset by software by writing the RMVF bit. Set by hardware when a reset from pad occurs. 0: No reset from pad occurred 1: Reset from pad occurred."]
        #[must_use]
        #[inline(always)]
        pub const fn padrstf(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "SYSTEM reset flag Reset by software by writing the RMVF bit. Set by hardware when a reset from pad occurs. 0: No reset from pad occurred 1: Reset from pad occurred."]
        #[inline(always)]
        pub const fn set_padrstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "POWER reset flag Reset by software by writing the RMVF bit. Set by hardware when a power reset occurs from LPMURESET block. 0: No POWER reset occurred 1: POWER reset occurred."]
        #[must_use]
        #[inline(always)]
        pub const fn porrstf(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "POWER reset flag Reset by software by writing the RMVF bit. Set by hardware when a power reset occurs from LPMURESET block. 0: No POWER reset occurred 1: POWER reset occurred."]
        #[inline(always)]
        pub const fn set_porrstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Software reset flag Reset by software by writing the RMVF bit. Set by hardware when a software reset occurs. 0: No software reset occurred 1: Software reset occurred."]
        #[must_use]
        #[inline(always)]
        pub const fn sftrstf(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Software reset flag Reset by software by writing the RMVF bit. Set by hardware when a software reset occurs. 0: No software reset occurred 1: Software reset occurred."]
        #[inline(always)]
        pub const fn set_sftrstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Watchdog reset flag Reset by software by writing the RMVF bit. Set by hardware when a watchdog reset from V33 domain occurs. 0: No watchdog reset occurred 1: Watchdog reset occurred."]
        #[must_use]
        #[inline(always)]
        pub const fn wdgrstf(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Watchdog reset flag Reset by software by writing the RMVF bit. Set by hardware when a watchdog reset from V33 domain occurs. 0: No watchdog reset occurred 1: Watchdog reset occurred."]
        #[inline(always)]
        pub const fn set_wdgrstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "LOCK UP reset flag from CM0 Reset by software by writing the RMVF bit. Set by hardware from unrecoverable exception CPU. It reset V12i domain, FLASH controller and peripherals. 0: No lockup reset occurred 1: lockup reset occurred."]
        #[must_use]
        #[inline(always)]
        pub const fn lockuprstf(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "LOCK UP reset flag from CM0 Reset by software by writing the RMVF bit. Set by hardware from unrecoverable exception CPU. It reset V12i domain, FLASH controller and peripherals. 0: No lockup reset occurred 1: lockup reset occurred."]
        #[inline(always)]
        pub const fn set_lockuprstf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Csr {
        #[inline(always)]
        fn default() -> Csr {
            Csr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csr")
                .field("rmvf", &self.rmvf())
                .field("padrstf", &self.padrstf())
                .field("porrstf", &self.porrstf())
                .field("sftrstf", &self.sftrstf())
                .field("wdgrstf", &self.wdgrstf())
                .field("lockuprstf", &self.lockuprstf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csr {{ rmvf: {=bool:?}, padrstf: {=bool:?}, porrstf: {=bool:?}, sftrstf: {=bool:?}, wdgrstf: {=bool:?}, lockuprstf: {=bool:?} }}",
                self.rmvf(),
                self.padrstf(),
                self.porrstf(),
                self.sftrstf(),
                self.wdgrstf(),
                self.lockuprstf()
            )
        }
    }
    #[doc = "CSSWCR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csswcr(pub u32);
    impl Csswcr {
        #[doc = "Low Speed oscillator trimming by SW enable Set and reset by software. Reset source only for this field: PORESETn 0: LSI oscillator Bias trimming by SW disabled 1: LSI oscillator Bias trimming by SW enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn lsiswtrimen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Low Speed oscillator trimming by SW enable Set and reset by software. Reset source only for this field: PORESETn 0: LSI oscillator Bias trimming by SW disabled 1: LSI oscillator Bias trimming by SW enabled."]
        #[inline(always)]
        pub const fn set_lsiswtrimen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Low Speed Internal clock trimming value to set by SW Reset source only for this field: PORESETn."]
        #[must_use]
        #[inline(always)]
        pub const fn lsiswbw(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x0f;
            val as u8
        }
        #[doc = "Low Speed Internal clock trimming value to set by SW Reset source only for this field: PORESETn."]
        #[inline(always)]
        pub const fn set_lsiswbw(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 1usize)) | (((val as u32) & 0x0f) << 1usize);
        }
        #[doc = "Maximum Crystal gm for Low Speed External XO (to connect to XTDRV of 32kHz LSE XO => into IO V33?) to amplify drinving capacity modulation Set by software. Reset source only for this field: PORESETn 00: 0.0, low drive capability 01: 0.1, medium low drive capability 10: 1.0, medium high drive capability 11: 1.1, highdrive capability."]
        #[must_use]
        #[inline(always)]
        pub const fn lsedrv(&self) -> super::vals::Lsedrv {
            let val = (self.0 >> 5usize) & 0x03;
            super::vals::Lsedrv::from_bits(val as u8)
        }
        #[doc = "Maximum Crystal gm for Low Speed External XO (to connect to XTDRV of 32kHz LSE XO => into IO V33?) to amplify drinving capacity modulation Set by software. Reset source only for this field: PORESETn 00: 0.0, low drive capability 01: 0.1, medium low drive capability 10: 1.0, medium high drive capability 11: 1.1, highdrive capability."]
        #[inline(always)]
        pub const fn set_lsedrv(&mut self, val: super::vals::Lsedrv) {
            self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u32) & 0x03) << 5usize);
        }
        #[doc = "High Speed oscillator trimming by SW enable Set and reset by software. 0: HSI oscillator Bias trimming by SW disabled 1: HSI oscillator Bias trimming by SW enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn hsiswtrimen(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "High Speed oscillator trimming by SW enable Set and reset by software. 0: HSI oscillator Bias trimming by SW disabled 1: HSI oscillator Bias trimming by SW enabled."]
        #[inline(always)]
        pub const fn set_hsiswtrimen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "High Speed Internal clock trimming value to set by SW."]
        #[must_use]
        #[inline(always)]
        pub const fn hsitrimsw(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x3f;
            val as u8
        }
        #[doc = "High Speed Internal clock trimming value to set by SW."]
        #[inline(always)]
        pub const fn set_hsitrimsw(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 24usize)) | (((val as u32) & 0x3f) << 24usize);
        }
    }
    impl Default for Csswcr {
        #[inline(always)]
        fn default() -> Csswcr {
            Csswcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csswcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csswcr")
                .field("lsiswtrimen", &self.lsiswtrimen())
                .field("lsiswbw", &self.lsiswbw())
                .field("lsedrv", &self.lsedrv())
                .field("hsiswtrimen", &self.hsiswtrimen())
                .field("hsitrimsw", &self.hsitrimsw())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csswcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csswcr {{ lsiswtrimen: {=bool:?}, lsiswbw: {=u8:?}, lsedrv: {:?}, hsiswtrimen: {=bool:?}, hsitrimsw: {=u8:?} }}",
                self.lsiswtrimen(),
                self.lsiswbw(),
                self.lsedrv(),
                self.hsiswtrimen(),
                self.hsitrimsw()
            )
        }
    }
    #[doc = "Clock debug register. Undocumented in RM0511 (0x64-0x90 reserved there), from the SVD."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dbgr(pub u32);
    impl Dbgr {
        #[doc = "used for debug or test 0: No effect (default) 1: HSI forced off."]
        #[must_use]
        #[inline(always)]
        pub const fn dbghsioff(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "used for debug or test 0: No effect (default) 1: HSI forced off."]
        #[inline(always)]
        pub const fn set_dbghsioff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "used for debug mode with HSI bypassed by HSE 0: No effect (default) 1: HSI bypassed HSE."]
        #[must_use]
        #[inline(always)]
        pub const fn dbgbyphsi(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "used for debug mode with HSI bypassed by HSE 0: No effect (default) 1: HSI bypassed HSE."]
        #[inline(always)]
        pub const fn set_dbgbyphsi(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "used for debug mode with HSE bypassed by FXTAL_IN clock and ZIV12 output used. 0: No effect (default) 1: HSE bypassed by FXTAL_IN clock and ZIV12 output used."]
        #[must_use]
        #[inline(always)]
        pub const fn dbgxoext(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "used for debug mode with HSE bypassed by FXTAL_IN clock and ZIV12 output used. 0: No effect (default) 1: HSE bypassed by FXTAL_IN clock and ZIV12 output used."]
        #[inline(always)]
        pub const fn set_dbgxoext(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "FORCEXO48MREADY Force XO48M Ready input signal This bit is for debug and force the XO48M ready input, in order to bypass XO48M comparators. 0: No effect (default) 1: Force XOREADY=1."]
        #[must_use]
        #[inline(always)]
        pub const fn forcexo48mready(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "FORCEXO48MREADY Force XO48M Ready input signal This bit is for debug and force the XO48M ready input, in order to bypass XO48M comparators. 0: No effect (default) 1: Force XOREADY=1."]
        #[inline(always)]
        pub const fn set_forcexo48mready(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
    }
    impl Default for Dbgr {
        #[inline(always)]
        fn default() -> Dbgr {
            Dbgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dbgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dbgr")
                .field("dbghsioff", &self.dbghsioff())
                .field("dbgbyphsi", &self.dbgbyphsi())
                .field("dbgxoext", &self.dbgxoext())
                .field("forcexo48mready", &self.forcexo48mready())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dbgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dbgr {{ dbghsioff: {=bool:?}, dbgbyphsi: {=bool:?}, dbgxoext: {=bool:?}, forcexo48mready: {=bool:?} }}",
                self.dbghsioff(),
                self.dbgbyphsi(),
                self.dbgxoext(),
                self.forcexo48mready()
            )
        }
    }
    #[doc = "Internal clock sources calibration register. Undocumented in RM0511 (0x04 reserved there), from the CMSIS header and SVD."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Icscr(pub u32);
    impl Icscr {
        #[doc = "Low Speed oscillator trimming enable Set and reset by software. Reset source only for this field: PORESETn 0: LSI oscillator Bias trimming disabled 1: LSI oscillator Bias trimming enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn lsitrimen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Low Speed oscillator trimming enable Set and reset by software. Reset source only for this field: PORESETn 0: LSI oscillator Bias trimming disabled 1: LSI oscillator Bias trimming enabled."]
        #[inline(always)]
        pub const fn set_lsitrimen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "LSITRIMOK: Low Speed oscillator trimming OK Set and reset by hardware to indicate when the Low Speed Internal RC oscillator has reached an optimal trimming of its bias current; this bit is only valid when LSITRIMEN is active. 0: LSI Bias trimming (LSIBW) is not good 1: LSI Bias trimming (LSIBW) value is OK."]
        #[must_use]
        #[inline(always)]
        pub const fn lsitrimok(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "LSITRIMOK: Low Speed oscillator trimming OK Set and reset by hardware to indicate when the Low Speed Internal RC oscillator has reached an optimal trimming of its bias current; this bit is only valid when LSITRIMEN is active. 0: LSI Bias trimming (LSIBW) is not good 1: LSI Bias trimming (LSIBW) value is OK."]
        #[inline(always)]
        pub const fn set_lsitrimok(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Trimming in test mode The value stored is the correspondent Engi Byte and represents the actual value driving the input of the hardware macro. This value is loaded soon after the completion of the Option Byte Loading procedure. This field is directly writeable only in Test Mode."]
        #[must_use]
        #[inline(always)]
        pub const fn lsibw(&self) -> u8 {
            let val = (self.0 >> 2usize) & 0x0f;
            val as u8
        }
        #[doc = "Trimming in test mode The value stored is the correspondent Engi Byte and represents the actual value driving the input of the hardware macro. This value is loaded soon after the completion of the Option Byte Loading procedure. This field is directly writeable only in Test Mode."]
        #[inline(always)]
        pub const fn set_lsibw(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 2usize)) | (((val as u32) & 0x0f) << 2usize);
        }
        #[doc = "ICSCR\\[18:16\\]
= HSITRIMOFS\\[2:0\\]: High Speed oscillator signed trimming offset 000: 0 (+ 0 MHz / default) 001: 1 (-0.5 MHz) 010: 2 (-1MHz) 011: 3 (-1.5 MHz) 100: -1 (+2 MHz) 101: -2 (+1.5MHz) 110: -3 (+1 MHz) 111: -4 (+0.5 MHz)."]
        #[must_use]
        #[inline(always)]
        pub const fn hsitrimofs(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x07;
            val as u8
        }
        #[doc = "ICSCR\\[18:16\\]
= HSITRIMOFS\\[2:0\\]: High Speed oscillator signed trimming offset 000: 0 (+ 0 MHz / default) 001: 1 (-0.5 MHz) 010: 2 (-1MHz) 011: 3 (-1.5 MHz) 100: -1 (+2 MHz) 101: -2 (+1.5MHz) 110: -3 (+1 MHz) 111: -4 (+0.5 MHz)."]
        #[inline(always)]
        pub const fn set_hsitrimofs(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val as u32) & 0x07) << 16usize);
        }
        #[doc = "High Speed Internal clock trimming. This value is loaded soon after the completion of the Option Byte Loading procedure. When max value 0x3f is set, HSI is less than 64MHz."]
        #[must_use]
        #[inline(always)]
        pub const fn hsitrim(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x3f;
            val as u8
        }
        #[doc = "High Speed Internal clock trimming. This value is loaded soon after the completion of the Option Byte Loading procedure. When max value 0x3f is set, HSI is less than 64MHz."]
        #[inline(always)]
        pub const fn set_hsitrim(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 24usize)) | (((val as u32) & 0x3f) << 24usize);
        }
    }
    impl Default for Icscr {
        #[inline(always)]
        fn default() -> Icscr {
            Icscr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Icscr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Icscr")
                .field("lsitrimen", &self.lsitrimen())
                .field("lsitrimok", &self.lsitrimok())
                .field("lsibw", &self.lsibw())
                .field("hsitrimofs", &self.hsitrimofs())
                .field("hsitrim", &self.hsitrim())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Icscr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Icscr {{ lsitrimen: {=bool:?}, lsitrimok: {=bool:?}, lsibw: {=u8:?}, hsitrimofs: {=u8:?}, hsitrim: {=u8:?} }}",
                self.lsitrimen(),
                self.lsitrimok(),
                self.lsibw(),
                self.hsitrimofs(),
                self.hsitrim()
            )
        }
    }
    #[doc = "KRMR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Krmr(pub u32);
    impl Krmr {
        #[doc = "Variable rate multiplier enable. 0: KRM is disabled, SMPS clock frequency depends only on RCC_CFGR.SMPSDIV (default) 1: KRM is enabled, SMPS clock frequency depends on RCC_CFGR.HSESEL and the KRM dividing ratio. Note: this bit must be 0 when the SMPS is in precharge mode (PWR_CR5.SMPSFBYP=1). Note: before setting this bit, ensure that PWR_SR2.SMPSRDY=1."]
        #[must_use]
        #[inline(always)]
        pub const fn krmen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Variable rate multiplier enable. 0: KRM is disabled, SMPS clock frequency depends only on RCC_CFGR.SMPSDIV (default) 1: KRM is enabled, SMPS clock frequency depends on RCC_CFGR.HSESEL and the KRM dividing ratio. Note: this bit must be 0 when the SMPS is in precharge mode (PWR_CR5.SMPSFBYP=1). Note: before setting this bit, ensure that PWR_SR2.SMPSRDY=1."]
        #[inline(always)]
        pub const fn set_krmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "SMPS clock dividing ratio, used when KRMEN=1: SMPS clock = CLK_ROOT (selected by RCC_CFGR.HSESEL) divided by KRM. 0x00 to 0x08: CLK_ROOT/8, 0x09 to 0x10: CLK_ROOT/9 to CLK_ROOT/16, 0x11 to 0x1F: reserved. Note: the SMPS clock frequency must be in the range 4 to 8 MHz."]
        #[must_use]
        #[inline(always)]
        pub const fn krm(&self) -> super::vals::Krm {
            let val = (self.0 >> 1usize) & 0x1f;
            super::vals::Krm::from_bits(val as u8)
        }
        #[doc = "SMPS clock dividing ratio, used when KRMEN=1: SMPS clock = CLK_ROOT (selected by RCC_CFGR.HSESEL) divided by KRM. 0x00 to 0x08: CLK_ROOT/8, 0x09 to 0x10: CLK_ROOT/9 to CLK_ROOT/16, 0x11 to 0x1F: reserved. Note: the SMPS clock frequency must be in the range 4 to 8 MHz."]
        #[inline(always)]
        pub const fn set_krm(&mut self, val: super::vals::Krm) {
            self.0 = (self.0 & !(0x1f << 1usize)) | (((val.to_bits() as u32) & 0x1f) << 1usize);
        }
    }
    impl Default for Krmr {
        #[inline(always)]
        fn default() -> Krmr {
            Krmr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Krmr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Krmr")
                .field("krmen", &self.krmen())
                .field("krm", &self.krm())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Krmr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Krmr {{ krmen: {=bool:?}, krm: {:?} }}", self.krmen(), self.krm())
        }
    }
    #[doc = "RFHSECR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rfhsecr(pub u32);
    impl Rfhsecr {
        #[doc = "RF-HSE capacitor bank tuning Set by option byte loading soon after Power On Reset."]
        #[must_use]
        #[inline(always)]
        pub const fn xotune(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "RF-HSE capacitor bank tuning Set by option byte loading soon after Power On Reset."]
        #[inline(always)]
        pub const fn set_xotune(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "RF-HSE Amplitude Control Ready output."]
        #[must_use]
        #[inline(always)]
        pub const fn amplready(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "RF-HSE Amplitude Control Ready output."]
        #[inline(always)]
        pub const fn set_amplready(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
    }
    impl Default for Rfhsecr {
        #[inline(always)]
        fn default() -> Rfhsecr {
            Rfhsecr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rfhsecr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rfhsecr")
                .field("xotune", &self.xotune())
                .field("amplready", &self.amplready())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rfhsecr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rfhsecr {{ xotune: {=u8:?}, amplready: {=bool:?} }}",
                self.xotune(),
                self.amplready()
            )
        }
    }
    #[doc = "RFSWHSECR register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rfswhsecr(pub u32);
    impl Rfswhsecr {
        #[doc = "HSE XO core current multiplying factor (RM GMC\\[4:0\\]). IcoreHSE = GMC_MULT x GMC_REF. Set only by software. The RM and CMSIS header define GMC\\[6:0\\]
as a single field; it is split here into GMC_MULT and GMC_REF."]
        #[must_use]
        #[inline(always)]
        pub const fn gmc_mult(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x1f;
            val as u8
        }
        #[doc = "HSE XO core current multiplying factor (RM GMC\\[4:0\\]). IcoreHSE = GMC_MULT x GMC_REF. Set only by software. The RM and CMSIS header define GMC\\[6:0\\]
as a single field; it is split here into GMC_MULT and GMC_REF."]
        #[inline(always)]
        pub const fn set_gmc_mult(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
        }
        #[doc = "HSE XO current control reference (RM GMC\\[6:5\\]). IcoreHSE = GMC_MULT x GMC_REF. Set only by software. Reset value of GMC\\[6:0\\]
is 0x3F: GMC_REF=20 uA, GMC_MULT=31, IcoreHSE=620 uA."]
        #[must_use]
        #[inline(always)]
        pub const fn gmc_ref(&self) -> super::vals::GmcRef {
            let val = (self.0 >> 5usize) & 0x03;
            super::vals::GmcRef::from_bits(val as u8)
        }
        #[doc = "HSE XO current control reference (RM GMC\\[6:5\\]). IcoreHSE = GMC_MULT x GMC_REF. Set only by software. Reset value of GMC\\[6:0\\]
is 0x3F: GMC_REF=20 uA, GMC_MULT=31, IcoreHSE=620 uA."]
        #[inline(always)]
        pub const fn set_gmc_ref(&mut self, val: super::vals::GmcRef) {
            self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u32) & 0x03) << 5usize);
        }
        #[doc = "RF-HSE capacitor bank tuning by SW enable Set by software."]
        #[must_use]
        #[inline(always)]
        pub const fn swxotuneen(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "RF-HSE capacitor bank tuning by SW enable Set by software."]
        #[inline(always)]
        pub const fn set_swxotuneen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "RF-HSE capacitor bank tuning value by SW Set by software."]
        #[must_use]
        #[inline(always)]
        pub const fn swxotune(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x3f;
            val as u8
        }
        #[doc = "RF-HSE capacitor bank tuning value by SW Set by software."]
        #[inline(always)]
        pub const fn set_swxotune(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val as u32) & 0x3f) << 8usize);
        }
        #[doc = "RF-HSE Startup current Set by software Default value 2."]
        #[must_use]
        #[inline(always)]
        pub const fn istartup(&self) -> u8 {
            let val = (self.0 >> 14usize) & 0x03;
            val as u8
        }
        #[doc = "RF-HSE Startup current Set by software Default value 2."]
        #[inline(always)]
        pub const fn set_istartup(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val as u32) & 0x03) << 14usize);
        }
        #[doc = "RF-HSE Amplitude Control threshold Set by software Default value 0."]
        #[must_use]
        #[inline(always)]
        pub const fn amplthresh(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x07;
            val as u8
        }
        #[doc = "RF-HSE Amplitude Control threshold Set by software Default value 0."]
        #[inline(always)]
        pub const fn set_amplthresh(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 16usize)) | (((val as u32) & 0x07) << 16usize);
        }
    }
    impl Default for Rfswhsecr {
        #[inline(always)]
        fn default() -> Rfswhsecr {
            Rfswhsecr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rfswhsecr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rfswhsecr")
                .field("gmc_mult", &self.gmc_mult())
                .field("gmc_ref", &self.gmc_ref())
                .field("swxotuneen", &self.swxotuneen())
                .field("swxotune", &self.swxotune())
                .field("istartup", &self.istartup())
                .field("amplthresh", &self.amplthresh())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rfswhsecr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rfswhsecr {{ gmc_mult: {=u8:?}, gmc_ref: {:?}, swxotuneen: {=bool:?}, swxotune: {=u8:?}, istartup: {=u8:?}, amplthresh: {=u8:?} }}",
                self.gmc_mult(),
                self.gmc_ref(),
                self.swxotuneen(),
                self.swxotune(),
                self.istartup(),
                self.amplthresh()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ccopre {
        #[doc = "CCO clock is divided by 1."]
        Div1 = 0x0,
        #[doc = "CCO clock is divided by 2."]
        Div2 = 0x01,
        #[doc = "CCO clock is divided by 4."]
        Div4 = 0x02,
        #[doc = "CCO clock is divided by 8."]
        Div8 = 0x03,
        #[doc = "CCO clock is divided by 16."]
        Div16 = 0x04,
        #[doc = "CCO clock is divided by 32."]
        Div32 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Ccopre {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ccopre {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ccopre {
        #[inline(always)]
        fn from(val: u8) -> Ccopre {
            Ccopre::from_bits(val)
        }
    }
    impl From<Ccopre> for u8 {
        #[inline(always)]
        fn from(val: Ccopre) -> u8 {
            Ccopre::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Clkslowsel {
        _RESERVED_0 = 0x0,
        #[doc = "LSE (external oscillator) used as slow clock. Can be kept during Deepstop."]
        Lse = 0x01,
        #[doc = "LSI (internal RC) used as slow clock. Can be kept during Deepstop."]
        Lsi = 0x02,
        #[doc = "CLK_ROOT_DIV divided by 512 used as slow clock."]
        ClkRootDiv512 = 0x03,
    }
    impl Clkslowsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Clkslowsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Clkslowsel {
        #[inline(always)]
        fn from(val: u8) -> Clkslowsel {
            Clkslowsel::from_bits(val)
        }
    }
    impl From<Clkslowsel> for u8 {
        #[inline(always)]
        fn from(val: Clkslowsel) -> u8 {
            Clkslowsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Clksysdiv {
        #[doc = "CLK_SYS is CLK_ROOT."]
        Div1 = 0x0,
        #[doc = "CLK_SYS is CLK_ROOT/2 (forbidden when HSESEL=1 and a radio IP is used)."]
        Div2 = 0x01,
        #[doc = "CLK_SYS is CLK_ROOT/4 (HSESEL=0) or CLK_ROOT/3 (HSESEL=1)."]
        Div4 = 0x02,
        #[doc = "CLK_SYS is CLK_ROOT/8 (HSESEL=0) or CLK_ROOT/6 (HSESEL=1)."]
        Div8 = 0x03,
        #[doc = "CLK_SYS is CLK_ROOT/16 (HSESEL=0) or CLK_ROOT/12 (HSESEL=1)."]
        Div16 = 0x04,
        #[doc = "CLK_SYS is CLK_ROOT/32 (HSESEL=0) or CLK_ROOT/24 (HSESEL=1)."]
        Div32 = 0x05,
        #[doc = "CLK_SYS is CLK_ROOT/64 (HSESEL=0) or CLK_ROOT/48 (HSESEL=1)."]
        Div64 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Clksysdiv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Clksysdiv {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Clksysdiv {
        #[inline(always)]
        fn from(val: u8) -> Clksysdiv {
            Clksysdiv::from_bits(val)
        }
    }
    impl From<Clksysdiv> for u8 {
        #[inline(always)]
        fn from(val: Clksysdiv) -> u8 {
            Clksysdiv::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum GmcRef {
        #[doc = "10 uA current control reference."]
        UA10 = 0x0,
        #[doc = "20 uA current control reference (reset value)."]
        UA20 = 0x01,
        #[doc = "40 uA current control reference. Value 3 also selects 40 uA."]
        UA40 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl GmcRef {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> GmcRef {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for GmcRef {
        #[inline(always)]
        fn from(val: u8) -> GmcRef {
            GmcRef::from_bits(val)
        }
    }
    impl From<GmcRef> for u8 {
        #[inline(always)]
        fn from(val: GmcRef) -> u8 {
            GmcRef::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Krm {
        _RESERVED_0 = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "SMPS clock is CLK_ROOT/8 (8.00 MHz with HSI / 6.00 MHz with HSE). Values 0x00 to 0x07 also select CLK_ROOT/8."]
        Div8 = 0x08,
        #[doc = "SMPS clock is CLK_ROOT/9 (7.11 MHz with HSI / 5.33 MHz with HSE)."]
        Div9 = 0x09,
        #[doc = "SMPS clock is CLK_ROOT/10 (6.40 MHz with HSI / 4.80 MHz with HSE)."]
        Div10 = 0x0a,
        #[doc = "SMPS clock is CLK_ROOT/11 (5.82 MHz with HSI / 4.36 MHz with HSE)."]
        Div11 = 0x0b,
        #[doc = "SMPS clock is CLK_ROOT/12 (5.33 MHz with HSI / 4.00 MHz with HSE)."]
        Div12 = 0x0c,
        #[doc = "SMPS clock is CLK_ROOT/13 (4.92 MHz with HSI / 3.69 MHz with HSE)."]
        Div13 = 0x0d,
        #[doc = "SMPS clock is CLK_ROOT/14 (4.57 MHz with HSI / 3.43 MHz with HSE)."]
        Div14 = 0x0e,
        #[doc = "SMPS clock is CLK_ROOT/15 (4.27 MHz with HSI / 3.20 MHz with HSE)."]
        Div15 = 0x0f,
        #[doc = "SMPS clock is CLK_ROOT/16 (4.00 MHz with HSI / 3.00 MHz with HSE)."]
        Div16 = 0x10,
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
    impl Krm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Krm {
            unsafe { core::mem::transmute(val & 0x1f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Krm {
        #[inline(always)]
        fn from(val: u8) -> Krm {
            Krm::from_bits(val)
        }
    }
    impl From<Krm> for u8 {
        #[inline(always)]
        fn from(val: Krm) -> u8 {
            Krm::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lcosel {
        #[doc = "LCO output disabled, no clock on LCO."]
        Disable = 0x0,
        _RESERVED_1 = 0x01,
        #[doc = "LSI (internal slow clock RC) selected."]
        Lsi = 0x02,
        #[doc = "LSE (external 32 kHz) selected."]
        Lse = 0x03,
    }
    impl Lcosel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lcosel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lcosel {
        #[inline(always)]
        fn from(val: u8) -> Lcosel {
            Lcosel::from_bits(val)
        }
    }
    impl From<Lcosel> for u8 {
        #[inline(always)]
        fn from(val: Lcosel) -> u8 {
            Lcosel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lpuclksel {
        #[doc = "CLK_ROOT_DIV clock (default)."]
        ClkRootDiv = 0x0,
        #[doc = "LSE clock."]
        Lse = 0x01,
    }
    impl Lpuclksel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lpuclksel {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lpuclksel {
        #[inline(always)]
        fn from(val: u8) -> Lpuclksel {
            Lpuclksel::from_bits(val)
        }
    }
    impl From<Lpuclksel> for u8 {
        #[inline(always)]
        fn from(val: Lpuclksel) -> u8 {
            Lpuclksel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lsedrv {
        #[doc = "Low drive capability."]
        Low = 0x0,
        #[doc = "Medium-low drive capability."]
        MediumLow = 0x01,
        #[doc = "Medium-high drive capability."]
        MediumHigh = 0x02,
        #[doc = "High drive capability."]
        High = 0x03,
    }
    impl Lsedrv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lsedrv {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lsedrv {
        #[inline(always)]
        fn from(val: u8) -> Lsedrv {
            Lsedrv::from_bits(val)
        }
    }
    impl From<Lsedrv> for u8 {
        #[inline(always)]
        fn from(val: Lsedrv) -> u8 {
            Lsedrv::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mcosel {
        #[doc = "MCO output disabled, no clock on MCO."]
        Disable = 0x0,
        #[doc = "System clock selected."]
        Sys = 0x01,
        _RESERVED_2 = 0x02,
        #[doc = "RC64MPLL block output clock (internal RC 64 MHz or PLL output) selected."]
        Hsi = 0x03,
        #[doc = "HSE (external 48 MHz or 50 MHz oscillator) selected."]
        Hse = 0x04,
        #[doc = "CLK_ROOT_DIV divided by 512 selected."]
        ClkRootDiv512 = 0x05,
        #[doc = "SMPS clock selected."]
        Smps = 0x06,
        #[doc = "ADC clock selected."]
        Adc = 0x07,
    }
    impl Mcosel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mcosel {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Mcosel {
        #[inline(always)]
        fn from(val: u8) -> Mcosel {
            Mcosel::from_bits(val)
        }
    }
    impl From<Mcosel> for u8 {
        #[inline(always)]
        fn from(val: Mcosel) -> u8 {
            Mcosel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Smpsdiv {
        #[doc = "SMPS clock is 8 MHz."]
        MHz8 = 0x0,
        #[doc = "SMPS clock is 4 MHz."]
        MHz4 = 0x01,
    }
    impl Smpsdiv {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Smpsdiv {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Smpsdiv {
        #[inline(always)]
        fn from(val: u8) -> Smpsdiv {
            Smpsdiv::from_bits(val)
        }
    }
    impl From<Smpsdiv> for u8 {
        #[inline(always)]
        fn from(val: Smpsdiv) -> u8 {
            Smpsdiv::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Spi3i2sclksel {
        #[doc = "CLK_ROOT/2 clock."]
        ClkRootDiv2 = 0x0,
        #[doc = "CLK_ROOT_DIV clock (default)."]
        ClkRootDiv = 0x01,
        #[doc = "CLK_SYS. Value 3 also selects CLK_SYS."]
        Sys = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Spi3i2sclksel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Spi3i2sclksel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Spi3i2sclksel {
        #[inline(always)]
        fn from(val: u8) -> Spi3i2sclksel {
            Spi3i2sclksel::from_bits(val)
        }
    }
    impl From<Spi3i2sclksel> for u8 {
        #[inline(always)]
        fn from(val: Spi3i2sclksel) -> u8 {
            Spi3i2sclksel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Status {
        #[doc = "No switch sequence requested or ongoing."]
        Idle = 0x0,
        #[doc = "A system clock frequency switch is ongoing."]
        Ongoing = 0x01,
        #[doc = "A system clock frequency switch is done."]
        Done = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Status {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Status {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Status {
        #[inline(always)]
        fn from(val: u8) -> Status {
            Status::from_bits(val)
        }
    }
    impl From<Status> for u8 {
        #[inline(always)]
        fn from(val: Status) -> u8 {
            Status::to_bits(val)
        }
    }
}
