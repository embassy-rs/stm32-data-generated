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
    #[doc = "peripheral mode configuration register"]
    #[inline(always)]
    pub const fn pmcr(self) -> crate::common::Reg<regs::Pmcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "external interrupt configuration register"]
    #[inline(always)]
    pub const fn exticr(self, n: usize) -> crate::common::Reg<regs::Exticr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize + n * 4usize) as _) }
    }
    #[doc = "SYSCFG timer break lockup register"]
    #[inline(always)]
    pub const fn cfgr(self) -> crate::common::Reg<regs::Cfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "compensation cell control/status register"]
    #[inline(always)]
    pub const fn cccsr(self) -> crate::common::Reg<regs::Cccsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "SYSCFG compensation cell value register"]
    #[inline(always)]
    pub const fn ccvr(self) -> crate::common::Reg<regs::Ccvr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "SYSCFG compensation cell code register"]
    #[inline(always)]
    pub const fn cccr(self) -> crate::common::Reg<regs::Cccr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "SYSCFG ADC2 internal input alternate connection register (only on STM32H72x/H73x)"]
    #[inline(always)]
    pub const fn adc2alt(self) -> crate::common::Reg<regs::Adc2alt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "SYSCFG package register (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn pkgr(self) -> crate::common::Reg<regs::Pkgr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0124usize) as _) }
    }
    #[doc = "SYSCFG user register 0 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur0(self) -> crate::common::Reg<regs::Ur0, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0300usize) as _) }
    }
    #[doc = "SYSCFG user register 2 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur2(self) -> crate::common::Reg<regs::Ur2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0308usize) as _) }
    }
    #[doc = "SYSCFG user register 3 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur3(self) -> crate::common::Reg<regs::Ur3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x030cusize) as _) }
    }
    #[doc = "SYSCFG user register 4 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur4(self) -> crate::common::Reg<regs::Ur4, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0310usize) as _) }
    }
    #[doc = "SYSCFG user register 5 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur5(self) -> crate::common::Reg<regs::Ur5, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0314usize) as _) }
    }
    #[doc = "SYSCFG user register 6 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur6(self) -> crate::common::Reg<regs::Ur6, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0318usize) as _) }
    }
    #[doc = "SYSCFG user register 7 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur7(self) -> crate::common::Reg<regs::Ur7, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x031cusize) as _) }
    }
    #[doc = "SYSCFG user register 11 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur11(self) -> crate::common::Reg<regs::Ur11, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x032cusize) as _) }
    }
    #[doc = "SYSCFG user register 12 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur12(self) -> crate::common::Reg<regs::Ur12, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0330usize) as _) }
    }
    #[doc = "SYSCFG user register 13 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur13(self) -> crate::common::Reg<regs::Ur13, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0334usize) as _) }
    }
    #[doc = "SYSCFG user register 14 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur14(self) -> crate::common::Reg<regs::Ur14, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0338usize) as _) }
    }
    #[doc = "SYSCFG user register 15 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur15(self) -> crate::common::Reg<regs::Ur15, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x033cusize) as _) }
    }
    #[doc = "SYSCFG user register 16 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur16(self) -> crate::common::Reg<regs::Ur16, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0340usize) as _) }
    }
    #[doc = "SYSCFG user register 17 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur17(self) -> crate::common::Reg<regs::Ur17, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0344usize) as _) }
    }
    #[doc = "SYSCFG user register 18 (not on STM32H7A3/B3/B0)"]
    #[inline(always)]
    pub const fn ur18(self) -> crate::common::Reg<regs::Ur18, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0348usize) as _) }
    }
}
pub mod regs {
    #[doc = "SYSCFG ADC2 internal input alternate connection register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Adc2alt(pub u32);
    impl Adc2alt {
        #[doc = "ADC2 VINP\\[16\\]
alternate connection. 0: dac1_out1 connected to ADC2 VINP\\[16\\]. 1: VBAT/4 connected to ADC2 VINP\\[16\\]."]
        #[must_use]
        #[inline(always)]
        pub const fn adc2_rout0(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "ADC2 VINP\\[16\\]
alternate connection. 0: dac1_out1 connected to ADC2 VINP\\[16\\]. 1: VBAT/4 connected to ADC2 VINP\\[16\\]."]
        #[inline(always)]
        pub const fn set_adc2_rout0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "ADC2 VINP\\[17\\]
alternate connection. 0: dac1_out2 connected to ADC2 VINP\\[17\\]. 1: VREFINT connected to ADC2 VINP\\[17\\]."]
        #[must_use]
        #[inline(always)]
        pub const fn adc2_rout1(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "ADC2 VINP\\[17\\]
alternate connection. 0: dac1_out2 connected to ADC2 VINP\\[17\\]. 1: VREFINT connected to ADC2 VINP\\[17\\]."]
        #[inline(always)]
        pub const fn set_adc2_rout1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Adc2alt {
        #[inline(always)]
        fn default() -> Adc2alt {
            Adc2alt(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Adc2alt {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Adc2alt")
                .field("adc2_rout0", &self.adc2_rout0())
                .field("adc2_rout1", &self.adc2_rout1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Adc2alt {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Adc2alt {{ adc2_rout0: {=bool:?}, adc2_rout1: {=bool:?} }}",
                self.adc2_rout0(),
                self.adc2_rout1()
            )
        }
    }
    #[doc = "SYSCFG compensation cell code register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cccr(pub u32);
    impl Cccr {
        #[doc = "NMOS compensation code"]
        #[must_use]
        #[inline(always)]
        pub const fn ncc(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "NMOS compensation code"]
        #[inline(always)]
        pub const fn set_ncc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "PMOS compensation code"]
        #[must_use]
        #[inline(always)]
        pub const fn pcc(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "PMOS compensation code"]
        #[inline(always)]
        pub const fn set_pcc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "NMOS compensation code for the VDDMMC power rail (only on STM32H7A3/B3/B0)"]
        #[must_use]
        #[inline(always)]
        pub const fn ncc_mmc(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "NMOS compensation code for the VDDMMC power rail (only on STM32H7A3/B3/B0)"]
        #[inline(always)]
        pub const fn set_ncc_mmc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "PMOS compensation code for the VDDMMC power rail (only on STM32H7A3/B3/B0)"]
        #[must_use]
        #[inline(always)]
        pub const fn pcc_mmc(&self) -> u8 {
            let val = (self.0 >> 12usize) & 0x0f;
            val as u8
        }
        #[doc = "PMOS compensation code for the VDDMMC power rail (only on STM32H7A3/B3/B0)"]
        #[inline(always)]
        pub const fn set_pcc_mmc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 12usize)) | (((val as u32) & 0x0f) << 12usize);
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
                .field("ncc", &self.ncc())
                .field("pcc", &self.pcc())
                .field("ncc_mmc", &self.ncc_mmc())
                .field("pcc_mmc", &self.pcc_mmc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cccr {{ ncc: {=u8:?}, pcc: {=u8:?}, ncc_mmc: {=u8:?}, pcc_mmc: {=u8:?} }}",
                self.ncc(),
                self.pcc(),
                self.ncc_mmc(),
                self.pcc_mmc()
            )
        }
    }
    #[doc = "compensation cell control/status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cccsr(pub u32);
    impl Cccsr {
        #[doc = "enable"]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "enable"]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Code selection"]
        #[must_use]
        #[inline(always)]
        pub const fn cs(&self) -> super::vals::Cs {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Cs::from_bits(val as u8)
        }
        #[doc = "Code selection"]
        #[inline(always)]
        pub const fn set_cs(&mut self, val: super::vals::Cs) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
        #[doc = "Code selection for the VDDMMC power rail (only on STM32H7A3/B3/B0)"]
        #[must_use]
        #[inline(always)]
        pub const fn cs_mmc(&self) -> super::vals::Cs {
            let val = (self.0 >> 3usize) & 0x01;
            super::vals::Cs::from_bits(val as u8)
        }
        #[doc = "Code selection for the VDDMMC power rail (only on STM32H7A3/B3/B0)"]
        #[inline(always)]
        pub const fn set_cs_mmc(&mut self, val: super::vals::Cs) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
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
        #[doc = "High-speed at low-voltage. Only HSLV\\[0\\]
exists on STM32H72x/H73x. On STM32H7A3/B3/B0, HSLV\\[0..3\\]
control different I/O groups (HSLV\\[3\\]
is the VDDMMC rail)."]
        #[must_use]
        #[inline(always)]
        pub const fn hslv(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "High-speed at low-voltage. Only HSLV\\[0\\]
exists on STM32H72x/H73x. On STM32H7A3/B3/B0, HSLV\\[0..3\\]
control different I/O groups (HSLV\\[3\\]
is the VDDMMC rail)."]
        #[inline(always)]
        pub const fn set_hslv(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Cccsr {
        #[inline(always)]
        fn default() -> Cccsr {
            Cccsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cccsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cccsr")
                .field("en", &self.en())
                .field("cs", &self.cs())
                .field("cs_mmc", &self.cs_mmc())
                .field("ready", &self.ready())
                .field("hslv[0]", &self.hslv(0usize))
                .field("hslv[1]", &self.hslv(1usize))
                .field("hslv[2]", &self.hslv(2usize))
                .field("hslv[3]", &self.hslv(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cccsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cccsr {{ en: {=bool:?}, cs: {:?}, cs_mmc: {:?}, ready: {=bool:?}, hslv[0]: {=bool:?}, hslv[1]: {=bool:?}, hslv[2]: {=bool:?}, hslv[3]: {=bool:?} }}",
                self.en(),
                self.cs(),
                self.cs_mmc(),
                self.ready(),
                self.hslv(0usize),
                self.hslv(1usize),
                self.hslv(2usize),
                self.hslv(3usize)
            )
        }
    }
    #[doc = "SYSCFG compensation cell value register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ccvr(pub u32);
    impl Ccvr {
        #[doc = "NMOS compensation value"]
        #[must_use]
        #[inline(always)]
        pub const fn ncv(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "NMOS compensation value"]
        #[inline(always)]
        pub const fn set_ncv(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "PMOS compensation value"]
        #[must_use]
        #[inline(always)]
        pub const fn pcv(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "PMOS compensation value"]
        #[inline(always)]
        pub const fn set_pcv(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
    }
    impl Default for Ccvr {
        #[inline(always)]
        fn default() -> Ccvr {
            Ccvr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ccvr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ccvr")
                .field("ncv", &self.ncv())
                .field("pcv", &self.pcv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ccvr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ccvr {{ ncv: {=u8:?}, pcv: {=u8:?} }}", self.ncv(), self.pcv())
        }
    }
    #[doc = "SYSCFG timer break lockup register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfgr(pub u32);
    impl Cfgr {
        #[doc = "PVD lock enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn pvdl(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "PVD lock enable bit"]
        #[inline(always)]
        pub const fn set_pvdl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Flash double ECC error lock bit"]
        #[must_use]
        #[inline(always)]
        pub const fn flashl(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Flash double ECC error lock bit"]
        #[inline(always)]
        pub const fn set_flashl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Cortex-M7 LOCKUP (HardFault) output enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn cm7l(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Cortex-M7 LOCKUP (HardFault) output enable bit"]
        #[inline(always)]
        pub const fn set_cm7l(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "D3 backup SRAM ECC double error lock bit (not on STM32H7A3/B3/B0)"]
        #[must_use]
        #[inline(always)]
        pub const fn bkraml(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "D3 backup SRAM ECC double error lock bit (not on STM32H7A3/B3/B0)"]
        #[inline(always)]
        pub const fn set_bkraml(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "D3 SRAM4 ECC double error lock bit (not on STM32H7A3/B3/B0)"]
        #[must_use]
        #[inline(always)]
        pub const fn sram4l(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "D3 SRAM4 ECC double error lock bit (not on STM32H7A3/B3/B0)"]
        #[inline(always)]
        pub const fn set_sram4l(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "D2 SRAM2 ECC double error lock bit (not on STM32H7A3/B3/B0)"]
        #[must_use]
        #[inline(always)]
        pub const fn sram2l(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "D2 SRAM2 ECC double error lock bit (not on STM32H7A3/B3/B0)"]
        #[inline(always)]
        pub const fn set_sram2l(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "D2 SRAM1 ECC double error lock bit (not on STM32H7A3/B3/B0)"]
        #[must_use]
        #[inline(always)]
        pub const fn sram1l(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "D2 SRAM1 ECC double error lock bit (not on STM32H7A3/B3/B0)"]
        #[inline(always)]
        pub const fn set_sram1l(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "DTCM double ECC error lock bit"]
        #[must_use]
        #[inline(always)]
        pub const fn dtcml(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "DTCM double ECC error lock bit"]
        #[inline(always)]
        pub const fn set_dtcml(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "ITCM double ECC error lock bit"]
        #[must_use]
        #[inline(always)]
        pub const fn itcml(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "ITCM double ECC error lock bit"]
        #[inline(always)]
        pub const fn set_itcml(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "D1 AXI-SRAM double ECC error lock bit (not on STM32H7A3/B3/B0)"]
        #[must_use]
        #[inline(always)]
        pub const fn axisraml(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "D1 AXI-SRAM double ECC error lock bit (not on STM32H7A3/B3/B0)"]
        #[inline(always)]
        pub const fn set_axisraml(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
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
                .field("pvdl", &self.pvdl())
                .field("flashl", &self.flashl())
                .field("cm7l", &self.cm7l())
                .field("bkraml", &self.bkraml())
                .field("sram4l", &self.sram4l())
                .field("sram2l", &self.sram2l())
                .field("sram1l", &self.sram1l())
                .field("dtcml", &self.dtcml())
                .field("itcml", &self.itcml())
                .field("axisraml", &self.axisraml())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfgr {{ pvdl: {=bool:?}, flashl: {=bool:?}, cm7l: {=bool:?}, bkraml: {=bool:?}, sram4l: {=bool:?}, sram2l: {=bool:?}, sram1l: {=bool:?}, dtcml: {=bool:?}, itcml: {=bool:?}, axisraml: {=bool:?} }}",
                self.pvdl(),
                self.flashl(),
                self.cm7l(),
                self.bkraml(),
                self.sram4l(),
                self.sram2l(),
                self.sram1l(),
                self.dtcml(),
                self.itcml(),
                self.axisraml()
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
    #[doc = "SYSCFG package register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pkgr(pub u32);
    impl Pkgr {
        #[doc = "Package"]
        #[must_use]
        #[inline(always)]
        pub const fn pkg(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Package"]
        #[inline(always)]
        pub const fn set_pkg(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
    }
    impl Default for Pkgr {
        #[inline(always)]
        fn default() -> Pkgr {
            Pkgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pkgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pkgr").field("pkg", &self.pkg()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pkgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Pkgr {{ pkg: {=u8:?} }}", self.pkg())
        }
    }
    #[doc = "peripheral mode configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pmcr(pub u32);
    impl Pmcr {
        #[doc = "I2C1 Fm+"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1_fmp(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "I2C1 Fm+"]
        #[inline(always)]
        pub const fn set_i2c1_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "I2C2 Fm+"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c2_fmp(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "I2C2 Fm+"]
        #[inline(always)]
        pub const fn set_i2c2_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "I2C3 Fm+"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c3_fmp(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "I2C3 Fm+"]
        #[inline(always)]
        pub const fn set_i2c3_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "I2C4 Fm+"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c4_fmp(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "I2C4 Fm+"]
        #[inline(always)]
        pub const fn set_i2c4_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "PB(6) Fm+"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c_pb6_fmp(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "PB(6) Fm+"]
        #[inline(always)]
        pub const fn set_i2c_pb6_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "PB(7) Fast Mode Plus"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c_pb7_fmp(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "PB(7) Fast Mode Plus"]
        #[inline(always)]
        pub const fn set_i2c_pb7_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "PB(8) Fast Mode Plus"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c_pb8_fmp(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "PB(8) Fast Mode Plus"]
        #[inline(always)]
        pub const fn set_i2c_pb8_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "PB(9) Fm+"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c_pb9_fmp(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "PB(9) Fm+"]
        #[inline(always)]
        pub const fn set_i2c_pb9_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Booster Enable (not on STM32H7A3/B3/B0)"]
        #[must_use]
        #[inline(always)]
        pub const fn boosten(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Booster Enable (not on STM32H7A3/B3/B0)"]
        #[inline(always)]
        pub const fn set_boosten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Analog switch supply voltage selection (not on STM32H7A3/B3/B0)"]
        #[must_use]
        #[inline(always)]
        pub const fn boostvddsel(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Analog switch supply voltage selection (not on STM32H7A3/B3/B0)"]
        #[inline(always)]
        pub const fn set_boostvddsel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "I2C5 Fm+ (only on STM32H72x/H73x)"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c5_fmp(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "I2C5 Fm+ (only on STM32H72x/H73x)"]
        #[inline(always)]
        pub const fn set_i2c5_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Ethernet PHY interface selection (not on STM32H7A3/B3/B0)."]
        #[must_use]
        #[inline(always)]
        pub const fn eth_sel_phy(&self) -> super::vals::EthSelPhy {
            let val = (self.0 >> 21usize) & 0x07;
            super::vals::EthSelPhy::from_bits(val as u8)
        }
        #[doc = "Ethernet PHY interface selection (not on STM32H7A3/B3/B0)."]
        #[inline(always)]
        pub const fn set_eth_sel_phy(&mut self, val: super::vals::EthSelPhy) {
            self.0 = (self.0 & !(0x07 << 21usize)) | (((val.to_bits() as u32) & 0x07) << 21usize);
        }
        #[doc = "PA0 Switch Open"]
        #[must_use]
        #[inline(always)]
        pub const fn pa0so(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "PA0 Switch Open"]
        #[inline(always)]
        pub const fn set_pa0so(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "PA1 Switch Open"]
        #[must_use]
        #[inline(always)]
        pub const fn pa1so(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "PA1 Switch Open"]
        #[inline(always)]
        pub const fn set_pa1so(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "PC2 Switch Open"]
        #[must_use]
        #[inline(always)]
        pub const fn pc2so(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "PC2 Switch Open"]
        #[inline(always)]
        pub const fn set_pc2so(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "PC3 Switch Open"]
        #[must_use]
        #[inline(always)]
        pub const fn pc3so(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "PC3 Switch Open"]
        #[inline(always)]
        pub const fn set_pc3so(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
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
                .field("i2c1_fmp", &self.i2c1_fmp())
                .field("i2c2_fmp", &self.i2c2_fmp())
                .field("i2c3_fmp", &self.i2c3_fmp())
                .field("i2c4_fmp", &self.i2c4_fmp())
                .field("i2c_pb6_fmp", &self.i2c_pb6_fmp())
                .field("i2c_pb7_fmp", &self.i2c_pb7_fmp())
                .field("i2c_pb8_fmp", &self.i2c_pb8_fmp())
                .field("i2c_pb9_fmp", &self.i2c_pb9_fmp())
                .field("boosten", &self.boosten())
                .field("boostvddsel", &self.boostvddsel())
                .field("i2c5_fmp", &self.i2c5_fmp())
                .field("eth_sel_phy", &self.eth_sel_phy())
                .field("pa0so", &self.pa0so())
                .field("pa1so", &self.pa1so())
                .field("pc2so", &self.pc2so())
                .field("pc3so", &self.pc3so())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pmcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pmcr {{ i2c1_fmp: {=bool:?}, i2c2_fmp: {=bool:?}, i2c3_fmp: {=bool:?}, i2c4_fmp: {=bool:?}, i2c_pb6_fmp: {=bool:?}, i2c_pb7_fmp: {=bool:?}, i2c_pb8_fmp: {=bool:?}, i2c_pb9_fmp: {=bool:?}, boosten: {=bool:?}, boostvddsel: {=bool:?}, i2c5_fmp: {=bool:?}, eth_sel_phy: {:?}, pa0so: {=bool:?}, pa1so: {=bool:?}, pc2so: {=bool:?}, pc3so: {=bool:?} }}",
                self.i2c1_fmp(),
                self.i2c2_fmp(),
                self.i2c3_fmp(),
                self.i2c4_fmp(),
                self.i2c_pb6_fmp(),
                self.i2c_pb7_fmp(),
                self.i2c_pb8_fmp(),
                self.i2c_pb9_fmp(),
                self.boosten(),
                self.boostvddsel(),
                self.i2c5_fmp(),
                self.eth_sel_phy(),
                self.pa0so(),
                self.pa1so(),
                self.pc2so(),
                self.pc3so()
            )
        }
    }
    #[doc = "SYSCFG user register 0"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur0(pub u32);
    impl Ur0 {
        #[doc = "Readout protection. 0xAA: Level 0, 0xCC: Level 2, other: Level 1."]
        #[must_use]
        #[inline(always)]
        pub const fn rdp(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Readout protection. 0xAA: Level 0, 0xCC: Level 2, other: Level 1."]
        #[inline(always)]
        pub const fn set_rdp(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
    }
    impl Default for Ur0 {
        #[inline(always)]
        fn default() -> Ur0 {
            Ur0(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur0 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur0").field("rdp", &self.rdp()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur0 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ur0 {{ rdp: {=u8:?} }}", self.rdp())
        }
    }
    #[doc = "SYSCFG user register 11"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur11(pub u32);
    impl Ur11 {
        #[doc = "Independent Watchdog 1 mode"]
        #[must_use]
        #[inline(always)]
        pub const fn iwdg1m(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Independent Watchdog 1 mode"]
        #[inline(always)]
        pub const fn set_iwdg1m(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Ur11 {
        #[inline(always)]
        fn default() -> Ur11 {
            Ur11(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur11 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur11").field("iwdg1m", &self.iwdg1m()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur11 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ur11 {{ iwdg1m: {=bool:?} }}", self.iwdg1m())
        }
    }
    #[doc = "SYSCFG user register 12"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur12(pub u32);
    impl Ur12 {
        #[doc = "Secure mode"]
        #[must_use]
        #[inline(always)]
        pub const fn secure(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Secure mode"]
        #[inline(always)]
        pub const fn set_secure(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Ur12 {
        #[inline(always)]
        fn default() -> Ur12 {
            Ur12(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur12 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur12").field("secure", &self.secure()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur12 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ur12 {{ secure: {=bool:?} }}", self.secure())
        }
    }
    #[doc = "SYSCFG user register 13"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur13(pub u32);
    impl Ur13 {
        #[doc = "Secured DTCM RAM Size"]
        #[must_use]
        #[inline(always)]
        pub const fn sdrs(&self) -> super::vals::Sdrs {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Sdrs::from_bits(val as u8)
        }
        #[doc = "Secured DTCM RAM Size"]
        #[inline(always)]
        pub const fn set_sdrs(&mut self, val: super::vals::Sdrs) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "D1 Standby reset"]
        #[must_use]
        #[inline(always)]
        pub const fn d1sbrst(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "D1 Standby reset"]
        #[inline(always)]
        pub const fn set_d1sbrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Ur13 {
        #[inline(always)]
        fn default() -> Ur13 {
            Ur13(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur13 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur13")
                .field("sdrs", &self.sdrs())
                .field("d1sbrst", &self.d1sbrst())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur13 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ur13 {{ sdrs: {:?}, d1sbrst: {=bool:?} }}",
                self.sdrs(),
                self.d1sbrst()
            )
        }
    }
    #[doc = "SYSCFG user register 14"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur14(pub u32);
    impl Ur14 {
        #[doc = "D1 Stop Reset"]
        #[must_use]
        #[inline(always)]
        pub const fn d1stprst(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "D1 Stop Reset"]
        #[inline(always)]
        pub const fn set_d1stprst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Ur14 {
        #[inline(always)]
        fn default() -> Ur14 {
            Ur14(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur14 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur14").field("d1stprst", &self.d1stprst()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur14 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ur14 {{ d1stprst: {=bool:?} }}", self.d1stprst())
        }
    }
    #[doc = "SYSCFG user register 15"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur15(pub u32);
    impl Ur15 {
        #[doc = "Freeze independent watchdog in Standby mode"]
        #[must_use]
        #[inline(always)]
        pub const fn fziwdgstb(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Freeze independent watchdog in Standby mode"]
        #[inline(always)]
        pub const fn set_fziwdgstb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Ur15 {
        #[inline(always)]
        fn default() -> Ur15 {
            Ur15(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur15 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur15").field("fziwdgstb", &self.fziwdgstb()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur15 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ur15 {{ fziwdgstb: {=bool:?} }}", self.fziwdgstb())
        }
    }
    #[doc = "SYSCFG user register 16"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur16(pub u32);
    impl Ur16 {
        #[doc = "Freeze independent watchdog in Stop mode"]
        #[must_use]
        #[inline(always)]
        pub const fn fziwdgstp(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Freeze independent watchdog in Stop mode"]
        #[inline(always)]
        pub const fn set_fziwdgstp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Private key programmed"]
        #[must_use]
        #[inline(always)]
        pub const fn pkp(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Private key programmed"]
        #[inline(always)]
        pub const fn set_pkp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Ur16 {
        #[inline(always)]
        fn default() -> Ur16 {
            Ur16(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur16 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur16")
                .field("fziwdgstp", &self.fziwdgstp())
                .field("pkp", &self.pkp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur16 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ur16 {{ fziwdgstp: {=bool:?}, pkp: {=bool:?} }}",
                self.fziwdgstp(),
                self.pkp()
            )
        }
    }
    #[doc = "SYSCFG user register 17"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur17(pub u32);
    impl Ur17 {
        #[doc = "I/O high speed / low voltage"]
        #[must_use]
        #[inline(always)]
        pub const fn io_hslv(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "I/O high speed / low voltage"]
        #[inline(always)]
        pub const fn set_io_hslv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "ITCM-RAM / AXI-SRAM size"]
        #[must_use]
        #[inline(always)]
        pub const fn tcm_axi_shared_cfg(&self) -> super::vals::ItcmAxiRamSize {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::ItcmAxiRamSize::from_bits(val as u8)
        }
        #[doc = "ITCM-RAM / AXI-SRAM size"]
        #[inline(always)]
        pub const fn set_tcm_axi_shared_cfg(&mut self, val: super::vals::ItcmAxiRamSize) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
    }
    impl Default for Ur17 {
        #[inline(always)]
        fn default() -> Ur17 {
            Ur17(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur17 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur17")
                .field("io_hslv", &self.io_hslv())
                .field("tcm_axi_shared_cfg", &self.tcm_axi_shared_cfg())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur17 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ur17 {{ io_hslv: {=bool:?}, tcm_axi_shared_cfg: {:?} }}",
                self.io_hslv(),
                self.tcm_axi_shared_cfg()
            )
        }
    }
    #[doc = "SYSCFG user register 18"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur18(pub u32);
    impl Ur18 {
        #[doc = "CPU maximum frequency boost enable"]
        #[must_use]
        #[inline(always)]
        pub const fn cpu_freq_boost(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "CPU maximum frequency boost enable"]
        #[inline(always)]
        pub const fn set_cpu_freq_boost(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Ur18 {
        #[inline(always)]
        fn default() -> Ur18 {
            Ur18(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur18 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur18")
                .field("cpu_freq_boost", &self.cpu_freq_boost())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur18 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ur18 {{ cpu_freq_boost: {=bool:?} }}", self.cpu_freq_boost())
        }
    }
    #[doc = "SYSCFG user register 2"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur2(pub u32);
    impl Ur2 {
        #[doc = "BOR_LVL Brownout Reset Threshold Level"]
        #[must_use]
        #[inline(always)]
        pub const fn borh(&self) -> super::vals::Borh {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Borh::from_bits(val as u8)
        }
        #[doc = "BOR_LVL Brownout Reset Threshold Level"]
        #[inline(always)]
        pub const fn set_borh(&mut self, val: super::vals::Borh) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Boot Address 0"]
        #[must_use]
        #[inline(always)]
        pub const fn boot_add0(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Boot Address 0"]
        #[inline(always)]
        pub const fn set_boot_add0(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Ur2 {
        #[inline(always)]
        fn default() -> Ur2 {
            Ur2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur2")
                .field("borh", &self.borh())
                .field("boot_add0", &self.boot_add0())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ur2 {{ borh: {:?}, boot_add0: {=u16:?} }}",
                self.borh(),
                self.boot_add0()
            )
        }
    }
    #[doc = "SYSCFG user register 3"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur3(pub u32);
    impl Ur3 {
        #[doc = "Boot Address 1"]
        #[must_use]
        #[inline(always)]
        pub const fn boot_add1(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Boot Address 1"]
        #[inline(always)]
        pub const fn set_boot_add1(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Ur3 {
        #[inline(always)]
        fn default() -> Ur3 {
            Ur3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur3").field("boot_add1", &self.boot_add1()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ur3 {{ boot_add1: {=u16:?} }}", self.boot_add1())
        }
    }
    #[doc = "SYSCFG user register 4"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur4(pub u32);
    impl Ur4 {
        #[doc = "Mass Erase Protected Area Disabled for bank 1"]
        #[must_use]
        #[inline(always)]
        pub const fn mepad_1(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Mass Erase Protected Area Disabled for bank 1"]
        #[inline(always)]
        pub const fn set_mepad_1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Ur4 {
        #[inline(always)]
        fn default() -> Ur4 {
            Ur4(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur4 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur4").field("mepad_1", &self.mepad_1()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur4 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ur4 {{ mepad_1: {=bool:?} }}", self.mepad_1())
        }
    }
    #[doc = "SYSCFG user register 5"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur5(pub u32);
    impl Ur5 {
        #[doc = "Mass erase secured area disabled for bank 1"]
        #[must_use]
        #[inline(always)]
        pub const fn mesad_1(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Mass erase secured area disabled for bank 1"]
        #[inline(always)]
        pub const fn set_mesad_1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Write protection for flash bank 1"]
        #[must_use]
        #[inline(always)]
        pub const fn wrpn_1(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Write protection for flash bank 1"]
        #[inline(always)]
        pub const fn set_wrpn_1(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
    }
    impl Default for Ur5 {
        #[inline(always)]
        fn default() -> Ur5 {
            Ur5(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur5 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur5")
                .field("mesad_1", &self.mesad_1())
                .field("wrpn_1", &self.wrpn_1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur5 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ur5 {{ mesad_1: {=bool:?}, wrpn_1: {=u8:?} }}",
                self.mesad_1(),
                self.wrpn_1()
            )
        }
    }
    #[doc = "SYSCFG user register 6"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur6(pub u32);
    impl Ur6 {
        #[doc = "Protected area start address for bank 1"]
        #[must_use]
        #[inline(always)]
        pub const fn pa_beg_1(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Protected area start address for bank 1"]
        #[inline(always)]
        pub const fn set_pa_beg_1(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Protected area end address for bank 1"]
        #[must_use]
        #[inline(always)]
        pub const fn pa_end_1(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Protected area end address for bank 1"]
        #[inline(always)]
        pub const fn set_pa_end_1(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Ur6 {
        #[inline(always)]
        fn default() -> Ur6 {
            Ur6(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur6 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur6")
                .field("pa_beg_1", &self.pa_beg_1())
                .field("pa_end_1", &self.pa_end_1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur6 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ur6 {{ pa_beg_1: {=u16:?}, pa_end_1: {=u16:?} }}",
                self.pa_beg_1(),
                self.pa_end_1()
            )
        }
    }
    #[doc = "SYSCFG user register 7"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ur7(pub u32);
    impl Ur7 {
        #[doc = "Secured area start address for bank 1"]
        #[must_use]
        #[inline(always)]
        pub const fn sa_beg_1(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x0fff;
            val as u16
        }
        #[doc = "Secured area start address for bank 1"]
        #[inline(always)]
        pub const fn set_sa_beg_1(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 0usize)) | (((val as u32) & 0x0fff) << 0usize);
        }
        #[doc = "Secured area end address for bank 1"]
        #[must_use]
        #[inline(always)]
        pub const fn sa_end_1(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Secured area end address for bank 1"]
        #[inline(always)]
        pub const fn set_sa_end_1(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Ur7 {
        #[inline(always)]
        fn default() -> Ur7 {
            Ur7(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ur7 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ur7")
                .field("sa_beg_1", &self.sa_beg_1())
                .field("sa_end_1", &self.sa_end_1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ur7 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ur7 {{ sa_beg_1: {=u16:?}, sa_end_1: {=u16:?} }}",
                self.sa_beg_1(),
                self.sa_end_1()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Borh {
        #[doc = "BOR off"]
        Disabled = 0x0,
        #[doc = "BOR level 1"]
        Level1 = 0x01,
        #[doc = "BOR level 2"]
        Level2 = 0x02,
        #[doc = "BOR level 3"]
        Level3 = 0x03,
    }
    impl Borh {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Borh {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Borh {
        #[inline(always)]
        fn from(val: u8) -> Borh {
            Borh::from_bits(val)
        }
    }
    impl From<Borh> for u8 {
        #[inline(always)]
        fn from(val: Borh) -> u8 {
            Borh::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cs {
        #[doc = "Code from the cell (available in SYSCFG_CCVR)"]
        Cell = 0x0,
        #[doc = "Code from the SYSCFG compensation cell code register (SYSCFG_CCCR)"]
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
    pub enum EthSelPhy {
        #[doc = "GMII or MII"]
        MiiGmii = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        #[doc = "RMII"]
        Rmii = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl EthSelPhy {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> EthSelPhy {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for EthSelPhy {
        #[inline(always)]
        fn from(val: u8) -> EthSelPhy {
            EthSelPhy::from_bits(val)
        }
    }
    impl From<EthSelPhy> for u8 {
        #[inline(always)]
        fn from(val: EthSelPhy) -> u8 {
            EthSelPhy::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum ItcmAxiRamSize {
        #[doc = "64 Kbyte ITCM-RAM / 320 Kbyte AXI-SRAM"]
        Itcm64axi320 = 0x0,
        #[doc = "128 Kbyte ITCM-RAM / 256 Kbyte AXI-SRAM"]
        Itcm128axi256 = 0x01,
        #[doc = "192 Kbyte ITCM-RAM / 192 Kbyte AXI-SRAM"]
        Itcm192axi192 = 0x02,
        #[doc = "256 Kbyte ITCM-RAM / 128 Kbyte AXI-SRAM"]
        Itcm256axi128 = 0x03,
    }
    impl ItcmAxiRamSize {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> ItcmAxiRamSize {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for ItcmAxiRamSize {
        #[inline(always)]
        fn from(val: u8) -> ItcmAxiRamSize {
            ItcmAxiRamSize::from_bits(val)
        }
    }
    impl From<ItcmAxiRamSize> for u8 {
        #[inline(always)]
        fn from(val: ItcmAxiRamSize) -> u8 {
            ItcmAxiRamSize::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Sdrs {
        #[doc = "2 Kbytes"]
        Kb2 = 0x0,
        #[doc = "4 Kbytes"]
        Kb4 = 0x01,
        #[doc = "8 Kbytes"]
        Kb8 = 0x02,
        #[doc = "16 Kbytes"]
        Kb16 = 0x03,
    }
    impl Sdrs {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Sdrs {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Sdrs {
        #[inline(always)]
        fn from(val: u8) -> Sdrs {
            Sdrs::from_bits(val)
        }
    }
    impl From<Sdrs> for u8 {
        #[inline(always)]
        fn from(val: Sdrs) -> u8 {
            Sdrs::to_bits(val)
        }
    }
}
