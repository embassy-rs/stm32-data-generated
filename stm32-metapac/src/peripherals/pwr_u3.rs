#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "PWR Address block."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pwr {
    ptr: *mut u8,
}
unsafe impl Send for Pwr {}
unsafe impl Sync for Pwr {}
impl Pwr {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "PWR control register 1."]
    #[inline(always)]
    pub const fn cr1(self) -> crate::common::Reg<regs::Cr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "PWR control register 2."]
    #[inline(always)]
    pub const fn cr2(self) -> crate::common::Reg<regs::Cr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "PWR control register 3."]
    #[inline(always)]
    pub const fn cr3(self) -> crate::common::Reg<regs::Cr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "PWR voltage scaling register."]
    #[inline(always)]
    pub const fn vosr(self) -> crate::common::Reg<regs::Vosr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "PWR supply voltage monitoring control register."]
    #[inline(always)]
    pub const fn svmcr(self) -> crate::common::Reg<regs::Svmcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "PWR wakeup control register 1."]
    #[inline(always)]
    pub const fn wucr1(self) -> crate::common::Reg<regs::Wucr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "PWR wakeup control register 2."]
    #[inline(always)]
    pub const fn wucr2(self) -> crate::common::Reg<regs::Wucr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "PWR wakeup control register 3."]
    #[inline(always)]
    pub const fn wucr3(self) -> crate::common::Reg<regs::Wucr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "PWR Backup domain control register."]
    #[inline(always)]
    pub const fn bdcr(self) -> crate::common::Reg<regs::Bdcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "PWR disable Backup domain register."]
    #[inline(always)]
    pub const fn dbpcr(self) -> crate::common::Reg<regs::Dbpcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "PWR security configuration register."]
    #[inline(always)]
    pub const fn seccfgr(self) -> crate::common::Reg<regs::Seccfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "PWR privilege control register."]
    #[inline(always)]
    pub const fn privcfgr(self) -> crate::common::Reg<regs::Privcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "PWR status register."]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "PWR supply voltage monitoring status register."]
    #[inline(always)]
    pub const fn svmsr(self) -> crate::common::Reg<regs::Svmsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "PWR wakeup status register."]
    #[inline(always)]
    pub const fn wusr(self) -> crate::common::Reg<regs::Wusr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "PWR wakeup status clear register."]
    #[inline(always)]
    pub const fn wuscr(self) -> crate::common::Reg<regs::Wuscr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "PWR apply pull configuration register."]
    #[inline(always)]
    pub const fn apcr(self) -> crate::common::Reg<regs::Apcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "PWR port x pull-up control register (ports A..H). Port F only on STM32U3B5/3C5."]
    #[inline(always)]
    pub const fn pucr(self, n: usize) -> crate::common::Reg<regs::Pcr, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize + n * 8usize) as _) }
    }
    #[doc = "PWR port x pull-down control register (ports A..H). Port F only on STM32U3B5/3C5."]
    #[inline(always)]
    pub const fn pdcr(self, n: usize) -> crate::common::Reg<regs::Pcr, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize + n * 8usize) as _) }
    }
    #[doc = "PWR I3C pull-up control register 1."]
    #[inline(always)]
    pub const fn i3cpucr1(self) -> crate::common::Reg<regs::I3cpucr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xb0usize) as _) }
    }
    #[doc = "PWR I3C pull-up control register 2."]
    #[inline(always)]
    pub const fn i3cpucr2(self) -> crate::common::Reg<regs::I3cpucr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0xb4usize) as _) }
    }
}
pub mod regs {
    #[doc = "PWR apply pull configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apcr(pub u32);
    impl Apcr {
        #[doc = "When this bit is set, the I/O pull-up and pull-down configurations defined in PUCRx and PDCRx are applied. When this bit is cleared, PUCRx and PDCRx are not applied to the I/Os."]
        #[must_use]
        #[inline(always)]
        pub const fn apc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "When this bit is set, the I/O pull-up and pull-down configurations defined in PUCRx and PDCRx are applied. When this bit is cleared, PUCRx and PDCRx are not applied to the I/Os."]
        #[inline(always)]
        pub const fn set_apc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Apcr {
        #[inline(always)]
        fn default() -> Apcr {
            Apcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Apcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Apcr").field("apc", &self.apc()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Apcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Apcr {{ apc: {=bool:?} }}", self.apc())
        }
    }
    #[doc = "PWR Backup domain control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bdcr(pub u32);
    impl Bdcr {
        #[doc = "VBAT charging enable. 0: VBAT battery charging disabled 1: VBAT battery charging enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn vbe(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "VBAT charging enable. 0: VBAT battery charging disabled 1: VBAT battery charging enabled."]
        #[inline(always)]
        pub const fn set_vbe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "VBAT charging resistor selection. 0: Charge VBAT through a 5 k ohm resistor 1: Charge VBAT through a 1.5 k ohm resistor."]
        #[must_use]
        #[inline(always)]
        pub const fn vbrs(&self) -> super::vals::Vbrs {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Vbrs::from_bits(val as u8)
        }
        #[doc = "VBAT charging resistor selection. 0: Charge VBAT through a 5 k ohm resistor 1: Charge VBAT through a 1.5 k ohm resistor."]
        #[inline(always)]
        pub const fn set_vbrs(&mut self, val: super::vals::Vbrs) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Bdcr {
        #[inline(always)]
        fn default() -> Bdcr {
            Bdcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bdcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bdcr")
                .field("vbe", &self.vbe())
                .field("vbrs", &self.vbrs())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bdcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Bdcr {{ vbe: {=bool:?}, vbrs: {:?} }}", self.vbe(), self.vbrs())
        }
    }
    #[doc = "PWR control register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr1(pub u32);
    impl Cr1 {
        #[doc = "These bits select the low-power mode entered when the CPU enters the Deepsleep mode. 000: Stop 0 mode 001: Stop 1 mode 010: Stop 2 mode 011: Stop 3 mode 100-101: Standby mode 110-111: Shutdown mode."]
        #[must_use]
        #[inline(always)]
        pub const fn lpms(&self) -> super::vals::Lpms {
            let val = (self.0 >> 0usize) & 0x07;
            super::vals::Lpms::from_bits(val as u8)
        }
        #[doc = "These bits select the low-power mode entered when the CPU enters the Deepsleep mode. 000: Stop 0 mode 001: Stop 1 mode 010: Stop 2 mode 011: Stop 3 mode 100-101: Standby mode 110-111: Shutdown mode."]
        #[inline(always)]
        pub const fn set_lpms(&mut self, val: super::vals::Lpms) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val.to_bits() as u32) & 0x07) << 0usize);
        }
        #[doc = "This bit is used to keep the SRAM2 page 1 content in Standby mode. The SRAM2 page 1 corresponds to the first 8 Kbytes of the SRAM2 (from SRAM2 base address to SRAM2 base address + 0x1FFF). 0: SRAM2 page1 content not retained in Standby mode 1: SRAM2 page1 content retained in Standby mode Note: This bit has no effect in Shutdown mode."]
        #[must_use]
        #[inline(always)]
        pub const fn rrsb1(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is used to keep the SRAM2 page 1 content in Standby mode. The SRAM2 page 1 corresponds to the first 8 Kbytes of the SRAM2 (from SRAM2 base address to SRAM2 base address + 0x1FFF). 0: SRAM2 page1 content not retained in Standby mode 1: SRAM2 page1 content retained in Standby mode Note: This bit has no effect in Shutdown mode."]
        #[inline(always)]
        pub const fn set_rrsb1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "This bit is used to keep the SRAM2 page 2 content in Standby mode. The SRAM2 page 2 corresponds to the 24 Kbytes of the SRAM2 (from SRAM2 base address + 0x2000 to SRAM2 base address + 0x7FFF). 0: SRAM2 page2 content not retained in Standby mode 1: SRAM2 page2 content retained in Standby mode Note: This bit has no effect in Shutdown mode."]
        #[must_use]
        #[inline(always)]
        pub const fn rrsb2(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is used to keep the SRAM2 page 2 content in Standby mode. The SRAM2 page 2 corresponds to the 24 Kbytes of the SRAM2 (from SRAM2 base address + 0x2000 to SRAM2 base address + 0x7FFF). 0: SRAM2 page2 content not retained in Standby mode 1: SRAM2 page2 content retained in Standby mode Note: This bit has no effect in Shutdown mode."]
        #[inline(always)]
        pub const fn set_rrsb2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "This bit is used to keep the SRAM2 page 3 content in Standby mode. The SRAM2 page 3 corresponds to the last 32 Kbytes of the SRAM2 (from SRAM2 base address + 0x8000 to SRAM2 base address + 0xFFFF). 0: SRAM2 page3 content not retained in Standby mode 1: SRAM2 page3 content retained in Standby mode Note: This bit has no effect in Shutdown mode."]
        #[must_use]
        #[inline(always)]
        pub const fn rrsb3(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is used to keep the SRAM2 page 3 content in Standby mode. The SRAM2 page 3 corresponds to the last 32 Kbytes of the SRAM2 (from SRAM2 base address + 0x8000 to SRAM2 base address + 0xFFFF). 0: SRAM2 page3 content not retained in Standby mode 1: SRAM2 page3 content retained in Standby mode Note: This bit has no effect in Shutdown mode."]
        #[inline(always)]
        pub const fn set_rrsb3(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "This bit is used to reduce the consumption by configuring the BOR in discontinuous mode. This bit has effect only when the BOR level 0 is selected and when the device is in Standby mode. This bit must be set to reach the lowest power consumption in Standby mode. 0: BOR level 0 operating in continuous (normal) mode in Standby mode 1: BOR level 0 operating in discontinuous (ultra-low power) mode in Standby mode."]
        #[must_use]
        #[inline(always)]
        pub const fn ulpmen(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is used to reduce the consumption by configuring the BOR in discontinuous mode. This bit has effect only when the BOR level 0 is selected and when the device is in Standby mode. This bit must be set to reach the lowest power consumption in Standby mode. 0: BOR level 0 operating in continuous (normal) mode in Standby mode 1: BOR level 0 operating in discontinuous (ultra-low power) mode in Standby mode."]
        #[inline(always)]
        pub const fn set_ulpmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "This bit is used to reduce the consumption by powering off the SRAM1. 0: SRAM1 powered on 1: SRAM1 powered off Note: When this bit is cleared to 0, wait for more than 1.6us before accessing the SRAM."]
        #[must_use]
        #[inline(always)]
        pub const fn sram1pd(&self) -> super::vals::Srampd {
            let val = (self.0 >> 8usize) & 0x01;
            super::vals::Srampd::from_bits(val as u8)
        }
        #[doc = "This bit is used to reduce the consumption by powering off the SRAM1. 0: SRAM1 powered on 1: SRAM1 powered off Note: When this bit is cleared to 0, wait for more than 1.6us before accessing the SRAM."]
        #[inline(always)]
        pub const fn set_sram1pd(&mut self, val: super::vals::Srampd) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val.to_bits() as u32) & 0x01) << 8usize);
        }
        #[doc = "This bit is used to reduce the consumption by powering off the SRAM2. 0: SRAM2 powered on 1: SRAM2 powered off Note: When this bit is cleared to 0, wait for more than 1.6us before accessing the SRAM."]
        #[must_use]
        #[inline(always)]
        pub const fn sram2pd(&self) -> super::vals::Srampd {
            let val = (self.0 >> 9usize) & 0x01;
            super::vals::Srampd::from_bits(val as u8)
        }
        #[doc = "This bit is used to reduce the consumption by powering off the SRAM2. 0: SRAM2 powered on 1: SRAM2 powered off Note: When this bit is cleared to 0, wait for more than 1.6us before accessing the SRAM."]
        #[inline(always)]
        pub const fn set_sram2pd(&mut self, val: super::vals::Srampd) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
        }
        #[doc = "SRAM3 power down. 0: SRAM3 powered on 1: SRAM3 powered off. Only available on STM32U3B5/3C5."]
        #[must_use]
        #[inline(always)]
        pub const fn sram3pd(&self) -> super::vals::Srampd {
            let val = (self.0 >> 10usize) & 0x01;
            super::vals::Srampd::from_bits(val as u8)
        }
        #[doc = "SRAM3 power down. 0: SRAM3 powered on 1: SRAM3 powered off. Only available on STM32U3B5/3C5."]
        #[inline(always)]
        pub const fn set_sram3pd(&mut self, val: super::vals::Srampd) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val.to_bits() as u32) & 0x01) << 10usize);
        }
        #[doc = "SRAM4 power down. 0: SRAM4 powered on 1: SRAM4 powered off. Only available on STM32U3B5/3C5."]
        #[must_use]
        #[inline(always)]
        pub const fn sram4pd(&self) -> super::vals::Srampd {
            let val = (self.0 >> 11usize) & 0x01;
            super::vals::Srampd::from_bits(val as u8)
        }
        #[doc = "SRAM4 power down. 0: SRAM4 powered on 1: SRAM4 powered off. Only available on STM32U3B5/3C5."]
        #[inline(always)]
        pub const fn set_sram4pd(&mut self, val: super::vals::Srampd) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
        }
    }
    impl Default for Cr1 {
        #[inline(always)]
        fn default() -> Cr1 {
            Cr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr1")
                .field("lpms", &self.lpms())
                .field("rrsb1", &self.rrsb1())
                .field("rrsb2", &self.rrsb2())
                .field("rrsb3", &self.rrsb3())
                .field("ulpmen", &self.ulpmen())
                .field("sram1pd", &self.sram1pd())
                .field("sram2pd", &self.sram2pd())
                .field("sram3pd", &self.sram3pd())
                .field("sram4pd", &self.sram4pd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr1 {{ lpms: {:?}, rrsb1: {=bool:?}, rrsb2: {=bool:?}, rrsb3: {=bool:?}, ulpmen: {=bool:?}, sram1pd: {:?}, sram2pd: {:?}, sram3pd: {:?}, sram4pd: {:?} }}",
                self.lpms(),
                self.rrsb1(),
                self.rrsb2(),
                self.rrsb3(),
                self.ulpmen(),
                self.sram1pd(),
                self.sram2pd(),
                self.sram3pd(),
                self.sram4pd()
            )
        }
    }
    #[doc = "PWR control register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr2(pub u32);
    impl Cr2 {
        #[doc = "SRAM1 page x power-down in Stop 1, Stop 2, and Stop 3 modes. Pages 1 to 2 are 16 Kbytes, pages 3 to 7 are 32 Kbytes. Pages 6 and 7 are not available on STM32U356/366."]
        #[must_use]
        #[inline(always)]
        pub const fn sram1pds(&self, n: usize) -> super::vals::Pds {
            assert!(n < 7usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Pds::from_bits(val as u8)
        }
        #[doc = "SRAM1 page x power-down in Stop 1, Stop 2, and Stop 3 modes. Pages 1 to 2 are 16 Kbytes, pages 3 to 7 are 32 Kbytes. Pages 6 and 7 are not available on STM32U356/366."]
        #[inline(always)]
        pub const fn set_sram1pds(&mut self, n: usize, val: super::vals::Pds) {
            assert!(n < 7usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
        #[doc = "SRAM3 page x (64 Kbytes) power-down in Stop 1, Stop 2, and Stop 3 modes. Only available on STM32U3B5/3C5."]
        #[must_use]
        #[inline(always)]
        pub const fn sram3pds(&self, n: usize) -> super::vals::Pds {
            assert!(n < 5usize);
            let offs = 8usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Pds::from_bits(val as u8)
        }
        #[doc = "SRAM3 page x (64 Kbytes) power-down in Stop 1, Stop 2, and Stop 3 modes. Only available on STM32U3B5/3C5."]
        #[inline(always)]
        pub const fn set_sram3pds(&mut self, n: usize, val: super::vals::Pds) {
            assert!(n < 5usize);
            let offs = 8usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
        #[doc = "SRAM2 page 1 (32 Kbytes) power-down in Stop 1, Stop 2, and Stop 3 modes. 0: SRAM2 page 1 content retained in Stop modes 1: SRAM2 page 1 content lost in Stop modes."]
        #[must_use]
        #[inline(always)]
        pub const fn sram2pds1(&self) -> super::vals::Pds {
            let val = (self.0 >> 16usize) & 0x01;
            super::vals::Pds::from_bits(val as u8)
        }
        #[doc = "SRAM2 page 1 (32 Kbytes) power-down in Stop 1, Stop 2, and Stop 3 modes. 0: SRAM2 page 1 content retained in Stop modes 1: SRAM2 page 1 content lost in Stop modes."]
        #[inline(always)]
        pub const fn set_sram2pds1(&mut self, val: super::vals::Pds) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val.to_bits() as u32) & 0x01) << 16usize);
        }
        #[doc = "SRAM2 page 2 (24 Kbytes) power-down in Stop 1, Stop 2, and Stop 3 modes. 0: SRAM2 page 2 content retained in Stop modes 1: SRAM2 page 2 content lost in Stop modes."]
        #[must_use]
        #[inline(always)]
        pub const fn sram2pds2(&self) -> super::vals::Pds {
            let val = (self.0 >> 17usize) & 0x01;
            super::vals::Pds::from_bits(val as u8)
        }
        #[doc = "SRAM2 page 2 (24 Kbytes) power-down in Stop 1, Stop 2, and Stop 3 modes. 0: SRAM2 page 2 content retained in Stop modes 1: SRAM2 page 2 content lost in Stop modes."]
        #[inline(always)]
        pub const fn set_sram2pds2(&mut self, val: super::vals::Pds) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val.to_bits() as u32) & 0x01) << 17usize);
        }
        #[doc = "SRAM2 page 3 (8 Kbytes) power-down in Stop 1, Stop 2, and Stop 3 modes. 0: SRAM2 page 3 content retained in Stop modes 1: SRAM2 page 3 content lost in Stop modes."]
        #[must_use]
        #[inline(always)]
        pub const fn sram2pds3(&self) -> super::vals::Pds {
            let val = (self.0 >> 18usize) & 0x01;
            super::vals::Pds::from_bits(val as u8)
        }
        #[doc = "SRAM2 page 3 (8 Kbytes) power-down in Stop 1, Stop 2, and Stop 3 modes. 0: SRAM2 page 3 content retained in Stop modes 1: SRAM2 page 3 content lost in Stop modes."]
        #[inline(always)]
        pub const fn set_sram2pds3(&mut self, val: super::vals::Pds) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val.to_bits() as u32) & 0x01) << 18usize);
        }
        #[doc = "SRAM4 power-down in Stop 1, Stop 2, and Stop 3 modes. Only available on STM32U3B5/3C5."]
        #[must_use]
        #[inline(always)]
        pub const fn sram4pds(&self) -> super::vals::Pds {
            let val = (self.0 >> 20usize) & 0x01;
            super::vals::Pds::from_bits(val as u8)
        }
        #[doc = "SRAM4 power-down in Stop 1, Stop 2, and Stop 3 modes. Only available on STM32U3B5/3C5."]
        #[inline(always)]
        pub const fn set_sram4pds(&mut self, val: super::vals::Pds) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val.to_bits() as u32) & 0x01) << 20usize);
        }
        #[doc = "ICACHE SRAM power-down in Stop 1, Stop 2, and Stop 3 modes. 0: ICACHE SRAM content retained in Stop modes 1: ICACHE SRAM content lost in Stop modes."]
        #[must_use]
        #[inline(always)]
        pub const fn icrampds(&self) -> super::vals::Pds {
            let val = (self.0 >> 25usize) & 0x01;
            super::vals::Pds::from_bits(val as u8)
        }
        #[doc = "ICACHE SRAM power-down in Stop 1, Stop 2, and Stop 3 modes. 0: ICACHE SRAM content retained in Stop modes 1: ICACHE SRAM content lost in Stop modes."]
        #[inline(always)]
        pub const fn set_icrampds(&mut self, val: super::vals::Pds) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val.to_bits() as u32) & 0x01) << 25usize);
        }
        #[doc = "FDCAN and USB SRAM power-down in Stop 1, Stop 2, and Stop 3 modes. 0: FDCAN and USB peripherals SRAM content retained in Stop modes 1: FDCAN and USB peripherals SRAM content lost in Stop modes."]
        #[must_use]
        #[inline(always)]
        pub const fn prampds(&self) -> super::vals::Pds {
            let val = (self.0 >> 26usize) & 0x01;
            super::vals::Pds::from_bits(val as u8)
        }
        #[doc = "FDCAN and USB SRAM power-down in Stop 1, Stop 2, and Stop 3 modes. 0: FDCAN and USB peripherals SRAM content retained in Stop modes 1: FDCAN and USB peripherals SRAM content lost in Stop modes."]
        #[inline(always)]
        pub const fn set_prampds(&mut self, val: super::vals::Pds) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val.to_bits() as u32) & 0x01) << 26usize);
        }
        #[doc = "PKA SRAM power-down in Stop 1, Stop 2, and Stop 3 modes. 0: PKA SRAM content retained in Stop modes 1: PKA SRAM content lost in Stop modes."]
        #[must_use]
        #[inline(always)]
        pub const fn pkarampds(&self) -> super::vals::Pds {
            let val = (self.0 >> 27usize) & 0x01;
            super::vals::Pds::from_bits(val as u8)
        }
        #[doc = "PKA SRAM power-down in Stop 1, Stop 2, and Stop 3 modes. 0: PKA SRAM content retained in Stop modes 1: PKA SRAM content lost in Stop modes."]
        #[inline(always)]
        pub const fn set_pkarampds(&mut self, val: super::vals::Pds) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val.to_bits() as u32) & 0x01) << 27usize);
        }
        #[doc = "This bit is used to obtain the best trade-off between low-power consumption and wakeup time. SRAMs wakeup time increases the wakeup time when exiting Stop 0 and 1 modes, and also increases the GPDMA1 access time to SRAMs during Stop modes. 0: SRAMs enters low-power mode in Stop 0 and Stop 1 modes (source biasing for lower-power consumption). 1: SRAMs remains in normal mode in Stop 0 and Stop 1 modes (higher consumption but no SRAM wakeup time). Note: in case one or several SRAMs are configured to be in power-down in Stop mode, setting SRAMFWU bit has no effect."]
        #[must_use]
        #[inline(always)]
        pub const fn sramfwu(&self) -> super::vals::Sramfwu {
            let val = (self.0 >> 28usize) & 0x01;
            super::vals::Sramfwu::from_bits(val as u8)
        }
        #[doc = "This bit is used to obtain the best trade-off between low-power consumption and wakeup time. SRAMs wakeup time increases the wakeup time when exiting Stop 0 and 1 modes, and also increases the GPDMA1 access time to SRAMs during Stop modes. 0: SRAMs enters low-power mode in Stop 0 and Stop 1 modes (source biasing for lower-power consumption). 1: SRAMs remains in normal mode in Stop 0 and Stop 1 modes (higher consumption but no SRAM wakeup time). Note: in case one or several SRAMs are configured to be in power-down in Stop mode, setting SRAMFWU bit has no effect."]
        #[inline(always)]
        pub const fn set_sramfwu(&mut self, val: super::vals::Sramfwu) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val.to_bits() as u32) & 0x01) << 28usize);
        }
        #[doc = "This bit is used to obtain the best trade-off between low-power consumption and wakeup time when exiting the Stop 0 or Stop 1 modes. When this bit is set, the Flash memory remains in normal mode in Stop 0 and Stop 1 modes, which offers a faster startup time with higher consumption. 0: Flash memory enters low-power mode in Stop 0 and Stop 1 modes (lower-power consumption). 1: Flash memory remains in normal mode in Stop 0 and Stop 1 modes (faster wakeup time)."]
        #[must_use]
        #[inline(always)]
        pub const fn flashfwu(&self) -> super::vals::Flashfwu {
            let val = (self.0 >> 29usize) & 0x01;
            super::vals::Flashfwu::from_bits(val as u8)
        }
        #[doc = "This bit is used to obtain the best trade-off between low-power consumption and wakeup time when exiting the Stop 0 or Stop 1 modes. When this bit is set, the Flash memory remains in normal mode in Stop 0 and Stop 1 modes, which offers a faster startup time with higher consumption. 0: Flash memory enters low-power mode in Stop 0 and Stop 1 modes (lower-power consumption). 1: Flash memory remains in normal mode in Stop 0 and Stop 1 modes (faster wakeup time)."]
        #[inline(always)]
        pub const fn set_flashfwu(&mut self, val: super::vals::Flashfwu) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val.to_bits() as u32) & 0x01) << 29usize);
        }
    }
    impl Default for Cr2 {
        #[inline(always)]
        fn default() -> Cr2 {
            Cr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr2")
                .field("sram1pds[0]", &self.sram1pds(0usize))
                .field("sram1pds[1]", &self.sram1pds(1usize))
                .field("sram1pds[2]", &self.sram1pds(2usize))
                .field("sram1pds[3]", &self.sram1pds(3usize))
                .field("sram1pds[4]", &self.sram1pds(4usize))
                .field("sram1pds[5]", &self.sram1pds(5usize))
                .field("sram1pds[6]", &self.sram1pds(6usize))
                .field("sram3pds[0]", &self.sram3pds(0usize))
                .field("sram3pds[1]", &self.sram3pds(1usize))
                .field("sram3pds[2]", &self.sram3pds(2usize))
                .field("sram3pds[3]", &self.sram3pds(3usize))
                .field("sram3pds[4]", &self.sram3pds(4usize))
                .field("sram2pds1", &self.sram2pds1())
                .field("sram2pds2", &self.sram2pds2())
                .field("sram2pds3", &self.sram2pds3())
                .field("sram4pds", &self.sram4pds())
                .field("icrampds", &self.icrampds())
                .field("prampds", &self.prampds())
                .field("pkarampds", &self.pkarampds())
                .field("sramfwu", &self.sramfwu())
                .field("flashfwu", &self.flashfwu())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr2 {{ sram1pds[0]: {:?}, sram1pds[1]: {:?}, sram1pds[2]: {:?}, sram1pds[3]: {:?}, sram1pds[4]: {:?}, sram1pds[5]: {:?}, sram1pds[6]: {:?}, sram3pds[0]: {:?}, sram3pds[1]: {:?}, sram3pds[2]: {:?}, sram3pds[3]: {:?}, sram3pds[4]: {:?}, sram2pds1: {:?}, sram2pds2: {:?}, sram2pds3: {:?}, sram4pds: {:?}, icrampds: {:?}, prampds: {:?}, pkarampds: {:?}, sramfwu: {:?}, flashfwu: {:?} }}",
                self.sram1pds(0usize),
                self.sram1pds(1usize),
                self.sram1pds(2usize),
                self.sram1pds(3usize),
                self.sram1pds(4usize),
                self.sram1pds(5usize),
                self.sram1pds(6usize),
                self.sram3pds(0usize),
                self.sram3pds(1usize),
                self.sram3pds(2usize),
                self.sram3pds(3usize),
                self.sram3pds(4usize),
                self.sram2pds1(),
                self.sram2pds2(),
                self.sram2pds3(),
                self.sram4pds(),
                self.icrampds(),
                self.prampds(),
                self.pkarampds(),
                self.sramfwu(),
                self.flashfwu()
            )
        }
    }
    #[doc = "PWR control register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr3(pub u32);
    impl Cr3 {
        #[doc = "Regulator selection. 0: LDO selected 1: SMPS selected Note: REGSEL is reserved and must be kept at reset value in packages without SMPS."]
        #[must_use]
        #[inline(always)]
        pub const fn regsel(&self) -> super::vals::Regsel {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Regsel::from_bits(val as u8)
        }
        #[doc = "Regulator selection. 0: LDO selected 1: SMPS selected Note: REGSEL is reserved and must be kept at reset value in packages without SMPS."]
        #[inline(always)]
        pub const fn set_regsel(&mut self, val: super::vals::Regsel) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
        #[doc = "Fast soft start. 0: LDO/SMPS fast startup disabled (limited inrush current) 1: LDO/SMPS fast startup enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn fsten(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Fast soft start. 0: LDO/SMPS fast startup disabled (limited inrush current) 1: LDO/SMPS fast startup enabled."]
        #[inline(always)]
        pub const fn set_fsten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Cr3 {
        #[inline(always)]
        fn default() -> Cr3 {
            Cr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr3")
                .field("regsel", &self.regsel())
                .field("fsten", &self.fsten())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr3 {{ regsel: {:?}, fsten: {=bool:?} }}",
                self.regsel(),
                self.fsten()
            )
        }
    }
    #[doc = "PWR disable Backup domain register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dbpcr(pub u32);
    impl Dbpcr {
        #[doc = "In reset state, all registers and SRAM in Backup domain are protected against parasitic write access. This bit must be set to enable the write access to these registers. 0: Write access to Backup domain disabled 1: Write access to Backup domain enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn dbp(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "In reset state, all registers and SRAM in Backup domain are protected against parasitic write access. This bit must be set to enable the write access to these registers. 0: Write access to Backup domain disabled 1: Write access to Backup domain enabled."]
        #[inline(always)]
        pub const fn set_dbp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Dbpcr {
        #[inline(always)]
        fn default() -> Dbpcr {
            Dbpcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dbpcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dbpcr").field("dbp", &self.dbp()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dbpcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dbpcr {{ dbp: {=bool:?} }}", self.dbp())
        }
    }
    #[doc = "PWR I3C pull-up control register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct I3cpucr1(pub u32);
    impl I3cpucr1 {
        #[doc = "When set, the bit activates the I3C pull-up on PA1."]
        #[must_use]
        #[inline(always)]
        pub const fn pa1_i3cpu(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PA1."]
        #[inline(always)]
        pub const fn set_pa1_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PA6."]
        #[must_use]
        #[inline(always)]
        pub const fn pa6_i3cpu(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PA6."]
        #[inline(always)]
        pub const fn set_pa6_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PA7."]
        #[must_use]
        #[inline(always)]
        pub const fn pa7_i3cpu(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PA7."]
        #[inline(always)]
        pub const fn set_pa7_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB2."]
        #[must_use]
        #[inline(always)]
        pub const fn pb2_i3cpu(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB2."]
        #[inline(always)]
        pub const fn set_pb2_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB6."]
        #[must_use]
        #[inline(always)]
        pub const fn pb6_i3cpu(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB6."]
        #[inline(always)]
        pub const fn set_pb6_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB8."]
        #[must_use]
        #[inline(always)]
        pub const fn pb8_i3cpu(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB8."]
        #[inline(always)]
        pub const fn set_pb8_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB9."]
        #[must_use]
        #[inline(always)]
        pub const fn pb9_i3cpu(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB9."]
        #[inline(always)]
        pub const fn set_pb9_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB10."]
        #[must_use]
        #[inline(always)]
        pub const fn pb10_i3cpu(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB10."]
        #[inline(always)]
        pub const fn set_pb10_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB12."]
        #[must_use]
        #[inline(always)]
        pub const fn pb12_i3cpu(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB12."]
        #[inline(always)]
        pub const fn set_pb12_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB13."]
        #[must_use]
        #[inline(always)]
        pub const fn pb13_i3cpu(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB13."]
        #[inline(always)]
        pub const fn set_pb13_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB14."]
        #[must_use]
        #[inline(always)]
        pub const fn pb14_i3cpu(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PB14."]
        #[inline(always)]
        pub const fn set_pb14_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Port B pin 7 I3C pull-up. Not available on STM32U375/385."]
        #[must_use]
        #[inline(always)]
        pub const fn pb7_i3cpu(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Port B pin 7 I3C pull-up. Not available on STM32U375/385."]
        #[inline(always)]
        pub const fn set_pb7_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
    }
    impl Default for I3cpucr1 {
        #[inline(always)]
        fn default() -> I3cpucr1 {
            I3cpucr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for I3cpucr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("I3cpucr1")
                .field("pa1_i3cpu", &self.pa1_i3cpu())
                .field("pa6_i3cpu", &self.pa6_i3cpu())
                .field("pa7_i3cpu", &self.pa7_i3cpu())
                .field("pb2_i3cpu", &self.pb2_i3cpu())
                .field("pb6_i3cpu", &self.pb6_i3cpu())
                .field("pb8_i3cpu", &self.pb8_i3cpu())
                .field("pb9_i3cpu", &self.pb9_i3cpu())
                .field("pb10_i3cpu", &self.pb10_i3cpu())
                .field("pb12_i3cpu", &self.pb12_i3cpu())
                .field("pb13_i3cpu", &self.pb13_i3cpu())
                .field("pb14_i3cpu", &self.pb14_i3cpu())
                .field("pb7_i3cpu", &self.pb7_i3cpu())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for I3cpucr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "I3cpucr1 {{ pa1_i3cpu: {=bool:?}, pa6_i3cpu: {=bool:?}, pa7_i3cpu: {=bool:?}, pb2_i3cpu: {=bool:?}, pb6_i3cpu: {=bool:?}, pb8_i3cpu: {=bool:?}, pb9_i3cpu: {=bool:?}, pb10_i3cpu: {=bool:?}, pb12_i3cpu: {=bool:?}, pb13_i3cpu: {=bool:?}, pb14_i3cpu: {=bool:?}, pb7_i3cpu: {=bool:?} }}",
                self.pa1_i3cpu(),
                self.pa6_i3cpu(),
                self.pa7_i3cpu(),
                self.pb2_i3cpu(),
                self.pb6_i3cpu(),
                self.pb8_i3cpu(),
                self.pb9_i3cpu(),
                self.pb10_i3cpu(),
                self.pb12_i3cpu(),
                self.pb13_i3cpu(),
                self.pb14_i3cpu(),
                self.pb7_i3cpu()
            )
        }
    }
    #[doc = "PWR I3C pull-up control register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct I3cpucr2(pub u32);
    impl I3cpucr2 {
        #[doc = "When set, the bit activates the I3C pull-up on PC0."]
        #[must_use]
        #[inline(always)]
        pub const fn pc0_i3cpu(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PC0."]
        #[inline(always)]
        pub const fn set_pc0_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PC1."]
        #[must_use]
        #[inline(always)]
        pub const fn pc1_i3cpu(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PC1."]
        #[inline(always)]
        pub const fn set_pc1_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PD12."]
        #[must_use]
        #[inline(always)]
        pub const fn pd12_i3cpu(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PD12."]
        #[inline(always)]
        pub const fn set_pd12_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PD13."]
        #[must_use]
        #[inline(always)]
        pub const fn pd13_i3cpu(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PD13."]
        #[inline(always)]
        pub const fn set_pd13_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PG7."]
        #[must_use]
        #[inline(always)]
        pub const fn pg7_i3cpu(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PG7."]
        #[inline(always)]
        pub const fn set_pg7_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PG8."]
        #[must_use]
        #[inline(always)]
        pub const fn pg8_i3cpu(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PG8."]
        #[inline(always)]
        pub const fn set_pg8_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PG13."]
        #[must_use]
        #[inline(always)]
        pub const fn pg13_i3cpu(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PG13."]
        #[inline(always)]
        pub const fn set_pg13_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PG14."]
        #[must_use]
        #[inline(always)]
        pub const fn pg14_i3cpu(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PG14."]
        #[inline(always)]
        pub const fn set_pg14_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "When set, the bit activates the I3C pull-up on PH3."]
        #[must_use]
        #[inline(always)]
        pub const fn ph3_i3cpu(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "When set, the bit activates the I3C pull-up on PH3."]
        #[inline(always)]
        pub const fn set_ph3_i3cpu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
    }
    impl Default for I3cpucr2 {
        #[inline(always)]
        fn default() -> I3cpucr2 {
            I3cpucr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for I3cpucr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("I3cpucr2")
                .field("pc0_i3cpu", &self.pc0_i3cpu())
                .field("pc1_i3cpu", &self.pc1_i3cpu())
                .field("pd12_i3cpu", &self.pd12_i3cpu())
                .field("pd13_i3cpu", &self.pd13_i3cpu())
                .field("pg7_i3cpu", &self.pg7_i3cpu())
                .field("pg8_i3cpu", &self.pg8_i3cpu())
                .field("pg13_i3cpu", &self.pg13_i3cpu())
                .field("pg14_i3cpu", &self.pg14_i3cpu())
                .field("ph3_i3cpu", &self.ph3_i3cpu())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for I3cpucr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "I3cpucr2 {{ pc0_i3cpu: {=bool:?}, pc1_i3cpu: {=bool:?}, pd12_i3cpu: {=bool:?}, pd13_i3cpu: {=bool:?}, pg7_i3cpu: {=bool:?}, pg8_i3cpu: {=bool:?}, pg13_i3cpu: {=bool:?}, pg14_i3cpu: {=bool:?}, ph3_i3cpu: {=bool:?} }}",
                self.pc0_i3cpu(),
                self.pc1_i3cpu(),
                self.pd12_i3cpu(),
                self.pd13_i3cpu(),
                self.pg7_i3cpu(),
                self.pg8_i3cpu(),
                self.pg13_i3cpu(),
                self.pg14_i3cpu(),
                self.ph3_i3cpu()
            )
        }
    }
    #[doc = "PWR port pull control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pcr(pub u32);
    impl Pcr {
        #[doc = "Port pull bit y (y=0..15). Activates the pull-up/pull-down on Pxy when APC is set in PWR_APCR. Reserved bits: PA14 pull-up, PA13/PA15 pull-down, PB4 pull-down, PH2 and PH4..15; PG0/PG1 only on STM32U3B5/3C5."]
        #[must_use]
        #[inline(always)]
        pub const fn p(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Port pull bit y (y=0..15). Activates the pull-up/pull-down on Pxy when APC is set in PWR_APCR. Reserved bits: PA14 pull-up, PA13/PA15 pull-down, PB4 pull-down, PH2 and PH4..15; PG0/PG1 only on STM32U3B5/3C5."]
        #[inline(always)]
        pub const fn set_p(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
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
                .field("p[0]", &self.p(0usize))
                .field("p[1]", &self.p(1usize))
                .field("p[2]", &self.p(2usize))
                .field("p[3]", &self.p(3usize))
                .field("p[4]", &self.p(4usize))
                .field("p[5]", &self.p(5usize))
                .field("p[6]", &self.p(6usize))
                .field("p[7]", &self.p(7usize))
                .field("p[8]", &self.p(8usize))
                .field("p[9]", &self.p(9usize))
                .field("p[10]", &self.p(10usize))
                .field("p[11]", &self.p(11usize))
                .field("p[12]", &self.p(12usize))
                .field("p[13]", &self.p(13usize))
                .field("p[14]", &self.p(14usize))
                .field("p[15]", &self.p(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pcr {{ p[0]: {=bool:?}, p[1]: {=bool:?}, p[2]: {=bool:?}, p[3]: {=bool:?}, p[4]: {=bool:?}, p[5]: {=bool:?}, p[6]: {=bool:?}, p[7]: {=bool:?}, p[8]: {=bool:?}, p[9]: {=bool:?}, p[10]: {=bool:?}, p[11]: {=bool:?}, p[12]: {=bool:?}, p[13]: {=bool:?}, p[14]: {=bool:?}, p[15]: {=bool:?} }}",
                self.p(0usize),
                self.p(1usize),
                self.p(2usize),
                self.p(3usize),
                self.p(4usize),
                self.p(5usize),
                self.p(6usize),
                self.p(7usize),
                self.p(8usize),
                self.p(9usize),
                self.p(10usize),
                self.p(11usize),
                self.p(12usize),
                self.p(13usize),
                self.p(14usize),
                self.p(15usize)
            )
        }
    }
    #[doc = "PWR privilege control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Privcfgr(pub u32);
    impl Privcfgr {
        #[doc = "This bit is set and reset by software. It can be written only by a secure privileged access. 0: Read and write to PWR secure functions can be done by privileged or unprivileged access. 1: Read and write to PWR secure functions can be done by privileged access only."]
        #[must_use]
        #[inline(always)]
        pub const fn spriv(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is set and reset by software. It can be written only by a secure privileged access. 0: Read and write to PWR secure functions can be done by privileged or unprivileged access. 1: Read and write to PWR secure functions can be done by privileged access only."]
        #[inline(always)]
        pub const fn set_spriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "This bit is set and reset by software. It can be written only by privileged access, secure or non-secure. 0: Read and write to PWR non-secure functions can be done by privileged or unprivileged access. 1: Read and write to PWR non-secure functions can be done by privileged access only."]
        #[must_use]
        #[inline(always)]
        pub const fn nspriv(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is set and reset by software. It can be written only by privileged access, secure or non-secure. 0: Read and write to PWR non-secure functions can be done by privileged or unprivileged access. 1: Read and write to PWR non-secure functions can be done by privileged access only."]
        #[inline(always)]
        pub const fn set_nspriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Privcfgr {
        #[inline(always)]
        fn default() -> Privcfgr {
            Privcfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Privcfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Privcfgr")
                .field("spriv", &self.spriv())
                .field("nspriv", &self.nspriv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr {{ spriv: {=bool:?}, nspriv: {=bool:?} }}",
                self.spriv(),
                self.nspriv()
            )
        }
    }
    #[doc = "PWR security configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Seccfgr(pub u32);
    impl Seccfgr {
        #[doc = "WKUPx secure protection. 0: bits related to the WKUPx line in WUCR1, WUCR2, WUCR3 and WUSCR can be accessed with secure or nonsecure access. 1: secure access only."]
        #[must_use]
        #[inline(always)]
        pub const fn wupsec(&self, n: usize) -> bool {
            assert!(n < 10usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "WKUPx secure protection. 0: bits related to the WKUPx line in WUCR1, WUCR2, WUCR3 and WUSCR can be accessed with secure or nonsecure access. 1: secure access only."]
        #[inline(always)]
        pub const fn set_wupsec(&mut self, n: usize, val: bool) {
            assert!(n < 10usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Low-power mode secure protection. 0: CR1, CR2 and CSSF in the SR can be read and written with secure or non-secure access. 1: CR1, CR2, and CSSF in the SR can be read and written only with secure access."]
        #[must_use]
        #[inline(always)]
        pub const fn lpmsec(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Low-power mode secure protection. 0: CR1, CR2 and CSSF in the SR can be read and written with secure or non-secure access. 1: CR1, CR2, and CSSF in the SR can be read and written only with secure access."]
        #[inline(always)]
        pub const fn set_lpmsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Voltage detection and monitoring secure protection. 0: SVMCR and CR3 can be read and written with secure or non-secure access. 1: SVMCR and CR3 can be read and written only with secure access."]
        #[must_use]
        #[inline(always)]
        pub const fn vdmsec(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Voltage detection and monitoring secure protection. 0: SVMCR and CR3 can be read and written with secure or non-secure access. 1: SVMCR and CR3 can be read and written only with secure access."]
        #[inline(always)]
        pub const fn set_vdmsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Backup domain secure protection. 0: BDCR and DBPR can be read and written with secure or non-secure access. 1: BDCR and DBPR can be read and written only with secure access."]
        #[must_use]
        #[inline(always)]
        pub const fn vbsec(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Backup domain secure protection. 0: BDCR and DBPR can be read and written with secure or non-secure access. 1: BDCR and DBPR can be read and written only with secure access."]
        #[inline(always)]
        pub const fn set_vbsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Pull-up/pull-down secure protection. 0: APCR can be read and written with secure or non-secure access. 1: APCR can be read and written only with secure access."]
        #[must_use]
        #[inline(always)]
        pub const fn apcsec(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Pull-up/pull-down secure protection. 0: APCR can be read and written with secure or non-secure access. 1: APCR can be read and written only with secure access."]
        #[inline(always)]
        pub const fn set_apcsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Seccfgr {
        #[inline(always)]
        fn default() -> Seccfgr {
            Seccfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Seccfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Seccfgr")
                .field("wupsec[0]", &self.wupsec(0usize))
                .field("wupsec[1]", &self.wupsec(1usize))
                .field("wupsec[2]", &self.wupsec(2usize))
                .field("wupsec[3]", &self.wupsec(3usize))
                .field("wupsec[4]", &self.wupsec(4usize))
                .field("wupsec[5]", &self.wupsec(5usize))
                .field("wupsec[6]", &self.wupsec(6usize))
                .field("wupsec[7]", &self.wupsec(7usize))
                .field("wupsec[8]", &self.wupsec(8usize))
                .field("wupsec[9]", &self.wupsec(9usize))
                .field("lpmsec", &self.lpmsec())
                .field("vdmsec", &self.vdmsec())
                .field("vbsec", &self.vbsec())
                .field("apcsec", &self.apcsec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seccfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seccfgr {{ wupsec[0]: {=bool:?}, wupsec[1]: {=bool:?}, wupsec[2]: {=bool:?}, wupsec[3]: {=bool:?}, wupsec[4]: {=bool:?}, wupsec[5]: {=bool:?}, wupsec[6]: {=bool:?}, wupsec[7]: {=bool:?}, wupsec[8]: {=bool:?}, wupsec[9]: {=bool:?}, lpmsec: {=bool:?}, vdmsec: {=bool:?}, vbsec: {=bool:?}, apcsec: {=bool:?} }}",
                self.wupsec(0usize),
                self.wupsec(1usize),
                self.wupsec(2usize),
                self.wupsec(3usize),
                self.wupsec(4usize),
                self.wupsec(5usize),
                self.wupsec(6usize),
                self.wupsec(7usize),
                self.wupsec(8usize),
                self.wupsec(9usize),
                self.lpmsec(),
                self.vdmsec(),
                self.vbsec(),
                self.apcsec()
            )
        }
    }
    #[doc = "PWR status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "This bit is protected against non-secure access when LPMSEC=1 in SECCFGR. This bit is protected against unprivileged access when LPMSEC=1 and SPRIV=1 in PRIVCFGR, or when LPMSEC=0 and NSPRIV=1. Writing 1 to this bit clears the STOPF and SBF flags."]
        #[must_use]
        #[inline(always)]
        pub const fn cssf(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is protected against non-secure access when LPMSEC=1 in SECCFGR. This bit is protected against unprivileged access when LPMSEC=1 and SPRIV=1 in PRIVCFGR, or when LPMSEC=0 and NSPRIV=1. Writing 1 to this bit clears the STOPF and SBF flags."]
        #[inline(always)]
        pub const fn set_cssf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "This bit is set by hardware when the device enters a Stop mode, and is cleared by software by writing 1 to the CSSF bit. 0: The device did not enter any Stop mode. 1: The device entered a Stop mode."]
        #[must_use]
        #[inline(always)]
        pub const fn stopf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is set by hardware when the device enters a Stop mode, and is cleared by software by writing 1 to the CSSF bit. 0: The device did not enter any Stop mode. 1: The device entered a Stop mode."]
        #[inline(always)]
        pub const fn set_stopf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "This bit is set by hardware when the device enters the Standby mode, and is cleared by writing 1 to the CSSF bit, or by a power-on reset. It is not cleared by the system reset. 0: The device did not enter Standby mode. 1: The device entered Standby mode."]
        #[must_use]
        #[inline(always)]
        pub const fn sbf(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is set by hardware when the device enters the Standby mode, and is cleared by writing 1 to the CSSF bit, or by a power-on reset. It is not cleared by the system reset. 0: The device did not enter Standby mode. 1: The device entered Standby mode."]
        #[inline(always)]
        pub const fn set_sbf(&mut self, val: bool) {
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
                .field("cssf", &self.cssf())
                .field("stopf", &self.stopf())
                .field("sbf", &self.sbf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ cssf: {=bool:?}, stopf: {=bool:?}, sbf: {=bool:?} }}",
                self.cssf(),
                self.stopf(),
                self.sbf()
            )
        }
    }
    #[doc = "PWR supply voltage monitoring control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Svmcr(pub u32);
    impl Svmcr {
        #[doc = "Programmable voltage detector enable. 0: PVD disabled 1: PVD enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn pvde(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Programmable voltage detector enable. 0: PVD disabled 1: PVD enabled."]
        #[inline(always)]
        pub const fn set_pvde(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "These bits select the voltage threshold detected by the PVD: 000: VPVD0 around 2.0V 001: VPVD1 around 2.2V 010: VPVD2 around 2.4V 011: VPVD3 around 2.5V 100: VPVD4 around 2.6V 101: VPVD5 around 2.8V 110: VPVD6 around 2.9V 111: External input analog voltage PVD_IN (compared internally to VREFINT)."]
        #[must_use]
        #[inline(always)]
        pub const fn pvdls(&self) -> super::vals::Pvdls {
            let val = (self.0 >> 5usize) & 0x07;
            super::vals::Pvdls::from_bits(val as u8)
        }
        #[doc = "These bits select the voltage threshold detected by the PVD: 000: VPVD0 around 2.0V 001: VPVD1 around 2.2V 010: VPVD2 around 2.4V 011: VPVD3 around 2.5V 100: VPVD4 around 2.6V 101: VPVD5 around 2.8V 110: VPVD6 around 2.9V 111: External input analog voltage PVD_IN (compared internally to VREFINT)."]
        #[inline(always)]
        pub const fn set_pvdls(&mut self, val: super::vals::Pvdls) {
            self.0 = (self.0 & !(0x07 << 5usize)) | (((val.to_bits() as u32) & 0x07) << 5usize);
        }
        #[doc = "VDDUSB independent USB voltage monitor enable. 0: VDDUSB voltage monitor disabled 1: VDDUSB voltage monitor enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn uvmen(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "VDDUSB independent USB voltage monitor enable. 0: VDDUSB voltage monitor disabled 1: VDDUSB voltage monitor enabled."]
        #[inline(always)]
        pub const fn set_uvmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "VDDIO2 independent I/O voltage monitor enable. 0: VDDIO2 voltage monitor disabled 1: VDDIO2 voltage monitor enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn io2vmen(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO2 independent I/O voltage monitor enable. 0: VDDIO2 voltage monitor disabled 1: VDDIO2 voltage monitor enabled."]
        #[inline(always)]
        pub const fn set_io2vmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "VDDA independent analog supply voltage monitor 1 enable (1.6 V threshold). 0: VDDA voltage monitor 1 disabled 1: VDDA voltage monitor 1 enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn avm1en(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "VDDA independent analog supply voltage monitor 1 enable (1.6 V threshold). 0: VDDA voltage monitor 1 disabled 1: VDDA voltage monitor 1 enabled."]
        #[inline(always)]
        pub const fn set_avm1en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "VDDA independent analog supply voltage monitor 2 enable (1.8 V threshold). 0: VDDA voltage monitor 2 disabled 1: VDDA voltage monitor 2 enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn avm2en(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "VDDA independent analog supply voltage monitor 2 enable (1.8 V threshold). 0: VDDA voltage monitor 2 disabled 1: VDDA voltage monitor 2 enabled."]
        #[inline(always)]
        pub const fn set_avm2en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "This bit is used to validate the VDDUSB supply for electrical and logical isolation purpose. Setting this bit is mandatory to use the USB peripheral. If VDDUSB is not always present in the application, the VDDUSB voltage monitor can be used to determine whether this supply is ready or not. 0: VDDUSB not present: logical and electrical isolation is applied to ignore this supply. 1: VDDUSB valid."]
        #[must_use]
        #[inline(always)]
        pub const fn usv(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is used to validate the VDDUSB supply for electrical and logical isolation purpose. Setting this bit is mandatory to use the USB peripheral. If VDDUSB is not always present in the application, the VDDUSB voltage monitor can be used to determine whether this supply is ready or not. 0: VDDUSB not present: logical and electrical isolation is applied to ignore this supply. 1: VDDUSB valid."]
        #[inline(always)]
        pub const fn set_usv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "This bit is used to validate the VDDIO2 supply for electrical and logical isolation purpose. Setting this bit is mandatory to use PG\\[15:2\\]. If VDDIO2 is not always present in the application, the VDDIO2 voltage monitor can be used to determine whether this supply is ready or not. 0: VDDIO2 not present: logical and electrical isolation is applied to ignore this supply. 1: VDDIO2 valid."]
        #[must_use]
        #[inline(always)]
        pub const fn io2sv(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is used to validate the VDDIO2 supply for electrical and logical isolation purpose. Setting this bit is mandatory to use PG\\[15:2\\]. If VDDIO2 is not always present in the application, the VDDIO2 voltage monitor can be used to determine whether this supply is ready or not. 0: VDDIO2 not present: logical and electrical isolation is applied to ignore this supply. 1: VDDIO2 valid."]
        #[inline(always)]
        pub const fn set_io2sv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "This bit is used to validate the VDDA supply for electrical and logical isolation purpose. Setting this bit is mandatory to use the analog peripherals. If VDDA is not always present in the application, the VDDA voltage monitor can be used to determine whether this supply is ready or not. 0: VDDA not present: logical and electrical isolation is applied to ignore this supply. 1: VDDA valid."]
        #[must_use]
        #[inline(always)]
        pub const fn asv(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is used to validate the VDDA supply for electrical and logical isolation purpose. Setting this bit is mandatory to use the analog peripherals. If VDDA is not always present in the application, the VDDA voltage monitor can be used to determine whether this supply is ready or not. 0: VDDA not present: logical and electrical isolation is applied to ignore this supply. 1: VDDA valid."]
        #[inline(always)]
        pub const fn set_asv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
    }
    impl Default for Svmcr {
        #[inline(always)]
        fn default() -> Svmcr {
            Svmcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Svmcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Svmcr")
                .field("pvde", &self.pvde())
                .field("pvdls", &self.pvdls())
                .field("uvmen", &self.uvmen())
                .field("io2vmen", &self.io2vmen())
                .field("avm1en", &self.avm1en())
                .field("avm2en", &self.avm2en())
                .field("usv", &self.usv())
                .field("io2sv", &self.io2sv())
                .field("asv", &self.asv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Svmcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Svmcr {{ pvde: {=bool:?}, pvdls: {:?}, uvmen: {=bool:?}, io2vmen: {=bool:?}, avm1en: {=bool:?}, avm2en: {=bool:?}, usv: {=bool:?}, io2sv: {=bool:?}, asv: {=bool:?} }}",
                self.pvde(),
                self.pvdls(),
                self.uvmen(),
                self.io2vmen(),
                self.avm1en(),
                self.avm2en(),
                self.usv(),
                self.io2sv(),
                self.asv()
            )
        }
    }
    #[doc = "PWR supply voltage monitoring status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Svmsr(pub u32);
    impl Svmsr {
        #[doc = "Regulator selection. 0: LDO selected 1: SMPS selected."]
        #[must_use]
        #[inline(always)]
        pub const fn regs(&self) -> super::vals::Regsel {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Regsel::from_bits(val as u8)
        }
        #[doc = "Regulator selection. 0: LDO selected 1: SMPS selected."]
        #[inline(always)]
        pub const fn set_regs(&mut self, val: super::vals::Regsel) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
        #[doc = "Programmable voltage detector output. 0: VDD is equal or above the PVD threshold selected by PVDLS\\[2:0\\]. 1: VDD is below the PVD threshold selected by PVDLS\\[2:0\\]."]
        #[must_use]
        #[inline(always)]
        pub const fn pvdo(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Programmable voltage detector output. 0: VDD is equal or above the PVD threshold selected by PVDLS\\[2:0\\]. 1: VDD is below the PVD threshold selected by PVDLS\\[2:0\\]."]
        #[inline(always)]
        pub const fn set_pvdo(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "VDDUSB ready. 0: VDDUSB is below the threshold of the VDDUSB voltage monitor. 1: VDDUSB is equal or above the threshold of the VDDUSB voltage monitor."]
        #[must_use]
        #[inline(always)]
        pub const fn vddusbrdy(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "VDDUSB ready. 0: VDDUSB is below the threshold of the VDDUSB voltage monitor. 1: VDDUSB is equal or above the threshold of the VDDUSB voltage monitor."]
        #[inline(always)]
        pub const fn set_vddusbrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "VDDIO2 ready. 0: VDDIO2 is below the threshold of the VDDIO2 voltage monitor. 1: VDDIO2 is equal or above the threshold of the VDDIO2 voltage monitor."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio2rdy(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO2 ready. 0: VDDIO2 is below the threshold of the VDDIO2 voltage monitor. 1: VDDIO2 is equal or above the threshold of the VDDIO2 voltage monitor."]
        #[inline(always)]
        pub const fn set_vddio2rdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "VDDA ready versus 1.6 V voltage monitor. 0: VDDA is below the threshold of the VDDA voltage monitor 1 (around 1.6V). 1: VDDA is equal or above the threshold of the VDDA voltage monitor 1 (around 1.6V)."]
        #[must_use]
        #[inline(always)]
        pub const fn vdda1rdy(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "VDDA ready versus 1.6 V voltage monitor. 0: VDDA is below the threshold of the VDDA voltage monitor 1 (around 1.6V). 1: VDDA is equal or above the threshold of the VDDA voltage monitor 1 (around 1.6V)."]
        #[inline(always)]
        pub const fn set_vdda1rdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "VDDA ready versus 1.8 V voltage monitor. 0: VDDA is below the threshold of the VDDA voltage monitor 2 (around 1.8V). 1: VDDA is equal or above the threshold of the VDDA voltage monitor 2 (around 1.8V)."]
        #[must_use]
        #[inline(always)]
        pub const fn vdda2rdy(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "VDDA ready versus 1.8 V voltage monitor. 0: VDDA is below the threshold of the VDDA voltage monitor 2 (around 1.8V). 1: VDDA is equal or above the threshold of the VDDA voltage monitor 2 (around 1.8V)."]
        #[inline(always)]
        pub const fn set_vdda2rdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
    }
    impl Default for Svmsr {
        #[inline(always)]
        fn default() -> Svmsr {
            Svmsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Svmsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Svmsr")
                .field("regs", &self.regs())
                .field("pvdo", &self.pvdo())
                .field("vddusbrdy", &self.vddusbrdy())
                .field("vddio2rdy", &self.vddio2rdy())
                .field("vdda1rdy", &self.vdda1rdy())
                .field("vdda2rdy", &self.vdda2rdy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Svmsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Svmsr {{ regs: {:?}, pvdo: {=bool:?}, vddusbrdy: {=bool:?}, vddio2rdy: {=bool:?}, vdda1rdy: {=bool:?}, vdda2rdy: {=bool:?} }}",
                self.regs(),
                self.pvdo(),
                self.vddusbrdy(),
                self.vddio2rdy(),
                self.vdda1rdy(),
                self.vdda2rdy()
            )
        }
    }
    #[doc = "PWR voltage scaling register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Vosr(pub u32);
    impl Vosr {
        #[doc = "This field is protected against non-secure access when SYSCLKSEC=1 in RCC_SECCFGR. It is protected against unprivileged access when SYSCLKSEC=1 in RCC_SECCFGR and SPRIV=1 in PRIVCFGR, or when SYSCLKSEC=0 and NSPRIV=1. 0: Voltage scaling range 1 disabled 1: Voltage scaling range 1 enabled Note: R1EN and R2EN must be at opposite value. Any attempt to write R1EN and R2EN to same value is ignored. Modifying R1EN and R2EN is possible only when current range is ready (R1RDY=R1EN and R2RDY=R2EN)."]
        #[must_use]
        #[inline(always)]
        pub const fn r1en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "This field is protected against non-secure access when SYSCLKSEC=1 in RCC_SECCFGR. It is protected against unprivileged access when SYSCLKSEC=1 in RCC_SECCFGR and SPRIV=1 in PRIVCFGR, or when SYSCLKSEC=0 and NSPRIV=1. 0: Voltage scaling range 1 disabled 1: Voltage scaling range 1 enabled Note: R1EN and R2EN must be at opposite value. Any attempt to write R1EN and R2EN to same value is ignored. Modifying R1EN and R2EN is possible only when current range is ready (R1RDY=R1EN and R2RDY=R2EN)."]
        #[inline(always)]
        pub const fn set_r1en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "This field is protected against non-secure access when SYSCLKSEC=1 in RCC_SECCFGR. It is protected against unprivileged access when SYSCLKSEC=1 in RCC_SECCFGR and SPRIV=1 in PRIVCFGR, or when SYSCLKSEC=0 and NSPRIV=1. 0: Voltage scaling range 2 disabled 1: Voltage scaling range 2 enabled Note: R1EN and R2EN must be at opposite value. Any attempt to write R1EN and R2EN to same value is ignored. Modifying R1EN and R2EN is possible only when current range is ready (R1RDY=R1EN and R2RDY=R2EN)."]
        #[must_use]
        #[inline(always)]
        pub const fn r2en(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "This field is protected against non-secure access when SYSCLKSEC=1 in RCC_SECCFGR. It is protected against unprivileged access when SYSCLKSEC=1 in RCC_SECCFGR and SPRIV=1 in PRIVCFGR, or when SYSCLKSEC=0 and NSPRIV=1. 0: Voltage scaling range 2 disabled 1: Voltage scaling range 2 enabled Note: R1EN and R2EN must be at opposite value. Any attempt to write R1EN and R2EN to same value is ignored. Modifying R1EN and R2EN is possible only when current range is ready (R1RDY=R1EN and R2RDY=R2EN)."]
        #[inline(always)]
        pub const fn set_r2en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "This bit is protected against non-secure access when SYSCLKSEC=1 in RCC_SECCFGR. It is protected against unprivileged access when SYSCLKSEC=1 in RCC_SECCFGR and SPRIV=1 in PRIVCFGR, or when SYSCLKSEC=0 and NSPRIV=1. This bit must be set in Range 1, and before increasing the system clock frequency above 24 MHz in Range 2. The booster clock must be configured before setting this bit, and must not be disabled as long as the booster is enabled. 0: Booster disabled 1: Booster enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn boosten(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is protected against non-secure access when SYSCLKSEC=1 in RCC_SECCFGR. It is protected against unprivileged access when SYSCLKSEC=1 in RCC_SECCFGR and SPRIV=1 in PRIVCFGR, or when SYSCLKSEC=0 and NSPRIV=1. This bit must be set in Range 1, and before increasing the system clock frequency above 24 MHz in Range 2. The booster clock must be configured before setting this bit, and must not be disabled as long as the booster is enabled. 0: Booster disabled 1: Booster enabled."]
        #[inline(always)]
        pub const fn set_boosten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Ready bit for VCORE voltage range 1 selection. 0: Range 1 not ready: voltage level less than VOS range 1 level 1: Range 1 ready: voltage level greater or equal VOS range 1 level Note: R1RDY and R2RDY cannot be set at the same time."]
        #[must_use]
        #[inline(always)]
        pub const fn r1rdy(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Ready bit for VCORE voltage range 1 selection. 0: Range 1 not ready: voltage level less than VOS range 1 level 1: Range 1 ready: voltage level greater or equal VOS range 1 level Note: R1RDY and R2RDY cannot be set at the same time."]
        #[inline(always)]
        pub const fn set_r1rdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Ready bit for VCORE voltage range 2 selection. 0: Range 2 not ready: voltage level less than VOS range 2 level 1: Range 2 ready: voltage level greater or equal VOS range 2 level Note: R1RDY and R2RDY cannot be set at the same time."]
        #[must_use]
        #[inline(always)]
        pub const fn r2rdy(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Ready bit for VCORE voltage range 2 selection. 0: Range 2 not ready: voltage level less than VOS range 2 level 1: Range 2 ready: voltage level greater or equal VOS range 2 level Note: R1RDY and R2RDY cannot be set at the same time."]
        #[inline(always)]
        pub const fn set_r2rdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "This bit is set to 1 by hardware when the power booster startup time is reached. The system clock frequency can be switched higher than 24 MHz only after this bit is set. Disabling the booster clock when the booster is ready is forbidden. 0: Power booster not ready 1: Power booster ready."]
        #[must_use]
        #[inline(always)]
        pub const fn boostrdy(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "This bit is set to 1 by hardware when the power booster startup time is reached. The system clock frequency can be switched higher than 24 MHz only after this bit is set. Disabling the booster clock when the booster is ready is forbidden. 0: Power booster not ready 1: Power booster ready."]
        #[inline(always)]
        pub const fn set_boostrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
    }
    impl Default for Vosr {
        #[inline(always)]
        fn default() -> Vosr {
            Vosr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Vosr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Vosr")
                .field("r1en", &self.r1en())
                .field("r2en", &self.r2en())
                .field("boosten", &self.boosten())
                .field("r1rdy", &self.r1rdy())
                .field("r2rdy", &self.r2rdy())
                .field("boostrdy", &self.boostrdy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Vosr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Vosr {{ r1en: {=bool:?}, r2en: {=bool:?}, boosten: {=bool:?}, r1rdy: {=bool:?}, r2rdy: {=bool:?}, boostrdy: {=bool:?} }}",
                self.r1en(),
                self.r2en(),
                self.boosten(),
                self.r1rdy(),
                self.r2rdy(),
                self.boostrdy()
            )
        }
    }
    #[doc = "PWR wakeup control register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wucr1(pub u32);
    impl Wucr1 {
        #[doc = "Wake-up line WKUPx enable. 0: disabled 1: enabled. WKUP10 only on STM32U356/366."]
        #[must_use]
        #[inline(always)]
        pub const fn wupen(&self, n: usize) -> bool {
            assert!(n < 10usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Wake-up line WKUPx enable. 0: disabled 1: enabled. WKUP10 only on STM32U356/366."]
        #[inline(always)]
        pub const fn set_wupen(&mut self, n: usize, val: bool) {
            assert!(n < 10usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Wucr1 {
        #[inline(always)]
        fn default() -> Wucr1 {
            Wucr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wucr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wucr1")
                .field("wupen[0]", &self.wupen(0usize))
                .field("wupen[1]", &self.wupen(1usize))
                .field("wupen[2]", &self.wupen(2usize))
                .field("wupen[3]", &self.wupen(3usize))
                .field("wupen[4]", &self.wupen(4usize))
                .field("wupen[5]", &self.wupen(5usize))
                .field("wupen[6]", &self.wupen(6usize))
                .field("wupen[7]", &self.wupen(7usize))
                .field("wupen[8]", &self.wupen(8usize))
                .field("wupen[9]", &self.wupen(9usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wucr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wucr1 {{ wupen[0]: {=bool:?}, wupen[1]: {=bool:?}, wupen[2]: {=bool:?}, wupen[3]: {=bool:?}, wupen[4]: {=bool:?}, wupen[5]: {=bool:?}, wupen[6]: {=bool:?}, wupen[7]: {=bool:?}, wupen[8]: {=bool:?}, wupen[9]: {=bool:?} }}",
                self.wupen(0usize),
                self.wupen(1usize),
                self.wupen(2usize),
                self.wupen(3usize),
                self.wupen(4usize),
                self.wupen(5usize),
                self.wupen(6usize),
                self.wupen(7usize),
                self.wupen(8usize),
                self.wupen(9usize)
            )
        }
    }
    #[doc = "PWR wakeup control register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wucr2(pub u32);
    impl Wucr2 {
        #[doc = "Wake-up pin WKUPx polarity. Must be configured when WUPENx = 0. Index 8 (WKUP9) is reserved; WKUP10 only on STM32U356/366."]
        #[must_use]
        #[inline(always)]
        pub const fn wupp(&self, n: usize) -> super::vals::Wupp {
            assert!(n < 10usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Wupp::from_bits(val as u8)
        }
        #[doc = "Wake-up pin WKUPx polarity. Must be configured when WUPENx = 0. Index 8 (WKUP9) is reserved; WKUP10 only on STM32U356/366."]
        #[inline(always)]
        pub const fn set_wupp(&mut self, n: usize, val: super::vals::Wupp) {
            assert!(n < 10usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
    }
    impl Default for Wucr2 {
        #[inline(always)]
        fn default() -> Wucr2 {
            Wucr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wucr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wucr2")
                .field("wupp[0]", &self.wupp(0usize))
                .field("wupp[1]", &self.wupp(1usize))
                .field("wupp[2]", &self.wupp(2usize))
                .field("wupp[3]", &self.wupp(3usize))
                .field("wupp[4]", &self.wupp(4usize))
                .field("wupp[5]", &self.wupp(5usize))
                .field("wupp[6]", &self.wupp(6usize))
                .field("wupp[7]", &self.wupp(7usize))
                .field("wupp[8]", &self.wupp(8usize))
                .field("wupp[9]", &self.wupp(9usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wucr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wucr2 {{ wupp[0]: {:?}, wupp[1]: {:?}, wupp[2]: {:?}, wupp[3]: {:?}, wupp[4]: {:?}, wupp[5]: {:?}, wupp[6]: {:?}, wupp[7]: {:?}, wupp[8]: {:?}, wupp[9]: {:?} }}",
                self.wupp(0usize),
                self.wupp(1usize),
                self.wupp(2usize),
                self.wupp(3usize),
                self.wupp(4usize),
                self.wupp(5usize),
                self.wupp(6usize),
                self.wupp(7usize),
                self.wupp(8usize),
                self.wupp(9usize)
            )
        }
    }
    #[doc = "PWR wakeup control register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wucr3(pub u32);
    impl Wucr3 {
        #[doc = "This field must be configured when WUPEN1 = 0. 00: WKUP1_0 01: WKUP1_1 10: WKUP1_2 11: WKUP1_3."]
        #[must_use]
        #[inline(always)]
        pub const fn wusel1(&self) -> super::vals::Wusel {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Wusel::from_bits(val as u8)
        }
        #[doc = "This field must be configured when WUPEN1 = 0. 00: WKUP1_0 01: WKUP1_1 10: WKUP1_2 11: WKUP1_3."]
        #[inline(always)]
        pub const fn set_wusel1(&mut self, val: super::vals::Wusel) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "This field must be configured when WUPEN2 = 0. 00: WKUP2_0 01: WKUP2_1 10: WKUP2_2 11: WKUP2_3."]
        #[must_use]
        #[inline(always)]
        pub const fn wusel2(&self) -> super::vals::Wusel {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::Wusel::from_bits(val as u8)
        }
        #[doc = "This field must be configured when WUPEN2 = 0. 00: WKUP2_0 01: WKUP2_1 10: WKUP2_2 11: WKUP2_3."]
        #[inline(always)]
        pub const fn set_wusel2(&mut self, val: super::vals::Wusel) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "This field must be configured when WUPEN3 = 0. 00: WKUP3_0 01: WKUP3_1 10: WKUP3_2 11: WKUP3_3."]
        #[must_use]
        #[inline(always)]
        pub const fn wusel3(&self) -> super::vals::Wusel {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Wusel::from_bits(val as u8)
        }
        #[doc = "This field must be configured when WUPEN3 = 0. 00: WKUP3_0 01: WKUP3_1 10: WKUP3_2 11: WKUP3_3."]
        #[inline(always)]
        pub const fn set_wusel3(&mut self, val: super::vals::Wusel) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "This field must be configured when WUPEN4 = 0. 00: WKUP4_0 01: WKUP4_1 10: WKUP4_2 11: WKUP4_3."]
        #[must_use]
        #[inline(always)]
        pub const fn wusel4(&self) -> super::vals::Wusel {
            let val = (self.0 >> 6usize) & 0x03;
            super::vals::Wusel::from_bits(val as u8)
        }
        #[doc = "This field must be configured when WUPEN4 = 0. 00: WKUP4_0 01: WKUP4_1 10: WKUP4_2 11: WKUP4_3."]
        #[inline(always)]
        pub const fn set_wusel4(&mut self, val: super::vals::Wusel) {
            self.0 = (self.0 & !(0x03 << 6usize)) | (((val.to_bits() as u32) & 0x03) << 6usize);
        }
        #[doc = "This field must be configured when WUPEN5 = 0. 00: WKUP5_0 01: WKUP5_1 10: WKUP5_2 11: WKUP5_3."]
        #[must_use]
        #[inline(always)]
        pub const fn wusel5(&self) -> super::vals::Wusel {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Wusel::from_bits(val as u8)
        }
        #[doc = "This field must be configured when WUPEN5 = 0. 00: WKUP5_0 01: WKUP5_1 10: WKUP5_2 11: WKUP5_3."]
        #[inline(always)]
        pub const fn set_wusel5(&mut self, val: super::vals::Wusel) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "This field must be configured when WUPEN6 = 0. 00: WKUP6_0 01: WKUP6_1 10: WKUP6_2 11: WKUP6_3."]
        #[must_use]
        #[inline(always)]
        pub const fn wusel6(&self) -> super::vals::Wusel {
            let val = (self.0 >> 10usize) & 0x03;
            super::vals::Wusel::from_bits(val as u8)
        }
        #[doc = "This field must be configured when WUPEN6 = 0. 00: WKUP6_0 01: WKUP6_1 10: WKUP6_2 11: WKUP6_3."]
        #[inline(always)]
        pub const fn set_wusel6(&mut self, val: super::vals::Wusel) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val.to_bits() as u32) & 0x03) << 10usize);
        }
        #[doc = "This field must be configured when WUPEN7 = 0. 00: WKUP7_0 01: WKUP7_1 10: WKUP7_2 11: WKUP7_3."]
        #[must_use]
        #[inline(always)]
        pub const fn wusel7(&self) -> super::vals::Wusel {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Wusel::from_bits(val as u8)
        }
        #[doc = "This field must be configured when WUPEN7 = 0. 00: WKUP7_0 01: WKUP7_1 10: WKUP7_2 11: WKUP7_3."]
        #[inline(always)]
        pub const fn set_wusel7(&mut self, val: super::vals::Wusel) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
        #[doc = "This field must be configured when WUPEN8 = 0. 00: WKUP8_0 01: WKUP8_1 10: WKUP8_2 11: WKUP8_3."]
        #[must_use]
        #[inline(always)]
        pub const fn wusel8(&self) -> super::vals::Wusel {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Wusel::from_bits(val as u8)
        }
        #[doc = "This field must be configured when WUPEN8 = 0. 00: WKUP8_0 01: WKUP8_1 10: WKUP8_2 11: WKUP8_3."]
        #[inline(always)]
        pub const fn set_wusel8(&mut self, val: super::vals::Wusel) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
        }
    }
    impl Default for Wucr3 {
        #[inline(always)]
        fn default() -> Wucr3 {
            Wucr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wucr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wucr3")
                .field("wusel1", &self.wusel1())
                .field("wusel2", &self.wusel2())
                .field("wusel3", &self.wusel3())
                .field("wusel4", &self.wusel4())
                .field("wusel5", &self.wusel5())
                .field("wusel6", &self.wusel6())
                .field("wusel7", &self.wusel7())
                .field("wusel8", &self.wusel8())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wucr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wucr3 {{ wusel1: {:?}, wusel2: {:?}, wusel3: {:?}, wusel4: {:?}, wusel5: {:?}, wusel6: {:?}, wusel7: {:?}, wusel8: {:?} }}",
                self.wusel1(),
                self.wusel2(),
                self.wusel3(),
                self.wusel4(),
                self.wusel5(),
                self.wusel6(),
                self.wusel7(),
                self.wusel8()
            )
        }
    }
    #[doc = "PWR wakeup status clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wuscr(pub u32);
    impl Wuscr {
        #[doc = "Wake-up flag x clear. Writing 1 clears WUFx in PWR_WUSR."]
        #[must_use]
        #[inline(always)]
        pub const fn cwuf(&self, n: usize) -> bool {
            assert!(n < 10usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Wake-up flag x clear. Writing 1 clears WUFx in PWR_WUSR."]
        #[inline(always)]
        pub const fn set_cwuf(&mut self, n: usize, val: bool) {
            assert!(n < 10usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Wuscr {
        #[inline(always)]
        fn default() -> Wuscr {
            Wuscr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wuscr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wuscr")
                .field("cwuf[0]", &self.cwuf(0usize))
                .field("cwuf[1]", &self.cwuf(1usize))
                .field("cwuf[2]", &self.cwuf(2usize))
                .field("cwuf[3]", &self.cwuf(3usize))
                .field("cwuf[4]", &self.cwuf(4usize))
                .field("cwuf[5]", &self.cwuf(5usize))
                .field("cwuf[6]", &self.cwuf(6usize))
                .field("cwuf[7]", &self.cwuf(7usize))
                .field("cwuf[8]", &self.cwuf(8usize))
                .field("cwuf[9]", &self.cwuf(9usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wuscr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wuscr {{ cwuf[0]: {=bool:?}, cwuf[1]: {=bool:?}, cwuf[2]: {=bool:?}, cwuf[3]: {=bool:?}, cwuf[4]: {=bool:?}, cwuf[5]: {=bool:?}, cwuf[6]: {=bool:?}, cwuf[7]: {=bool:?}, cwuf[8]: {=bool:?}, cwuf[9]: {=bool:?} }}",
                self.cwuf(0usize),
                self.cwuf(1usize),
                self.cwuf(2usize),
                self.cwuf(3usize),
                self.cwuf(4usize),
                self.cwuf(5usize),
                self.cwuf(6usize),
                self.cwuf(7usize),
                self.cwuf(8usize),
                self.cwuf(9usize)
            )
        }
    }
    #[doc = "PWR wakeup status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wusr(pub u32);
    impl Wusr {
        #[doc = "Wake-up flag x. Set when a wake-up event is detected on WKUPx; cleared by writing 1 in CWUFx."]
        #[must_use]
        #[inline(always)]
        pub const fn wuf(&self, n: usize) -> bool {
            assert!(n < 10usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Wake-up flag x. Set when a wake-up event is detected on WKUPx; cleared by writing 1 in CWUFx."]
        #[inline(always)]
        pub const fn set_wuf(&mut self, n: usize, val: bool) {
            assert!(n < 10usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Wusr {
        #[inline(always)]
        fn default() -> Wusr {
            Wusr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wusr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wusr")
                .field("wuf[0]", &self.wuf(0usize))
                .field("wuf[1]", &self.wuf(1usize))
                .field("wuf[2]", &self.wuf(2usize))
                .field("wuf[3]", &self.wuf(3usize))
                .field("wuf[4]", &self.wuf(4usize))
                .field("wuf[5]", &self.wuf(5usize))
                .field("wuf[6]", &self.wuf(6usize))
                .field("wuf[7]", &self.wuf(7usize))
                .field("wuf[8]", &self.wuf(8usize))
                .field("wuf[9]", &self.wuf(9usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wusr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wusr {{ wuf[0]: {=bool:?}, wuf[1]: {=bool:?}, wuf[2]: {=bool:?}, wuf[3]: {=bool:?}, wuf[4]: {=bool:?}, wuf[5]: {=bool:?}, wuf[6]: {=bool:?}, wuf[7]: {=bool:?}, wuf[8]: {=bool:?}, wuf[9]: {=bool:?} }}",
                self.wuf(0usize),
                self.wuf(1usize),
                self.wuf(2usize),
                self.wuf(3usize),
                self.wuf(4usize),
                self.wuf(5usize),
                self.wuf(6usize),
                self.wuf(7usize),
                self.wuf(8usize),
                self.wuf(9usize)
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Flashfwu {
        #[doc = "Flash memory enters low-power mode in Stop 0 and Stop 1 modes (lower-power consumption)."]
        LowPower = 0x0,
        #[doc = "Flash memory remains in normal mode in Stop 0 and Stop 1 modes (faster wakeup time)."]
        Normal = 0x01,
    }
    impl Flashfwu {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Flashfwu {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Flashfwu {
        #[inline(always)]
        fn from(val: u8) -> Flashfwu {
            Flashfwu::from_bits(val)
        }
    }
    impl From<Flashfwu> for u8 {
        #[inline(always)]
        fn from(val: Flashfwu) -> u8 {
            Flashfwu::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lpms {
        #[doc = "Stop 0 mode."]
        Stop0 = 0x0,
        #[doc = "Stop 1 mode."]
        Stop1 = 0x01,
        #[doc = "Stop 2 mode."]
        Stop2 = 0x02,
        #[doc = "Stop 3 mode."]
        Stop3 = 0x03,
        #[doc = "Standby mode"]
        Standby = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "Shutdown mode"]
        Shutdown = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Lpms {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lpms {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lpms {
        #[inline(always)]
        fn from(val: u8) -> Lpms {
            Lpms::from_bits(val)
        }
    }
    impl From<Lpms> for u8 {
        #[inline(always)]
        fn from(val: Lpms) -> u8 {
            Lpms::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pds {
        #[doc = "Contents retained in Stop modes."]
        Retained = 0x0,
        #[doc = "Content lost in Stop modes."]
        Lost = 0x01,
    }
    impl Pds {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pds {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pds {
        #[inline(always)]
        fn from(val: u8) -> Pds {
            Pds::from_bits(val)
        }
    }
    impl From<Pds> for u8 {
        #[inline(always)]
        fn from(val: Pds) -> u8 {
            Pds::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pvdls {
        #[doc = "VPVD0 around 2.0V."]
        V2_0 = 0x0,
        #[doc = "VPVD1 around 2.2V."]
        V2_2 = 0x01,
        #[doc = "VPVD2 around 2.4V."]
        V2_4 = 0x02,
        #[doc = "VPVD3 around 2.5V."]
        V2_5 = 0x03,
        #[doc = "VPVD4 around 2.6V."]
        V2_6 = 0x04,
        #[doc = "VPVD5 around 2.8V."]
        V2_8 = 0x05,
        #[doc = "VPVD6 around 2.9V."]
        V2_9 = 0x06,
        #[doc = "External input analog voltage PVD_IN (compared internally to VREFINT)."]
        External = 0x07,
    }
    impl Pvdls {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pvdls {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pvdls {
        #[inline(always)]
        fn from(val: u8) -> Pvdls {
            Pvdls::from_bits(val)
        }
    }
    impl From<Pvdls> for u8 {
        #[inline(always)]
        fn from(val: Pvdls) -> u8 {
            Pvdls::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Regsel {
        #[doc = "LDO selected."]
        Ldo = 0x0,
        #[doc = "SMPS selected."]
        Smps = 0x01,
    }
    impl Regsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Regsel {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Regsel {
        #[inline(always)]
        fn from(val: u8) -> Regsel {
            Regsel::from_bits(val)
        }
    }
    impl From<Regsel> for u8 {
        #[inline(always)]
        fn from(val: Regsel) -> u8 {
            Regsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Sramfwu {
        #[doc = "SRAMs enters low-power mode in Stop 0 and Stop 1 modes (source biasing for lower-power consumption)."]
        LowPower = 0x0,
        #[doc = "SRAMs remains in normal mode in Stop 0 and Stop 1 modes (higher consumption but no SRAM wakeup time)."]
        Normal = 0x01,
    }
    impl Sramfwu {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Sramfwu {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Sramfwu {
        #[inline(always)]
        fn from(val: u8) -> Sramfwu {
            Sramfwu::from_bits(val)
        }
    }
    impl From<Sramfwu> for u8 {
        #[inline(always)]
        fn from(val: Sramfwu) -> u8 {
            Sramfwu::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Srampd {
        #[doc = "SRAM1 powered on."]
        PoweredOn = 0x0,
        #[doc = "SRAM1 powered off."]
        PoweredOff = 0x01,
    }
    impl Srampd {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Srampd {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Srampd {
        #[inline(always)]
        fn from(val: u8) -> Srampd {
            Srampd::from_bits(val)
        }
    }
    impl From<Srampd> for u8 {
        #[inline(always)]
        fn from(val: Srampd) -> u8 {
            Srampd::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Vbrs {
        #[doc = "Charge VBAT through a 5 k ohm resistor."]
        R5kOhm = 0x0,
        #[doc = "Charge VBAT through a 1.5 k ohm resistor."]
        R1_5kOhm = 0x01,
    }
    impl Vbrs {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Vbrs {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Vbrs {
        #[inline(always)]
        fn from(val: u8) -> Vbrs {
            Vbrs::from_bits(val)
        }
    }
    impl From<Vbrs> for u8 {
        #[inline(always)]
        fn from(val: Vbrs) -> u8 {
            Vbrs::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Wupp {
        #[doc = "Detection on high level (rising edge)."]
        High = 0x0,
        #[doc = "Detection on low level (falling edge)."]
        Low = 0x01,
    }
    impl Wupp {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Wupp {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Wupp {
        #[inline(always)]
        fn from(val: u8) -> Wupp {
            Wupp::from_bits(val)
        }
    }
    impl From<Wupp> for u8 {
        #[inline(always)]
        fn from(val: Wupp) -> u8 {
            Wupp::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Wusel {
        #[doc = "WKUPx_0."]
        WkuPx0 = 0x0,
        #[doc = "WKUPx_1."]
        WkuPx1 = 0x01,
        #[doc = "WKUPx_2."]
        WkuPx2 = 0x02,
        #[doc = "WKUPx_3."]
        WkuPx3 = 0x03,
    }
    impl Wusel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Wusel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Wusel {
        #[inline(always)]
        fn from(val: u8) -> Wusel {
            Wusel::from_bits(val)
        }
    }
    impl From<Wusel> for u8 {
        #[inline(always)]
        fn from(val: Wusel) -> u8 {
            Wusel::to_bits(val)
        }
    }
}
