#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "System configuration controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Syscfg {
    ptr: *mut u8,
}
unsafe impl Send for Syscfg {}
unsafe impl Sync for Syscfg {}
impl Syscfg {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "SYSCFG boot pin control register."]
    #[inline(always)]
    pub const fn bootcr(self) -> crate::common::Reg<regs::Bootcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "SYSCFG Cortex-M55 control register."]
    #[inline(always)]
    pub const fn cm55cr(self) -> crate::common::Reg<regs::Cm55cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "SYSCFG Cortex-M55 TCM control register."]
    #[inline(always)]
    pub const fn cm55tcmcr(self) -> crate::common::Reg<regs::Cm55tcmcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "SYSCFG Cortex-CM55 memory RW margin register."]
    #[inline(always)]
    pub const fn cm55rwmcr(self) -> crate::common::Reg<regs::Cm55rwmcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "SYSCFG Cortex-M55 SVTOR control register."]
    #[inline(always)]
    pub const fn initsvtorcr(self) -> crate::common::Reg<regs::Initsvtorcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "SYSCFG Cortex-M55 NSVTOR control register."]
    #[inline(always)]
    pub const fn initnsvtorcr(self) -> crate::common::Reg<regs::Initnsvtorcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "SYSCFG Cortex-M55 reset type control register."]
    #[inline(always)]
    pub const fn cm55rstcr(self) -> crate::common::Reg<regs::Cm55rstcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "SYSCFG Cortex-M55 P-AHB write posting control register."]
    #[inline(always)]
    pub const fn cm55pahbwpr(self) -> crate::common::Reg<regs::Cm55pahbwpr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "SYSCFG VENCRAM control register."]
    #[inline(always)]
    pub const fn vencramcr(self) -> crate::common::Reg<regs::Vencramcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "SYSCFG potential tamper reset register."]
    #[inline(always)]
    pub const fn pottamprstcr(self) -> crate::common::Reg<regs::Pottamprstcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "SYSCFG NPUNIC QoS control register."]
    #[inline(always)]
    pub const fn npunicqoscr(self) -> crate::common::Reg<regs::Npunicqoscr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "SYSCFG AHB-AXI bridge early write response control register."]
    #[inline(always)]
    pub const fn icnewrcr(self) -> crate::common::Reg<regs::Icnewrcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "SYSCFG ICN clock gating control register."]
    #[inline(always)]
    pub const fn icncgcr(self) -> crate::common::Reg<regs::Icncgcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "SYSCFG VDDIO4 compensation cell control register."]
    #[inline(always)]
    pub const fn vddio4cccr(self) -> crate::common::Reg<regs::Cccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "SYSCFG VDDIO4 compensation cell status register."]
    #[inline(always)]
    pub const fn vddio4ccsr(self) -> crate::common::Reg<regs::Ccsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "SYSCFG VDDIO5 compensation cell control register."]
    #[inline(always)]
    pub const fn vddio5cccr(self) -> crate::common::Reg<regs::Cccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "SYSCFG VDDIO5 compensation cell status register."]
    #[inline(always)]
    pub const fn vddio5ccsr(self) -> crate::common::Reg<regs::Ccsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "SYSCFG VDDIO2 compensation cell control register."]
    #[inline(always)]
    pub const fn vddio2cccr(self) -> crate::common::Reg<regs::Cccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "SYSCFG VDDIO2 compensation cell status register."]
    #[inline(always)]
    pub const fn vddio2ccsr(self) -> crate::common::Reg<regs::Ccsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "SYSCFG VDDIO3 compensation cell control register."]
    #[inline(always)]
    pub const fn vddio3cccr(self) -> crate::common::Reg<regs::Cccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "SYSCFG VDDIO3 compensation cell status register."]
    #[inline(always)]
    pub const fn vddio3ccsr(self) -> crate::common::Reg<regs::Ccsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "SYSCFG VDD compensation cell control register."]
    #[inline(always)]
    pub const fn vddcccr(self) -> crate::common::Reg<regs::Cccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x64usize) as _) }
    }
    #[doc = "SYSCFG VDD compensation cell status register."]
    #[inline(always)]
    pub const fn vddccsr(self) -> crate::common::Reg<regs::Ccsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize) as _) }
    }
    #[doc = "SYSCFG control timer break register."]
    #[inline(always)]
    pub const fn cbr(self) -> crate::common::Reg<regs::Cbr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x6cusize) as _) }
    }
    #[doc = "SYSCFG DMA CID secure control register."]
    #[inline(always)]
    pub const fn sec_aidcr(self) -> crate::common::Reg<regs::SecAidcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "SYSCFG FMC retiming logic control register."]
    #[inline(always)]
    pub const fn fmc_retimecr(self) -> crate::common::Reg<regs::FmcRetimecr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x74usize) as _) }
    }
    #[doc = "SYSCFG NPU RAM interleaving control register."]
    #[inline(always)]
    pub const fn npu_icncr(self) -> crate::common::Reg<regs::NpuIcncr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x78usize) as _) }
    }
    #[doc = "SYSCFG boot pin status register."]
    #[inline(always)]
    pub const fn bootsr(self) -> crate::common::Reg<regs::Bootsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize) as _) }
    }
    #[doc = "SYSCFG AHB write posting address error register."]
    #[inline(always)]
    pub const fn ahbwp_error_sr(self) -> crate::common::Reg<regs::AhbwpErrorSr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0104usize) as _) }
    }
    #[doc = "SYSCFG SMPS observable signals through HDP selection configuration register."]
    #[inline(always)]
    pub const fn smpshdpcr(self) -> crate::common::Reg<regs::Smpshdpcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0400usize) as _) }
    }
    #[doc = "SYSCFG DMA CID secure privileged control register."]
    #[inline(always)]
    pub const fn secpriv_aidcr(self) -> crate::common::Reg<regs::SecprivAidcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0800usize) as _) }
    }
    #[doc = "SYSCFG device ID register."]
    #[inline(always)]
    pub const fn deviceid(self) -> crate::common::Reg<regs::Deviceid, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0ff0usize) as _) }
    }
}
pub mod regs {
    #[doc = "SYSCFG AHB write posting address error register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct AhbwpErrorSr(pub u32);
    impl AhbwpErrorSr {
        #[doc = "Reports address of the first error in P-AHB write-posting buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn pahb_error_addr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Reports address of the first error in P-AHB write-posting buffer."]
        #[inline(always)]
        pub const fn set_pahb_error_addr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for AhbwpErrorSr {
        #[inline(always)]
        fn default() -> AhbwpErrorSr {
            AhbwpErrorSr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for AhbwpErrorSr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("AhbwpErrorSr")
                .field("pahb_error_addr", &self.pahb_error_addr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for AhbwpErrorSr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "AhbwpErrorSr {{ pahb_error_addr: {=u32:?} }}",
                self.pahb_error_addr()
            )
        }
    }
    #[doc = "SYSCFG boot pin control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bootcr(pub u32);
    impl Bootcr {
        #[doc = "BOOT0 pin pull-down disable."]
        #[must_use]
        #[inline(always)]
        pub const fn boot0_pd(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "BOOT0 pin pull-down disable."]
        #[inline(always)]
        pub const fn set_boot0_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "BOOT1 pin pull-down disable."]
        #[must_use]
        #[inline(always)]
        pub const fn boot1_pd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "BOOT1 pin pull-down disable."]
        #[inline(always)]
        pub const fn set_boot1_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Bootcr {
        #[inline(always)]
        fn default() -> Bootcr {
            Bootcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bootcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bootcr")
                .field("boot0_pd", &self.boot0_pd())
                .field("boot1_pd", &self.boot1_pd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bootcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bootcr {{ boot0_pd: {=bool:?}, boot1_pd: {=bool:?} }}",
                self.boot0_pd(),
                self.boot1_pd()
            )
        }
    }
    #[doc = "SYSCFG boot pin status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bootsr(pub u32);
    impl Bootsr {
        #[doc = "BOOT0 pin value."]
        #[must_use]
        #[inline(always)]
        pub const fn boot0(&self) -> super::vals::Boot0 {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Boot0::from_bits(val as u8)
        }
        #[doc = "BOOT0 pin value."]
        #[inline(always)]
        pub const fn set_boot0(&mut self, val: super::vals::Boot0) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "BOOT1 pin value."]
        #[must_use]
        #[inline(always)]
        pub const fn boot1(&self) -> super::vals::Boot1 {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Boot1::from_bits(val as u8)
        }
        #[doc = "BOOT1 pin value."]
        #[inline(always)]
        pub const fn set_boot1(&mut self, val: super::vals::Boot1) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Bootsr {
        #[inline(always)]
        fn default() -> Bootsr {
            Bootsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bootsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bootsr")
                .field("boot0", &self.boot0())
                .field("boot1", &self.boot1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bootsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Bootsr {{ boot0: {:?}, boot1: {:?} }}", self.boot0(), self.boot1())
        }
    }
    #[doc = "SYSCFG control timer break register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cbr(pub u32);
    impl Cbr {
        #[doc = "Cortex-M55 lockup (HardFault) output connection to TIM1/8/15/16/17 break inputs, lock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cm55l(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Cortex-M55 lockup (HardFault) output connection to TIM1/8/15/16/17 break inputs, lock enable."]
        #[inline(always)]
        pub const fn set_cm55l(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "PVD connection to TIM1/8/15/16/17 break input, lock enable. Also locks PVDE in PWR_CR2."]
        #[must_use]
        #[inline(always)]
        pub const fn pvdl(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "PVD connection to TIM1/8/15/16/17 break input, lock enable. Also locks PVDE in PWR_CR2."]
        #[inline(always)]
        pub const fn set_pvdl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Backup SRAM double ECC error signal connection to TIM1/8/15/16/17 break inputs, lock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn bkpraml(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Backup SRAM double ECC error signal connection to TIM1/8/15/16/17 break inputs, lock enable."]
        #[inline(always)]
        pub const fn set_bkpraml(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Cortex-M55 cache double ECC error signal connection to TIM1/8/15/16/17 break inputs, lock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cm55cachel(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Cortex-M55 cache double ECC error signal connection to TIM1/8/15/16/17 break inputs, lock enable."]
        #[inline(always)]
        pub const fn set_cm55cachel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Cortex-M55 TCM double ECC error signal connection to TIM1/8/15/16/17 break inputs, lock enable."]
        #[must_use]
        #[inline(always)]
        pub const fn cm55tcml(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Cortex-M55 TCM double ECC error signal connection to TIM1/8/15/16/17 break inputs, lock enable."]
        #[inline(always)]
        pub const fn set_cm55tcml(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
    }
    impl Default for Cbr {
        #[inline(always)]
        fn default() -> Cbr {
            Cbr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cbr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cbr")
                .field("cm55l", &self.cm55l())
                .field("pvdl", &self.pvdl())
                .field("bkpraml", &self.bkpraml())
                .field("cm55cachel", &self.cm55cachel())
                .field("cm55tcml", &self.cm55tcml())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cbr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cbr {{ cm55l: {=bool:?}, pvdl: {=bool:?}, bkpraml: {=bool:?}, cm55cachel: {=bool:?}, cm55tcml: {=bool:?} }}",
                self.cm55l(),
                self.pvdl(),
                self.bkpraml(),
                self.cm55cachel(),
                self.cm55tcml()
            )
        }
    }
    #[doc = "SYSCFG compensation cell control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cccr(pub u32);
    impl Cccr {
        #[doc = "I/O compensation code for NMOS transistors, defined by software. Applied to the I/O compensation cell when CS = 1."]
        #[must_use]
        #[inline(always)]
        pub const fn ransrc(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "I/O compensation code for NMOS transistors, defined by software. Applied to the I/O compensation cell when CS = 1."]
        #[inline(always)]
        pub const fn set_ransrc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "I/O compensation code for PMOS transistors, defined by software. Applied to the I/O compensation cell when CS = 1."]
        #[must_use]
        #[inline(always)]
        pub const fn rapsrc(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "I/O compensation code for PMOS transistors, defined by software. Applied to the I/O compensation cell when CS = 1."]
        #[inline(always)]
        pub const fn set_rapsrc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Enables the compensation cell of the I/Os of this supply."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Enables the compensation cell of the I/Os of this supply."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Selects the code to be applied for the compensation cell of the I/Os of this supply."]
        #[must_use]
        #[inline(always)]
        pub const fn cs(&self) -> super::vals::Cs {
            let val = (self.0 >> 9usize) & 0x01;
            super::vals::Cs::from_bits(val as u8)
        }
        #[doc = "Selects the code to be applied for the compensation cell of the I/Os of this supply."]
        #[inline(always)]
        pub const fn set_cs(&mut self, val: super::vals::Cs) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
        }
    }
    impl Default for Cccr {
        #[inline(always)]
        fn default() -> Cccr {
            Cccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cccr")
                .field("ransrc", &self.ransrc())
                .field("rapsrc", &self.rapsrc())
                .field("en", &self.en())
                .field("cs", &self.cs())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cccr {{ ransrc: {=u8:?}, rapsrc: {=u8:?}, en: {=bool:?}, cs: {:?} }}",
                self.ransrc(),
                self.rapsrc(),
                self.en(),
                self.cs()
            )
        }
    }
    #[doc = "SYSCFG compensation cell status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ccsr(pub u32);
    impl Ccsr {
        #[doc = "This value is provided by the cell, and can be used by the CPU to compute an I/O compensation cell code for NMOS transistors."]
        #[must_use]
        #[inline(always)]
        pub const fn ansrc(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "This value is provided by the cell, and can be used by the CPU to compute an I/O compensation cell code for NMOS transistors."]
        #[inline(always)]
        pub const fn set_ansrc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "This value is provided by the cell, and can be used by the CPU to compute an I/O compensation cell code for PMOS transistors."]
        #[must_use]
        #[inline(always)]
        pub const fn apsrc(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "This value is provided by the cell, and can be used by the CPU to compute an I/O compensation cell code for PMOS transistors."]
        #[inline(always)]
        pub const fn set_apsrc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Compensation cell ready."]
        #[must_use]
        #[inline(always)]
        pub const fn ready(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Compensation cell ready."]
        #[inline(always)]
        pub const fn set_ready(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for Ccsr {
        #[inline(always)]
        fn default() -> Ccsr {
            Ccsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ccsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ccsr")
                .field("ansrc", &self.ansrc())
                .field("apsrc", &self.apsrc())
                .field("ready", &self.ready())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ccsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ccsr {{ ansrc: {=u8:?}, apsrc: {=u8:?}, ready: {=bool:?} }}",
                self.ansrc(),
                self.apsrc(),
                self.ready()
            )
        }
    }
    #[doc = "SYSCFG Cortex-M55 control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cm55cr(pub u32);
    impl Cm55cr {
        #[doc = "FPU exception interrupt enable (bit 0: invalid operation, 1: divide-by-zero, 2: overflow, 3: underflow, 4: inexact, 5: input abnormal)."]
        #[must_use]
        #[inline(always)]
        pub const fn fpu_ie(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x3f;
            val as u8
        }
        #[doc = "FPU exception interrupt enable (bit 0: invalid operation, 1: divide-by-zero, 2: overflow, 3: underflow, 4: inexact, 5: input abnormal)."]
        #[inline(always)]
        pub const fn set_fpu_ie(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 0usize)) | (((val as u32) & 0x3f) << 0usize);
        }
        #[doc = "Prevent changes to the secure vector table base address, handling of secure interrupt priority, and BusFault, HardFault and NMI security target settings."]
        #[must_use]
        #[inline(always)]
        pub const fn locksvtaircr(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Prevent changes to the secure vector table base address, handling of secure interrupt priority, and BusFault, HardFault and NMI security target settings."]
        #[inline(always)]
        pub const fn set_locksvtaircr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Prevent changes to the non-secure vector table base address."]
        #[must_use]
        #[inline(always)]
        pub const fn locknsvtor(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Prevent changes to the non-secure vector table base address."]
        #[inline(always)]
        pub const fn set_locknsvtor(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Prevent changes to programmed secure MPU memory regions."]
        #[must_use]
        #[inline(always)]
        pub const fn locksmpu(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Prevent changes to programmed secure MPU memory regions."]
        #[inline(always)]
        pub const fn set_locksmpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Prevent changes to non-secure MPU memory regions already programmed."]
        #[must_use]
        #[inline(always)]
        pub const fn locknsmpu(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Prevent changes to non-secure MPU memory regions already programmed."]
        #[inline(always)]
        pub const fn set_locknsmpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Prevent changes to secure SAU memory regions already programmed."]
        #[must_use]
        #[inline(always)]
        pub const fn locksau(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Prevent changes to secure SAU memory regions already programmed."]
        #[inline(always)]
        pub const fn set_locksau(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Disable access to the instruction cache direct cache access registers DCAICLR and DCAICRR."]
        #[must_use]
        #[inline(always)]
        pub const fn lockdcaic(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Disable access to the instruction cache direct cache access registers DCAICLR and DCAICRR."]
        #[inline(always)]
        pub const fn set_lockdcaic(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
    }
    impl Default for Cm55cr {
        #[inline(always)]
        fn default() -> Cm55cr {
            Cm55cr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cm55cr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cm55cr")
                .field("fpu_ie", &self.fpu_ie())
                .field("locksvtaircr", &self.locksvtaircr())
                .field("locknsvtor", &self.locknsvtor())
                .field("locksmpu", &self.locksmpu())
                .field("locknsmpu", &self.locknsmpu())
                .field("locksau", &self.locksau())
                .field("lockdcaic", &self.lockdcaic())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cm55cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cm55cr {{ fpu_ie: {=u8:?}, locksvtaircr: {=bool:?}, locknsvtor: {=bool:?}, locksmpu: {=bool:?}, locknsmpu: {=bool:?}, locksau: {=bool:?}, lockdcaic: {=bool:?} }}",
                self.fpu_ie(),
                self.locksvtaircr(),
                self.locknsvtor(),
                self.locksmpu(),
                self.locknsmpu(),
                self.locksau(),
                self.lockdcaic()
            )
        }
    }
    #[doc = "SYSCFG Cortex-M55 P-AHB write posting control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cm55pahbwpr(pub u32);
    impl Cm55pahbwpr {
        #[doc = "Error capture in write posting buffer."]
        #[must_use]
        #[inline(always)]
        pub const fn pahb_error_ack(&self) -> super::vals::PahbErrorAck {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::PahbErrorAck::from_bits(val as u8)
        }
        #[doc = "Error capture in write posting buffer."]
        #[inline(always)]
        pub const fn set_pahb_error_ack(&mut self, val: super::vals::PahbErrorAck) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Cm55pahbwpr {
        #[inline(always)]
        fn default() -> Cm55pahbwpr {
            Cm55pahbwpr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cm55pahbwpr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cm55pahbwpr")
                .field("pahb_error_ack", &self.pahb_error_ack())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cm55pahbwpr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cm55pahbwpr {{ pahb_error_ack: {:?} }}", self.pahb_error_ack())
        }
    }
    #[doc = "SYSCFG Cortex-M55 reset type control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cm55rstcr(pub u32);
    impl Cm55rstcr {
        #[doc = "Select reset to apply on core upon SYSRESETREQ."]
        #[must_use]
        #[inline(always)]
        pub const fn core_reset_type(&self) -> super::vals::CoreResetType {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::CoreResetType::from_bits(val as u8)
        }
        #[doc = "Select reset to apply on core upon SYSRESETREQ."]
        #[inline(always)]
        pub const fn set_core_reset_type(&mut self, val: super::vals::CoreResetType) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "Select action to perform on a lockup state on the core."]
        #[must_use]
        #[inline(always)]
        pub const fn lockup_rst_en(&self) -> super::vals::LockupRstEn {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::LockupRstEn::from_bits(val as u8)
        }
        #[doc = "Select action to perform on a lockup state on the core."]
        #[inline(always)]
        pub const fn set_lockup_rst_en(&mut self, val: super::vals::LockupRstEn) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
        #[doc = "Select action to perform on a lockup state on the core."]
        #[must_use]
        #[inline(always)]
        pub const fn lockup_nmi_en(&self) -> super::vals::LockupNmiEn {
            let val = (self.0 >> 2usize) & 0x01;
            super::vals::LockupNmiEn::from_bits(val as u8)
        }
        #[doc = "Select action to perform on a lockup state on the core."]
        #[inline(always)]
        pub const fn set_lockup_nmi_en(&mut self, val: super::vals::LockupNmiEn) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Cm55rstcr {
        #[inline(always)]
        fn default() -> Cm55rstcr {
            Cm55rstcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cm55rstcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cm55rstcr")
                .field("core_reset_type", &self.core_reset_type())
                .field("lockup_rst_en", &self.lockup_rst_en())
                .field("lockup_nmi_en", &self.lockup_nmi_en())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cm55rstcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cm55rstcr {{ core_reset_type: {:?}, lockup_rst_en: {:?}, lockup_nmi_en: {:?} }}",
                self.core_reset_type(),
                self.lockup_rst_en(),
                self.lockup_nmi_en()
            )
        }
    }
    #[doc = "SYSCFG Cortex-CM55 memory RW margin register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cm55rwmcr(pub u32);
    impl Cm55rwmcr {
        #[doc = "RW margin enable input for TCM memories."]
        #[must_use]
        #[inline(always)]
        pub const fn rme_tcm(&self) -> super::vals::Rme {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Rme::from_bits(val as u8)
        }
        #[doc = "RW margin enable input for TCM memories."]
        #[inline(always)]
        pub const fn set_rme_tcm(&mut self, val: super::vals::Rme) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "External RW margin inputs for TCM memories."]
        #[must_use]
        #[inline(always)]
        pub const fn rm_tcm(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x0f;
            val as u8
        }
        #[doc = "External RW margin inputs for TCM memories."]
        #[inline(always)]
        pub const fn set_rm_tcm(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 1usize)) | (((val as u32) & 0x0f) << 1usize);
        }
        #[doc = "Biasing level adjust input recommended for Vnom."]
        #[must_use]
        #[inline(always)]
        pub const fn bc1_tcm(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Biasing level adjust input recommended for Vnom."]
        #[inline(always)]
        pub const fn set_bc1_tcm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Biasing level adjust input recommended for Vnom + 10%."]
        #[must_use]
        #[inline(always)]
        pub const fn bc2_tcm(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Biasing level adjust input recommended for Vnom + 10%."]
        #[inline(always)]
        pub const fn set_bc2_tcm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "RW margin enable input for caches memories."]
        #[must_use]
        #[inline(always)]
        pub const fn rme_cache(&self) -> super::vals::Rme {
            let val = (self.0 >> 7usize) & 0x01;
            super::vals::Rme::from_bits(val as u8)
        }
        #[doc = "RW margin enable input for caches memories."]
        #[inline(always)]
        pub const fn set_rme_cache(&mut self, val: super::vals::Rme) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val.to_bits() as u32) & 0x01) << 7usize);
        }
        #[doc = "External read/write (RW) margin inputs for caches memories."]
        #[must_use]
        #[inline(always)]
        pub const fn rm_cache(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "External read/write (RW) margin inputs for caches memories."]
        #[inline(always)]
        pub const fn set_rm_cache(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Biasing level adjust input recommended for Vnom."]
        #[must_use]
        #[inline(always)]
        pub const fn bc1_cache(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Biasing level adjust input recommended for Vnom."]
        #[inline(always)]
        pub const fn set_bc1_cache(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Biasing level adjust input recommended for Vnom + 10%."]
        #[must_use]
        #[inline(always)]
        pub const fn bc2_cache(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Biasing level adjust input recommended for Vnom + 10%."]
        #[inline(always)]
        pub const fn set_bc2_cache(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Cm55rwmcr {
        #[inline(always)]
        fn default() -> Cm55rwmcr {
            Cm55rwmcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cm55rwmcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cm55rwmcr")
                .field("rme_tcm", &self.rme_tcm())
                .field("rm_tcm", &self.rm_tcm())
                .field("bc1_tcm", &self.bc1_tcm())
                .field("bc2_tcm", &self.bc2_tcm())
                .field("rme_cache", &self.rme_cache())
                .field("rm_cache", &self.rm_cache())
                .field("bc1_cache", &self.bc1_cache())
                .field("bc2_cache", &self.bc2_cache())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cm55rwmcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cm55rwmcr {{ rme_tcm: {:?}, rm_tcm: {=u8:?}, bc1_tcm: {=bool:?}, bc2_tcm: {=bool:?}, rme_cache: {:?}, rm_cache: {=u8:?}, bc1_cache: {=bool:?}, bc2_cache: {=bool:?} }}",
                self.rme_tcm(),
                self.rm_tcm(),
                self.bc1_tcm(),
                self.bc2_tcm(),
                self.rme_cache(),
                self.rm_cache(),
                self.bc1_cache(),
                self.bc2_cache()
            )
        }
    }
    #[doc = "SYSCFG Cortex-M55 TCM control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cm55tcmcr(pub u32);
    impl Cm55tcmcr {
        #[doc = "Select ITCM memory size."]
        #[must_use]
        #[inline(always)]
        pub const fn cfgitcmsz(&self) -> super::vals::Cfgitcmsz {
            let val = (self.0 >> 0usize) & 0x0f;
            super::vals::Cfgitcmsz::from_bits(val as u8)
        }
        #[doc = "Select ITCM memory size."]
        #[inline(always)]
        pub const fn set_cfgitcmsz(&mut self, val: super::vals::Cfgitcmsz) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
        }
        #[doc = "Select DTCM memory size."]
        #[must_use]
        #[inline(always)]
        pub const fn cfgdtcmsz(&self) -> super::vals::Cfgdtcmsz {
            let val = (self.0 >> 4usize) & 0x0f;
            super::vals::Cfgdtcmsz::from_bits(val as u8)
        }
        #[doc = "Select DTCM memory size."]
        #[inline(always)]
        pub const fn set_cfgdtcmsz(&mut self, val: super::vals::Cfgdtcmsz) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val.to_bits() as u32) & 0x0f) << 4usize);
        }
        #[doc = "Disable writes to registers associated with the TCM region."]
        #[must_use]
        #[inline(always)]
        pub const fn locktcm(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Disable writes to registers associated with the TCM region."]
        #[inline(always)]
        pub const fn set_locktcm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Disable writes to registers associated with the ITCM interface security gating."]
        #[must_use]
        #[inline(always)]
        pub const fn lockitgu(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Disable writes to registers associated with the ITCM interface security gating."]
        #[inline(always)]
        pub const fn set_lockitgu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Disable writes to registers associated with the DTCM interface security gating."]
        #[must_use]
        #[inline(always)]
        pub const fn lockdtgu(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Disable writes to registers associated with the DTCM interface security gating."]
        #[inline(always)]
        pub const fn set_lockdtgu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Disable wait-state applied by default on extended ITCM memory."]
        #[must_use]
        #[inline(always)]
        pub const fn itcmwsdisable(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Disable wait-state applied by default on extended ITCM memory."]
        #[inline(always)]
        pub const fn set_itcmwsdisable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Disable wait-state applied by default on extended DTCM memory."]
        #[must_use]
        #[inline(always)]
        pub const fn dtcmwsdisable(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Disable wait-state applied by default on extended DTCM memory."]
        #[inline(always)]
        pub const fn set_dtcmwsdisable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
    }
    impl Default for Cm55tcmcr {
        #[inline(always)]
        fn default() -> Cm55tcmcr {
            Cm55tcmcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cm55tcmcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cm55tcmcr")
                .field("cfgitcmsz", &self.cfgitcmsz())
                .field("cfgdtcmsz", &self.cfgdtcmsz())
                .field("locktcm", &self.locktcm())
                .field("lockitgu", &self.lockitgu())
                .field("lockdtgu", &self.lockdtgu())
                .field("itcmwsdisable", &self.itcmwsdisable())
                .field("dtcmwsdisable", &self.dtcmwsdisable())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cm55tcmcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cm55tcmcr {{ cfgitcmsz: {:?}, cfgdtcmsz: {:?}, locktcm: {=bool:?}, lockitgu: {=bool:?}, lockdtgu: {=bool:?}, itcmwsdisable: {=bool:?}, dtcmwsdisable: {=bool:?} }}",
                self.cfgitcmsz(),
                self.cfgdtcmsz(),
                self.locktcm(),
                self.lockitgu(),
                self.lockdtgu(),
                self.itcmwsdisable(),
                self.dtcmwsdisable()
            )
        }
    }
    #[doc = "SYSCFG device ID register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Deviceid(pub u32);
    impl Deviceid {
        #[doc = "Device identifier (0x486: STM32N6x5/x7xx)."]
        #[must_use]
        #[inline(always)]
        pub const fn dev_id(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Device identifier (0x486: STM32N6x5/x7xx)."]
        #[inline(always)]
        pub const fn set_dev_id(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Silicon revision (0x1000: revision A, 0x2000: revision B)."]
        #[must_use]
        #[inline(always)]
        pub const fn rev_id(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Silicon revision (0x1000: revision A, 0x2000: revision B)."]
        #[inline(always)]
        pub const fn set_rev_id(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Deviceid {
        #[inline(always)]
        fn default() -> Deviceid {
            Deviceid(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Deviceid {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Deviceid")
                .field("dev_id", &self.dev_id())
                .field("rev_id", &self.rev_id())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Deviceid {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Deviceid {{ dev_id: {=u16:?}, rev_id: {=u16:?} }}",
                self.dev_id(),
                self.rev_id()
            )
        }
    }
    #[doc = "SYSCFG FMC retiming logic control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct FmcRetimecr(pub u32);
    impl FmcRetimecr {
        #[doc = "Retiming on Rx path."]
        #[must_use]
        #[inline(always)]
        pub const fn cfg_retime_rx(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Retiming on Rx path."]
        #[inline(always)]
        pub const fn set_cfg_retime_rx(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Retiming on Tx path."]
        #[must_use]
        #[inline(always)]
        pub const fn cfg_retime_tx(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Retiming on Tx path."]
        #[inline(always)]
        pub const fn set_cfg_retime_tx(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Delay on feedback clock."]
        #[must_use]
        #[inline(always)]
        pub const fn sdfbclk_180(&self) -> super::vals::Sdfbclk180 {
            let val = (self.0 >> 2usize) & 0x01;
            super::vals::Sdfbclk180::from_bits(val as u8)
        }
        #[doc = "Delay on feedback clock."]
        #[inline(always)]
        pub const fn set_sdfbclk_180(&mut self, val: super::vals::Sdfbclk180) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val.to_bits() as u32) & 0x01) << 2usize);
        }
    }
    impl Default for FmcRetimecr {
        #[inline(always)]
        fn default() -> FmcRetimecr {
            FmcRetimecr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for FmcRetimecr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("FmcRetimecr")
                .field("cfg_retime_rx", &self.cfg_retime_rx())
                .field("cfg_retime_tx", &self.cfg_retime_tx())
                .field("sdfbclk_180", &self.sdfbclk_180())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for FmcRetimecr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "FmcRetimecr {{ cfg_retime_rx: {=bool:?}, cfg_retime_tx: {=bool:?}, sdfbclk_180: {:?} }}",
                self.cfg_retime_rx(),
                self.cfg_retime_tx(),
                self.sdfbclk_180()
            )
        }
    }
    #[doc = "SYSCFG ICN clock gating control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Icncgcr(pub u32);
    impl Icncgcr {
        #[doc = "NPU_NOC clock gating disable."]
        #[must_use]
        #[inline(always)]
        pub const fn npu_noc_cg_disable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "NPU_NOC clock gating disable."]
        #[inline(always)]
        pub const fn set_npu_noc_cg_disable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "CPU_NIC clock gating disable."]
        #[must_use]
        #[inline(always)]
        pub const fn cpu_nic_cg_disable(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "CPU_NIC clock gating disable."]
        #[inline(always)]
        pub const fn set_cpu_nic_cg_disable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "CPU_NOC clock gating disable."]
        #[must_use]
        #[inline(always)]
        pub const fn cpu_noc_cg_disable(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "CPU_NOC clock gating disable."]
        #[inline(always)]
        pub const fn set_cpu_noc_cg_disable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Icncgcr {
        #[inline(always)]
        fn default() -> Icncgcr {
            Icncgcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Icncgcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Icncgcr")
                .field("npu_noc_cg_disable", &self.npu_noc_cg_disable())
                .field("cpu_nic_cg_disable", &self.cpu_nic_cg_disable())
                .field("cpu_noc_cg_disable", &self.cpu_noc_cg_disable())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Icncgcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Icncgcr {{ npu_noc_cg_disable: {=bool:?}, cpu_nic_cg_disable: {=bool:?}, cpu_noc_cg_disable: {=bool:?} }}",
                self.npu_noc_cg_disable(),
                self.cpu_nic_cg_disable(),
                self.cpu_noc_cg_disable()
            )
        }
    }
    #[doc = "SYSCFG AHB-AXI bridge early write response control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Icnewrcr(pub u32);
    impl Icnewrcr {
        #[doc = "SDMMC1 AHB-AXI bridge early write response enable."]
        #[must_use]
        #[inline(always)]
        pub const fn sdmmc1_early_wr_rsp_enable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "SDMMC1 AHB-AXI bridge early write response enable."]
        #[inline(always)]
        pub const fn set_sdmmc1_early_wr_rsp_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "SDMMC2 AHB-AXI bridge early write response enable."]
        #[must_use]
        #[inline(always)]
        pub const fn sdmmc2_early_wr_rsp_enable(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "SDMMC2 AHB-AXI bridge early write response enable."]
        #[inline(always)]
        pub const fn set_sdmmc2_early_wr_rsp_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "USB1 AHB-AXI bridge early write response enable."]
        #[must_use]
        #[inline(always)]
        pub const fn usb1_early_wr_rsp_enable(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "USB1 AHB-AXI bridge early write response enable."]
        #[inline(always)]
        pub const fn set_usb1_early_wr_rsp_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "USB2 AHB-AXI bridge early write response enable."]
        #[must_use]
        #[inline(always)]
        pub const fn usb2_early_wr_rsp_enable(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "USB2 AHB-AXI bridge early write response enable."]
        #[inline(always)]
        pub const fn set_usb2_early_wr_rsp_enable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Icnewrcr {
        #[inline(always)]
        fn default() -> Icnewrcr {
            Icnewrcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Icnewrcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Icnewrcr")
                .field("sdmmc1_early_wr_rsp_enable", &self.sdmmc1_early_wr_rsp_enable())
                .field("sdmmc2_early_wr_rsp_enable", &self.sdmmc2_early_wr_rsp_enable())
                .field("usb1_early_wr_rsp_enable", &self.usb1_early_wr_rsp_enable())
                .field("usb2_early_wr_rsp_enable", &self.usb2_early_wr_rsp_enable())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Icnewrcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Icnewrcr {{ sdmmc1_early_wr_rsp_enable: {=bool:?}, sdmmc2_early_wr_rsp_enable: {=bool:?}, usb1_early_wr_rsp_enable: {=bool:?}, usb2_early_wr_rsp_enable: {=bool:?} }}",
                self.sdmmc1_early_wr_rsp_enable(),
                self.sdmmc2_early_wr_rsp_enable(),
                self.usb1_early_wr_rsp_enable(),
                self.usb2_early_wr_rsp_enable()
            )
        }
    }
    #[doc = "SYSCFG Cortex-M55 NSVTOR control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Initnsvtorcr(pub u32);
    impl Initnsvtorcr {
        #[doc = "Non-secure vector table base address."]
        #[must_use]
        #[inline(always)]
        pub const fn nsvtor_addr(&self) -> u32 {
            let val = (self.0 >> 7usize) & 0x01ff_ffff;
            val as u32
        }
        #[doc = "Non-secure vector table base address."]
        #[inline(always)]
        pub const fn set_nsvtor_addr(&mut self, val: u32) {
            self.0 = (self.0 & !(0x01ff_ffff << 7usize)) | (((val as u32) & 0x01ff_ffff) << 7usize);
        }
    }
    impl Default for Initnsvtorcr {
        #[inline(always)]
        fn default() -> Initnsvtorcr {
            Initnsvtorcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Initnsvtorcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Initnsvtorcr")
                .field("nsvtor_addr", &self.nsvtor_addr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Initnsvtorcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Initnsvtorcr {{ nsvtor_addr: {=u32:?} }}", self.nsvtor_addr())
        }
    }
    #[doc = "SYSCFG Cortex-M55 SVTOR control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Initsvtorcr(pub u32);
    impl Initsvtorcr {
        #[doc = "Secure vector table base address."]
        #[must_use]
        #[inline(always)]
        pub const fn svtor_addr(&self) -> u32 {
            let val = (self.0 >> 7usize) & 0x01ff_ffff;
            val as u32
        }
        #[doc = "Secure vector table base address."]
        #[inline(always)]
        pub const fn set_svtor_addr(&mut self, val: u32) {
            self.0 = (self.0 & !(0x01ff_ffff << 7usize)) | (((val as u32) & 0x01ff_ffff) << 7usize);
        }
    }
    impl Default for Initsvtorcr {
        #[inline(always)]
        fn default() -> Initsvtorcr {
            Initsvtorcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Initsvtorcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Initsvtorcr")
                .field("svtor_addr", &self.svtor_addr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Initsvtorcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Initsvtorcr {{ svtor_addr: {=u32:?} }}", self.svtor_addr())
        }
    }
    #[doc = "SYSCFG NPU RAM interleaving control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct NpuIcncr(pub u32);
    impl NpuIcncr {
        #[doc = "Control interleaving on NPU RAMs."]
        #[must_use]
        #[inline(always)]
        pub const fn interleaving_active(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Control interleaving on NPU RAMs."]
        #[inline(always)]
        pub const fn set_interleaving_active(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for NpuIcncr {
        #[inline(always)]
        fn default() -> NpuIcncr {
            NpuIcncr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for NpuIcncr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("NpuIcncr")
                .field("interleaving_active", &self.interleaving_active())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for NpuIcncr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "NpuIcncr {{ interleaving_active: {=bool:?} }}",
                self.interleaving_active()
            )
        }
    }
    #[doc = "SYSCFG NPUNIC QoS control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Npunicqoscr(pub u32);
    impl Npunicqoscr {
        #[doc = "NPUNIC read QoS information for NPU1 master port."]
        #[must_use]
        #[inline(always)]
        pub const fn npu1_arqos(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "NPUNIC read QoS information for NPU1 master port."]
        #[inline(always)]
        pub const fn set_npu1_arqos(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "NPUNIC write QoS information for NPU1 master port."]
        #[must_use]
        #[inline(always)]
        pub const fn npu1_awqos(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "NPUNIC write QoS information for NPU1 master port."]
        #[inline(always)]
        pub const fn set_npu1_awqos(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "NPUNIC read QoS information for NPU2 master port."]
        #[must_use]
        #[inline(always)]
        pub const fn npu2_arqos(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "NPUNIC read QoS information for NPU2 master port."]
        #[inline(always)]
        pub const fn set_npu2_arqos(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "NPUNIC write QoS information for NPU2 master port."]
        #[must_use]
        #[inline(always)]
        pub const fn npu2_awqos(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x0f;
            val as u8
        }
        #[doc = "NPUNIC write QoS information for NPU2 master port."]
        #[inline(always)]
        pub const fn set_npu2_awqos(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
        }
        #[doc = "NPUNIC read QoS information for master port from CPUSS."]
        #[must_use]
        #[inline(always)]
        pub const fn cpuss_arqos(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x0f;
            val as u8
        }
        #[doc = "NPUNIC read QoS information for master port from CPUSS."]
        #[inline(always)]
        pub const fn set_cpuss_arqos(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val as u32) & 0x0f) << 16usize);
        }
        #[doc = "NPUNIC write QoS information for master port from CPUSS."]
        #[must_use]
        #[inline(always)]
        pub const fn cpuss_awqos(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x0f;
            val as u8
        }
        #[doc = "NPUNIC write QoS information for master port from CPUSS."]
        #[inline(always)]
        pub const fn set_cpuss_awqos(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 20usize)) | (((val as u32) & 0x0f) << 20usize);
        }
    }
    impl Default for Npunicqoscr {
        #[inline(always)]
        fn default() -> Npunicqoscr {
            Npunicqoscr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Npunicqoscr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Npunicqoscr")
                .field("npu1_arqos", &self.npu1_arqos())
                .field("npu1_awqos", &self.npu1_awqos())
                .field("npu2_arqos", &self.npu2_arqos())
                .field("npu2_awqos", &self.npu2_awqos())
                .field("cpuss_arqos", &self.cpuss_arqos())
                .field("cpuss_awqos", &self.cpuss_awqos())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Npunicqoscr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Npunicqoscr {{ npu1_arqos: {=u8:?}, npu1_awqos: {=u8:?}, npu2_arqos: {=u8:?}, npu2_awqos: {=u8:?}, cpuss_arqos: {=u8:?}, cpuss_awqos: {=u8:?} }}",
                self.npu1_arqos(),
                self.npu1_awqos(),
                self.npu2_arqos(),
                self.npu2_awqos(),
                self.cpuss_arqos(),
                self.cpuss_awqos()
            )
        }
    }
    #[doc = "SYSCFG potential tamper reset register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pottamprstcr(pub u32);
    impl Pottamprstcr {
        #[doc = "Mask PKA, SAES, CRYP and HASH reset in case of potential tamper."]
        #[must_use]
        #[inline(always)]
        pub const fn pottampersetmask(&self) -> super::vals::Pottampersetmask {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Pottampersetmask::from_bits(val as u8)
        }
        #[doc = "Mask PKA, SAES, CRYP and HASH reset in case of potential tamper."]
        #[inline(always)]
        pub const fn set_pottampersetmask(&mut self, val: super::vals::Pottampersetmask) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Pottamprstcr {
        #[inline(always)]
        fn default() -> Pottamprstcr {
            Pottamprstcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pottamprstcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pottamprstcr")
                .field("pottampersetmask", &self.pottampersetmask())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pottamprstcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Pottamprstcr {{ pottampersetmask: {:?} }}", self.pottampersetmask())
        }
    }
    #[doc = "SYSCFG DMA CID secure control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SecAidcr(pub u32);
    impl SecAidcr {
        #[doc = "Secure user accesses to the DMA present this programmed CID."]
        #[must_use]
        #[inline(always)]
        pub const fn dmacid_sec(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Secure user accesses to the DMA present this programmed CID."]
        #[inline(always)]
        pub const fn set_dmacid_sec(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
    }
    impl Default for SecAidcr {
        #[inline(always)]
        fn default() -> SecAidcr {
            SecAidcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SecAidcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SecAidcr")
                .field("dmacid_sec", &self.dmacid_sec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SecAidcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "SecAidcr {{ dmacid_sec: {=u8:?} }}", self.dmacid_sec())
        }
    }
    #[doc = "SYSCFG DMA CID secure privileged control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SecprivAidcr(pub u32);
    impl SecprivAidcr {
        #[doc = "Secure privileged accesses to the DMA present this programmed CID."]
        #[must_use]
        #[inline(always)]
        pub const fn dmacid_secpriv(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "Secure privileged accesses to the DMA present this programmed CID."]
        #[inline(always)]
        pub const fn set_dmacid_secpriv(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
    }
    impl Default for SecprivAidcr {
        #[inline(always)]
        fn default() -> SecprivAidcr {
            SecprivAidcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SecprivAidcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SecprivAidcr")
                .field("dmacid_secpriv", &self.dmacid_secpriv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SecprivAidcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "SecprivAidcr {{ dmacid_secpriv: {=u8:?} }}", self.dmacid_secpriv())
        }
    }
    #[doc = "SYSCFG SMPS observable signals through HDP selection configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Smpshdpcr(pub u32);
    impl Smpshdpcr {
        #[doc = "SMPS observable signals through HDP selection."]
        #[must_use]
        #[inline(always)]
        pub const fn smpshdpsel(&self) -> super::vals::Smpshdpsel {
            let val = (self.0 >> 0usize) & 0x0f;
            super::vals::Smpshdpsel::from_bits(val as u8)
        }
        #[doc = "SMPS observable signals through HDP selection."]
        #[inline(always)]
        pub const fn set_smpshdpsel(&mut self, val: super::vals::Smpshdpsel) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val.to_bits() as u32) & 0x0f) << 0usize);
        }
    }
    impl Default for Smpshdpcr {
        #[inline(always)]
        fn default() -> Smpshdpcr {
            Smpshdpcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Smpshdpcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Smpshdpcr")
                .field("smpshdpsel", &self.smpshdpsel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Smpshdpcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Smpshdpcr {{ smpshdpsel: {:?} }}", self.smpshdpsel())
        }
    }
    #[doc = "SYSCFG VENCRAM control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Vencramcr(pub u32);
    impl Vencramcr {
        #[doc = "VENCRAM allocation VENC if active, or to system (if VENC inactive)."]
        #[must_use]
        #[inline(always)]
        pub const fn vencram_en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "VENCRAM allocation VENC if active, or to system (if VENC inactive)."]
        #[inline(always)]
        pub const fn set_vencram_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Vencramcr {
        #[inline(always)]
        fn default() -> Vencramcr {
            Vencramcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Vencramcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Vencramcr")
                .field("vencram_en", &self.vencram_en())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Vencramcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Vencramcr {{ vencram_en: {=bool:?} }}", self.vencram_en())
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Boot0 {
        #[doc = "BOOT0 pin connected to VSS (or left open if BOOT0_PD = 0)."]
        Vss = 0x0,
        #[doc = "BOOT0 pin connected to VDD."]
        Vdd = 0x01,
    }
    impl Boot0 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Boot0 {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Boot0 {
        #[inline(always)]
        fn from(val: u8) -> Boot0 {
            Boot0::from_bits(val)
        }
    }
    impl From<Boot0> for u8 {
        #[inline(always)]
        fn from(val: Boot0) -> u8 {
            Boot0::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Boot1 {
        #[doc = "BOOT1 pin connected to VSS (or left open if BOOT1_PD = 0 in BOOTCR)."]
        Vss = 0x0,
        #[doc = "BOOT1 pin connected to VDD."]
        Vdd = 0x01,
    }
    impl Boot1 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Boot1 {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Boot1 {
        #[inline(always)]
        fn from(val: u8) -> Boot1 {
            Boot1::from_bits(val)
        }
    }
    impl From<Boot1> for u8 {
        #[inline(always)]
        fn from(val: Boot1) -> u8 {
            Boot1::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cfgdtcmsz {
        _RESERVED_0 = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "128 Kbytes (default value)."]
        Kbytes128 = 0x08,
        #[doc = "256 Kbytes."]
        Kbytes256 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Cfgdtcmsz {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cfgdtcmsz {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cfgdtcmsz {
        #[inline(always)]
        fn from(val: u8) -> Cfgdtcmsz {
            Cfgdtcmsz::from_bits(val)
        }
    }
    impl From<Cfgdtcmsz> for u8 {
        #[inline(always)]
        fn from(val: Cfgdtcmsz) -> u8 {
            Cfgdtcmsz::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cfgitcmsz {
        _RESERVED_0 = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        #[doc = "64 KB (default value)."]
        Kbytes64 = 0x07,
        #[doc = "128 Kbytes."]
        Kbytes128 = 0x08,
        #[doc = "256 Kbytes."]
        Kbytes256 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Cfgitcmsz {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cfgitcmsz {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cfgitcmsz {
        #[inline(always)]
        fn from(val: u8) -> Cfgitcmsz {
            Cfgitcmsz::from_bits(val)
        }
    }
    impl From<Cfgitcmsz> for u8 {
        #[inline(always)]
        fn from(val: Cfgitcmsz) -> u8 {
            Cfgitcmsz::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum CoreResetType {
        #[doc = "Warm reset (default value)."]
        Warm = 0x0,
        #[doc = "Power-on reset."]
        PowerOn = 0x01,
    }
    impl CoreResetType {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> CoreResetType {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for CoreResetType {
        #[inline(always)]
        fn from(val: u8) -> CoreResetType {
            CoreResetType::from_bits(val)
        }
    }
    impl From<CoreResetType> for u8 {
        #[inline(always)]
        fn from(val: CoreResetType) -> u8 {
            CoreResetType::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cs {
        #[doc = "I/O code from the cell (available in the corresponding CCSR register)."]
        Cell = 0x0,
        #[doc = "I/O code from RANSRC\\[3:0\\]
and RAPSRC\\[3:0\\]
in the CCCR register."]
        Software = 0x01,
    }
    impl Cs {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cs {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cs {
        #[inline(always)]
        fn from(val: u8) -> Cs {
            Cs::from_bits(val)
        }
    }
    impl From<Cs> for u8 {
        #[inline(always)]
        fn from(val: Cs) -> u8 {
            Cs::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum LockupNmiEn {
        #[doc = "Lockup state must be recovered from NVIC interrupt (default value)."]
        Interrupt = 0x0,
        #[doc = "Lockup generates a NMI on the core."]
        Nmi = 0x01,
    }
    impl LockupNmiEn {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> LockupNmiEn {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for LockupNmiEn {
        #[inline(always)]
        fn from(val: u8) -> LockupNmiEn {
            LockupNmiEn::from_bits(val)
        }
    }
    impl From<LockupNmiEn> for u8 {
        #[inline(always)]
        fn from(val: LockupNmiEn) -> u8 {
            LockupNmiEn::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum LockupRstEn {
        #[doc = "Lockup state shall be recovered from interrupt (default value)."]
        Interrupt = 0x0,
        #[doc = "Lockup requests a warm reset to the RCC."]
        Reset = 0x01,
    }
    impl LockupRstEn {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> LockupRstEn {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for LockupRstEn {
        #[inline(always)]
        fn from(val: u8) -> LockupRstEn {
            LockupRstEn::from_bits(val)
        }
    }
    impl From<LockupRstEn> for u8 {
        #[inline(always)]
        fn from(val: LockupRstEn) -> u8 {
            LockupRstEn::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum PahbErrorAck {
        #[doc = "Error capture."]
        Capture = 0x0,
        #[doc = "Clean error."]
        Clean = 0x01,
    }
    impl PahbErrorAck {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> PahbErrorAck {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for PahbErrorAck {
        #[inline(always)]
        fn from(val: u8) -> PahbErrorAck {
            PahbErrorAck::from_bits(val)
        }
    }
    impl From<PahbErrorAck> for u8 {
        #[inline(always)]
        fn from(val: PahbErrorAck) -> u8 {
            PahbErrorAck::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pottampersetmask {
        #[doc = "PKA, SAES, CRYP, and HASH reset in case of potential tamper."]
        Reset = 0x0,
        #[doc = "PKA, SAES, CRYP, and HASH not reset in case of potential tamper."]
        NoReset = 0x01,
    }
    impl Pottampersetmask {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pottampersetmask {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pottampersetmask {
        #[inline(always)]
        fn from(val: u8) -> Pottampersetmask {
            Pottampersetmask::from_bits(val)
        }
    }
    impl From<Pottampersetmask> for u8 {
        #[inline(always)]
        fn from(val: Pottampersetmask) -> u8 {
            Pottampersetmask::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Rme {
        #[doc = "Default RW margin settings."]
        Default = 0x0,
        #[doc = "Use external pin RW margin setting."]
        ExternalPin = 0x01,
    }
    impl Rme {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Rme {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Rme {
        #[inline(always)]
        fn from(val: u8) -> Rme {
            Rme::from_bits(val)
        }
    }
    impl From<Rme> for u8 {
        #[inline(always)]
        fn from(val: Rme) -> u8 {
            Rme::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Sdfbclk180 {
        #[doc = "No delay on the feedback clock."]
        NoDelay = 0x0,
        #[doc = "Half a cycle delay on the feedback clock."]
        HalfCycle = 0x01,
    }
    impl Sdfbclk180 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Sdfbclk180 {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Sdfbclk180 {
        #[inline(always)]
        fn from(val: u8) -> Sdfbclk180 {
            Sdfbclk180::from_bits(val)
        }
    }
    impl From<Sdfbclk180> for u8 {
        #[inline(always)]
        fn from(val: Sdfbclk180) -> u8 {
            Sdfbclk180::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Smpshdpsel {
        #[doc = "Standard run mode (no HDP)."]
        Standard = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        #[doc = "Analyze fsm mode analysis."]
        FsmMode = 0x0c,
        #[doc = "Analyze fsm mos analysis."]
        FsmMos = 0x0d,
        #[doc = "Analyze fsm rampe analysis."]
        FsmRampe = 0x0e,
        #[doc = "Analyze fsm mode analysis."]
        FsmMode2 = 0x0f,
    }
    impl Smpshdpsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Smpshdpsel {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Smpshdpsel {
        #[inline(always)]
        fn from(val: u8) -> Smpshdpsel {
            Smpshdpsel::from_bits(val)
        }
    }
    impl From<Smpshdpsel> for u8 {
        #[inline(always)]
        fn from(val: Smpshdpsel) -> u8 {
            Smpshdpsel::to_bits(val)
        }
    }
}
