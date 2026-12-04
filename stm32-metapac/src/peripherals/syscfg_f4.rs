#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "System configuration controller"]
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
    #[doc = "memory remap register"]
    #[inline(always)]
    pub const fn memrmp(self) -> crate::common::Reg<regs::Memrmp, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "peripheral mode configuration register"]
    #[inline(always)]
    pub const fn pmc(self) -> crate::common::Reg<regs::Pmc, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "external interrupt configuration register"]
    #[inline(always)]
    pub const fn exticr(self, n: usize) -> crate::common::Reg<regs::Exticr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize + n * 4usize) as _) }
    }
    #[doc = "configuration register 2 (only on STM32F410/F412/F413/F423)"]
    #[inline(always)]
    pub const fn cfgr2(self) -> crate::common::Reg<regs::Cfgr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Compensation cell control register"]
    #[inline(always)]
    pub const fn cmpcr(self) -> crate::common::Reg<regs::Cmpcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "configuration register (only on STM32F410/F412/F413/F423/F446)"]
    #[inline(always)]
    pub const fn cfgr(self) -> crate::common::Reg<regs::Cfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "DFSDM multi-channel delay control register (only on STM32F413/F423)"]
    #[inline(always)]
    pub const fn mchdlycr(self) -> crate::common::Reg<regs::Mchdlycr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
}
pub mod regs {
    #[doc = "configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfgr(pub u32);
    impl Cfgr {
        #[doc = "Forces FM+ drive capability on the FMPI2C1_SCL pin selected through the GPIO port mode and alternate function registers."]
        #[must_use]
        #[inline(always)]
        pub const fn fmpi2c1_scl(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Forces FM+ drive capability on the FMPI2C1_SCL pin selected through the GPIO port mode and alternate function registers."]
        #[inline(always)]
        pub const fn set_fmpi2c1_scl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Forces FM+ drive capability on the FMPI2C1_SDA pin selected through the GPIO port mode and alternate function registers."]
        #[must_use]
        #[inline(always)]
        pub const fn fmpi2c1_sda(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Forces FM+ drive capability on the FMPI2C1_SDA pin selected through the GPIO port mode and alternate function registers."]
        #[inline(always)]
        pub const fn set_fmpi2c1_sda(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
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
                .field("fmpi2c1_scl", &self.fmpi2c1_scl())
                .field("fmpi2c1_sda", &self.fmpi2c1_sda())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfgr {{ fmpi2c1_scl: {=bool:?}, fmpi2c1_sda: {=bool:?} }}",
                self.fmpi2c1_scl(),
                self.fmpi2c1_sda()
            )
        }
    }
    #[doc = "configuration register 2"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfgr2(pub u32);
    impl Cfgr2 {
        #[doc = "Core lockup lock. Enables and locks the Cortex-M LOCKUP (HardFault) output connection to the TIM1/8 Break input."]
        #[must_use]
        #[inline(always)]
        pub const fn cll(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Core lockup lock. Enables and locks the Cortex-M LOCKUP (HardFault) output connection to the TIM1/8 Break input."]
        #[inline(always)]
        pub const fn set_cll(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "PVD lock. Enables and locks the PVD connection to the TIM1/8 Break input, and write-protects the PVDE and PVDS bits of PWR_CR."]
        #[must_use]
        #[inline(always)]
        pub const fn pvdl(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "PVD lock. Enables and locks the PVD connection to the TIM1/8 Break input, and write-protects the PVDE and PVDS bits of PWR_CR."]
        #[inline(always)]
        pub const fn set_pvdl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Cfgr2 {
        #[inline(always)]
        fn default() -> Cfgr2 {
            Cfgr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cfgr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfgr2")
                .field("cll", &self.cll())
                .field("pvdl", &self.pvdl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfgr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfgr2 {{ cll: {=bool:?}, pvdl: {=bool:?} }}",
                self.cll(),
                self.pvdl()
            )
        }
    }
    #[doc = "Compensation cell control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cmpcr(pub u32);
    impl Cmpcr {
        #[doc = "Compensation cell power-down"]
        #[must_use]
        #[inline(always)]
        pub const fn cmp_pd(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Compensation cell power-down"]
        #[inline(always)]
        pub const fn set_cmp_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Compensation cell ready flag"]
        #[must_use]
        #[inline(always)]
        pub const fn ready(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Compensation cell ready flag"]
        #[inline(always)]
        pub const fn set_ready(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for Cmpcr {
        #[inline(always)]
        fn default() -> Cmpcr {
            Cmpcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cmpcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cmpcr")
                .field("cmp_pd", &self.cmp_pd())
                .field("ready", &self.ready())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cmpcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cmpcr {{ cmp_pd: {=bool:?}, ready: {=bool:?} }}",
                self.cmp_pd(),
                self.ready()
            )
        }
    }
    #[doc = "external interrupt configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Exticr(pub u32);
    impl Exticr {
        #[doc = "EXTI x configuration"]
        #[must_use]
        #[inline(always)]
        pub const fn exti(&self, n: usize) -> u8 {
            assert!(n < 4usize);
            let offs = 0usize + n * 4usize;
            let val = (self.0 >> offs) & 0x0f;
            val as u8
        }
        #[doc = "EXTI x configuration"]
        #[inline(always)]
        pub const fn set_exti(&mut self, n: usize, val: u8) {
            assert!(n < 4usize);
            let offs = 0usize + n * 4usize;
            self.0 = (self.0 & !(0x0f << offs)) | (((val as u32) & 0x0f) << offs);
        }
    }
    impl Default for Exticr {
        #[inline(always)]
        fn default() -> Exticr {
            Exticr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Exticr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Exticr")
                .field("exti[0]", &self.exti(0usize))
                .field("exti[1]", &self.exti(1usize))
                .field("exti[2]", &self.exti(2usize))
                .field("exti[3]", &self.exti(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Exticr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Exticr {{ exti[0]: {=u8:?}, exti[1]: {=u8:?}, exti[2]: {=u8:?}, exti[3]: {=u8:?} }}",
                self.exti(0usize),
                self.exti(1usize),
                self.exti(2usize),
                self.exti(3usize)
            )
        }
    }
    #[doc = "DFSDM multi-channel delay control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mchdlycr(pub u32);
    impl Mchdlycr {
        #[doc = "Bitstream clock source selection. 0: stopped, 1: DFSDM2 selected as bitstream clock source."]
        #[must_use]
        #[inline(always)]
        pub const fn bscksel(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Bitstream clock source selection. 0: stopped, 1: DFSDM2 selected as bitstream clock source."]
        #[inline(always)]
        pub const fn set_bscksel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "MCHDLY clock enable for DFSDM1."]
        #[must_use]
        #[inline(always)]
        pub const fn mchdlyen1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "MCHDLY clock enable for DFSDM1."]
        #[inline(always)]
        pub const fn set_mchdlyen1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Source selection for DatIn0 of DFSDM1. 0: DFSDM1_DATIN0 pin, 1: same data as DatIn1."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm1_d0sel(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Source selection for DatIn0 of DFSDM1. 0: DFSDM1_DATIN0 pin, 1: same data as DatIn1."]
        #[inline(always)]
        pub const fn set_dfsdm1_d0sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Source selection for DatIn2 of DFSDM1. 0: DFSDM1_DATIN2 pin, 1: same data as DatIn3."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm1_d2sel(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Source selection for DatIn2 of DFSDM1. 0: DFSDM1_DATIN2 pin, 1: same data as DatIn3."]
        #[inline(always)]
        pub const fn set_dfsdm1_d2sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Distribution of the DFSDM1 bitstream clock gated by TIM4 OC2. 0: Ckin0, 1: Ckin2."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm1_ck02sel(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Distribution of the DFSDM1 bitstream clock gated by TIM4 OC2. 0: Ckin0, 1: Ckin2."]
        #[inline(always)]
        pub const fn set_dfsdm1_ck02sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Distribution of the DFSDM1 bitstream clock gated by TIM4 OC1. 0: Ckin1, 1: Ckin3."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm1_ck13sel(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Distribution of the DFSDM1 bitstream clock gated by TIM4 OC1. 0: Ckin1, 1: Ckin3."]
        #[inline(always)]
        pub const fn set_dfsdm1_ck13sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Ckin source selection for DFSDM1. 0: DFSDM1_CKINy pins, 1: outputs of DM\\[2:1\\]."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm1_cfg(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Ckin source selection for DFSDM1. 0: DFSDM1_CKINy pins, 1: outputs of DM\\[2:1\\]."]
        #[inline(always)]
        pub const fn set_dfsdm1_cfg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Source selection for DFSDM1_CKOUT. 0: CkOut generated by DFSDM1, 1: output of M27."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm1_ckosel(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Source selection for DFSDM1_CKOUT. 0: CkOut generated by DFSDM1, 1: output of M27."]
        #[inline(always)]
        pub const fn set_dfsdm1_ckosel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "MCHDLY clock enable for DFSDM2."]
        #[must_use]
        #[inline(always)]
        pub const fn mchdlyen2(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "MCHDLY clock enable for DFSDM2."]
        #[inline(always)]
        pub const fn set_mchdlyen2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Source selection for DatIn0 of DFSDM2. 0: DFSDM2_DATIN0 pin, 1: same data as DatIn1."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm2_d0sel(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Source selection for DatIn0 of DFSDM2. 0: DFSDM2_DATIN0 pin, 1: same data as DatIn1."]
        #[inline(always)]
        pub const fn set_dfsdm2_d0sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Source selection for DatIn2 of DFSDM2. 0: DFSDM2_DATIN2 pin, 1: same data as DatIn3."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm2_d2sel(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Source selection for DatIn2 of DFSDM2. 0: DFSDM2_DATIN2 pin, 1: same data as DatIn3."]
        #[inline(always)]
        pub const fn set_dfsdm2_d2sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Source selection for DatIn4 of DFSDM2. 0: DFSDM2_DATIN4 pin, 1: same data as DatIn5."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm2_d4sel(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Source selection for DatIn4 of DFSDM2. 0: DFSDM2_DATIN4 pin, 1: same data as DatIn5."]
        #[inline(always)]
        pub const fn set_dfsdm2_d4sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Source selection for DatIn6 of DFSDM2. 0: DFSDM2_DATIN6 pin, 1: same data as DatIn7."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm2_d6sel(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Source selection for DatIn6 of DFSDM2. 0: DFSDM2_DATIN6 pin, 1: same data as DatIn7."]
        #[inline(always)]
        pub const fn set_dfsdm2_d6sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Distribution of the DFSDM2 bitstream clock gated by TIM3 OC4. 0: Ckin0, 1: Ckin4."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm2_ck04sel(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Distribution of the DFSDM2 bitstream clock gated by TIM3 OC4. 0: Ckin0, 1: Ckin4."]
        #[inline(always)]
        pub const fn set_dfsdm2_ck04sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Distribution of the DFSDM2 bitstream clock gated by TIM3 OC3. 0: Ckin1, 1: Ckin5."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm2_ck15sel(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Distribution of the DFSDM2 bitstream clock gated by TIM3 OC3. 0: Ckin1, 1: Ckin5."]
        #[inline(always)]
        pub const fn set_dfsdm2_ck15sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Distribution of the DFSDM2 bitstream clock gated by TIM3 OC2. 0: Ckin2, 1: Ckin6."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm2_ck26sel(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Distribution of the DFSDM2 bitstream clock gated by TIM3 OC2. 0: Ckin2, 1: Ckin6."]
        #[inline(always)]
        pub const fn set_dfsdm2_ck26sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Distribution of the DFSDM2 bitstream clock gated by TIM3 OC1. 0: Ckin3, 1: Ckin7."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm2_ck37sel(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Distribution of the DFSDM2 bitstream clock gated by TIM3 OC1. 0: Ckin3, 1: Ckin7."]
        #[inline(always)]
        pub const fn set_dfsdm2_ck37sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Ckin source selection for DFSDM2. 0: DFSDM2_CKINy pins, 1: outputs of DM\\[6:3\\]."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm2_cfg(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Ckin source selection for DFSDM2. 0: DFSDM2_CKINy pins, 1: outputs of DM\\[6:3\\]."]
        #[inline(always)]
        pub const fn set_dfsdm2_cfg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Source selection for DFSDM2_CKOUT. 0: CkOut generated by DFSDM2, 1: output of M27."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm2_ckosel(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Source selection for DFSDM2_CKOUT. 0: CkOut generated by DFSDM2, 1: output of M27."]
        #[inline(always)]
        pub const fn set_dfsdm2_ckosel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for Mchdlycr {
        #[inline(always)]
        fn default() -> Mchdlycr {
            Mchdlycr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mchdlycr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mchdlycr")
                .field("bscksel", &self.bscksel())
                .field("mchdlyen1", &self.mchdlyen1())
                .field("dfsdm1_d0sel", &self.dfsdm1_d0sel())
                .field("dfsdm1_d2sel", &self.dfsdm1_d2sel())
                .field("dfsdm1_ck02sel", &self.dfsdm1_ck02sel())
                .field("dfsdm1_ck13sel", &self.dfsdm1_ck13sel())
                .field("dfsdm1_cfg", &self.dfsdm1_cfg())
                .field("dfsdm1_ckosel", &self.dfsdm1_ckosel())
                .field("mchdlyen2", &self.mchdlyen2())
                .field("dfsdm2_d0sel", &self.dfsdm2_d0sel())
                .field("dfsdm2_d2sel", &self.dfsdm2_d2sel())
                .field("dfsdm2_d4sel", &self.dfsdm2_d4sel())
                .field("dfsdm2_d6sel", &self.dfsdm2_d6sel())
                .field("dfsdm2_ck04sel", &self.dfsdm2_ck04sel())
                .field("dfsdm2_ck15sel", &self.dfsdm2_ck15sel())
                .field("dfsdm2_ck26sel", &self.dfsdm2_ck26sel())
                .field("dfsdm2_ck37sel", &self.dfsdm2_ck37sel())
                .field("dfsdm2_cfg", &self.dfsdm2_cfg())
                .field("dfsdm2_ckosel", &self.dfsdm2_ckosel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mchdlycr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Mchdlycr {{ bscksel: {=bool:?}, mchdlyen1: {=bool:?}, dfsdm1_d0sel: {=bool:?}, dfsdm1_d2sel: {=bool:?}, dfsdm1_ck02sel: {=bool:?}, dfsdm1_ck13sel: {=bool:?}, dfsdm1_cfg: {=bool:?}, dfsdm1_ckosel: {=bool:?}, mchdlyen2: {=bool:?}, dfsdm2_d0sel: {=bool:?}, dfsdm2_d2sel: {=bool:?}, dfsdm2_d4sel: {=bool:?}, dfsdm2_d6sel: {=bool:?}, dfsdm2_ck04sel: {=bool:?}, dfsdm2_ck15sel: {=bool:?}, dfsdm2_ck26sel: {=bool:?}, dfsdm2_ck37sel: {=bool:?}, dfsdm2_cfg: {=bool:?}, dfsdm2_ckosel: {=bool:?} }}",
                self.bscksel(),
                self.mchdlyen1(),
                self.dfsdm1_d0sel(),
                self.dfsdm1_d2sel(),
                self.dfsdm1_ck02sel(),
                self.dfsdm1_ck13sel(),
                self.dfsdm1_cfg(),
                self.dfsdm1_ckosel(),
                self.mchdlyen2(),
                self.dfsdm2_d0sel(),
                self.dfsdm2_d2sel(),
                self.dfsdm2_d4sel(),
                self.dfsdm2_d6sel(),
                self.dfsdm2_ck04sel(),
                self.dfsdm2_ck15sel(),
                self.dfsdm2_ck26sel(),
                self.dfsdm2_ck37sel(),
                self.dfsdm2_cfg(),
                self.dfsdm2_ckosel()
            )
        }
    }
    #[doc = "memory remap register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Memrmp(pub u32);
    impl Memrmp {
        #[doc = "Memory mapping selection. Bit 2 only on STM32F42x/F43x/F446/F469/F479."]
        #[must_use]
        #[inline(always)]
        pub const fn mem_mode(&self) -> super::vals::MemMode {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::MemMode::from_bits(val as u8)
        }
        #[doc = "Memory mapping selection. Bit 2 only on STM32F42x/F43x/F446/F469/F479."]
        #[inline(always)]
        pub const fn set_mem_mode(&mut self, val: super::vals::MemMode) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "Flash bank mode selection"]
        #[must_use]
        #[inline(always)]
        pub const fn fb_mode(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Flash bank mode selection"]
        #[inline(always)]
        pub const fn set_fb_mode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "FMC memory mapping swap"]
        #[must_use]
        #[inline(always)]
        pub const fn swp_fmc(&self) -> super::vals::SwpFmc {
            let val = (self.0 >> 10usize) & 0x03;
            super::vals::SwpFmc::from_bits(val as u8)
        }
        #[doc = "FMC memory mapping swap"]
        #[inline(always)]
        pub const fn set_swp_fmc(&mut self, val: super::vals::SwpFmc) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
        }
    }
    impl Default for Memrmp {
        #[inline(always)]
        fn default() -> Memrmp {
            Memrmp(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Memrmp {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Memrmp")
                .field("mem_mode", &self.mem_mode())
                .field("fb_mode", &self.fb_mode())
                .field("swp_fmc", &self.swp_fmc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Memrmp {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Memrmp {{ mem_mode: {:?}, fb_mode: {=bool:?}, swp_fmc: {:?} }}",
                self.mem_mode(),
                self.fb_mode(),
                self.swp_fmc()
            )
        }
    }
    #[doc = "peripheral mode configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmc(pub u32);
    impl Pmc {
        #[doc = "ADC1 DC2 mode. Refer to AN4073 on how to use this bit."]
        #[must_use]
        #[inline(always)]
        pub const fn adc1dc2(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "ADC1 DC2 mode. Refer to AN4073 on how to use this bit."]
        #[inline(always)]
        pub const fn set_adc1dc2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "ADC2 DC2 mode. Refer to AN4073 on how to use this bit."]
        #[must_use]
        #[inline(always)]
        pub const fn adc2dc2(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "ADC2 DC2 mode. Refer to AN4073 on how to use this bit."]
        #[inline(always)]
        pub const fn set_adc2dc2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "ADC3 DC2 mode. Refer to AN4073 on how to use this bit."]
        #[must_use]
        #[inline(always)]
        pub const fn adc3dc2(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "ADC3 DC2 mode. Refer to AN4073 on how to use this bit."]
        #[inline(always)]
        pub const fn set_adc3dc2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Ethernet PHY interface selection"]
        #[must_use]
        #[inline(always)]
        pub const fn mii_rmii_sel(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Ethernet PHY interface selection"]
        #[inline(always)]
        pub const fn set_mii_rmii_sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
    }
    impl Default for Pmc {
        #[inline(always)]
        fn default() -> Pmc {
            Pmc(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pmc {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pmc")
                .field("adc1dc2", &self.adc1dc2())
                .field("adc2dc2", &self.adc2dc2())
                .field("adc3dc2", &self.adc3dc2())
                .field("mii_rmii_sel", &self.mii_rmii_sel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pmc {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pmc {{ adc1dc2: {=bool:?}, adc2dc2: {=bool:?}, adc3dc2: {=bool:?}, mii_rmii_sel: {=bool:?} }}",
                self.adc1dc2(),
                self.adc2dc2(),
                self.adc3dc2(),
                self.mii_rmii_sel()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum MemMode {
        #[doc = "Main Flash memory mapped at 0x0000_0000"]
        MainFlash = 0x0,
        #[doc = "System Flash memory mapped at 0x0000_0000"]
        SystemFlash = 0x01,
        #[doc = "FSMC/FMC Bank1 (NOR/PSRAM 1 and 2) mapped at 0x0000_0000"]
        Fsmc = 0x02,
        #[doc = "Embedded SRAM (SRAM1) mapped at 0x0000_0000"]
        Sram = 0x03,
        #[doc = "FMC/SDRAM Bank 1 mapped at 0x0000_0000"]
        FmcSdram = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl MemMode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> MemMode {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for MemMode {
        #[inline(always)]
        fn from(val: u8) -> MemMode {
            MemMode::from_bits(val)
        }
    }
    impl From<MemMode> for u8 {
        #[inline(always)]
        fn from(val: MemMode) -> u8 {
            MemMode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum SwpFmc {
        #[doc = "No FMC memory mapping swap"]
        NoSwap = 0x0,
        #[doc = "SDRAM banks swapped with NOR/PSRAM (F7, F446, F469) or NAND bank 2/PCCARD (F42x/F43x) in the memory map"]
        SdramSwap = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl SwpFmc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> SwpFmc {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for SwpFmc {
        #[inline(always)]
        fn from(val: u8) -> SwpFmc {
            SwpFmc::from_bits(val)
        }
    }
    impl From<SwpFmc> for u8 {
        #[inline(always)]
        fn from(val: SwpFmc) -> u8 {
            SwpFmc::to_bits(val)
        }
    }
}
