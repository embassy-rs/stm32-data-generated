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
    #[doc = "configuration register 1"]
    #[inline(always)]
    pub const fn cfgr1(self) -> crate::common::Reg<regs::Cfgr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "SYSCFG peripheral mode configuration register"]
    #[inline(always)]
    pub const fn cfgr2(self) -> crate::common::Reg<regs::Cfgr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "external interrupt configuration register"]
    #[inline(always)]
    pub const fn exticr(self, n: usize) -> crate::common::Reg<regs::Exticr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize + n * 4usize) as _) }
    }
    #[doc = "Reference control and status register"]
    #[inline(always)]
    pub const fn cfgr3(self) -> crate::common::Reg<regs::Cfgr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
}
pub mod regs {
    #[doc = "configuration register 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfgr1(pub u32);
    impl Cfgr1 {
        #[doc = "Memory mapping selection bits"]
        #[must_use]
        #[inline(always)]
        pub const fn mem_mode(&self) -> super::vals::MemMode {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::MemMode::from_bits(val as u8)
        }
        #[doc = "Memory mapping selection bits"]
        #[inline(always)]
        pub const fn set_mem_mode(&mut self, val: super::vals::MemMode) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "User bank swapping"]
        #[must_use]
        #[inline(always)]
        pub const fn ufb(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "User bank swapping"]
        #[inline(always)]
        pub const fn set_ufb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Boot mode selected by the boot pins status bits (read-only)"]
        #[must_use]
        #[inline(always)]
        pub const fn boot_mode(&self) -> super::vals::BootMode {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::BootMode::from_bits(val as u8)
        }
        #[doc = "Boot mode selected by the boot pins status bits (read-only)"]
        #[inline(always)]
        pub const fn set_boot_mode(&mut self, val: super::vals::BootMode) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
    }
    impl Default for Cfgr1 {
        #[inline(always)]
        fn default() -> Cfgr1 {
            Cfgr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cfgr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfgr1")
                .field("mem_mode", &self.mem_mode())
                .field("ufb", &self.ufb())
                .field("boot_mode", &self.boot_mode())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfgr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfgr1 {{ mem_mode: {:?}, ufb: {=bool:?}, boot_mode: {:?} }}",
                self.mem_mode(),
                self.ufb(),
                self.boot_mode()
            )
        }
    }
    #[doc = "SYSCFG peripheral mode configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfgr2(pub u32);
    impl Cfgr2 {
        #[doc = "Firewall disable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn fwdis(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Firewall disable bit"]
        #[inline(always)]
        pub const fn set_fwdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "LCD decoupling capacitance connection (only on STM32L0x3). Bit 1: VLCDrail2 on PB2, bit 2: VLCDrail1 on PB12, bit 3: VLCDrail3 on PB0, bit 4: VLCDrail1 on PE11, bit 5: VLCDrail3 on PE12."]
        #[must_use]
        #[inline(always)]
        pub const fn lcd_capa(&self) -> u8 {
            let val = (self.0 >> 1usize) & 0x1f;
            val as u8
        }
        #[doc = "LCD decoupling capacitance connection (only on STM32L0x3). Bit 1: VLCDrail2 on PB2, bit 2: VLCDrail1 on PB12, bit 3: VLCDrail3 on PB0, bit 4: VLCDrail1 on PE11, bit 5: VLCDrail3 on PE12."]
        #[inline(always)]
        pub const fn set_lcd_capa(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 1usize)) | (((val as u32) & 0x1f) << 1usize);
        }
        #[doc = "Fm+ drive capability on PB6 enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c_pb6_fmp(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Fm+ drive capability on PB6 enable bit"]
        #[inline(always)]
        pub const fn set_i2c_pb6_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Fm+ drive capability on PB7 enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c_pb7_fmp(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Fm+ drive capability on PB7 enable bit"]
        #[inline(always)]
        pub const fn set_i2c_pb7_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Fm+ drive capability on PB8 enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c_pb8_fmp(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Fm+ drive capability on PB8 enable bit"]
        #[inline(always)]
        pub const fn set_i2c_pb8_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Fm+ drive capability on PB9 enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c_pb9_fmp(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Fm+ drive capability on PB9 enable bit"]
        #[inline(always)]
        pub const fn set_i2c_pb9_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "I2C1 Fm+ drive capability enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1_fmp(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "I2C1 Fm+ drive capability enable bit"]
        #[inline(always)]
        pub const fn set_i2c1_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "I2C2 Fm+ drive capability enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c2_fmp(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "I2C2 Fm+ drive capability enable bit"]
        #[inline(always)]
        pub const fn set_i2c2_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "I2C3 Fm+ drive capability enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn i2c3_fmp(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "I2C3 Fm+ drive capability enable bit"]
        #[inline(always)]
        pub const fn set_i2c3_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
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
                .field("fwdis", &self.fwdis())
                .field("lcd_capa", &self.lcd_capa())
                .field("i2c_pb6_fmp", &self.i2c_pb6_fmp())
                .field("i2c_pb7_fmp", &self.i2c_pb7_fmp())
                .field("i2c_pb8_fmp", &self.i2c_pb8_fmp())
                .field("i2c_pb9_fmp", &self.i2c_pb9_fmp())
                .field("i2c1_fmp", &self.i2c1_fmp())
                .field("i2c2_fmp", &self.i2c2_fmp())
                .field("i2c3_fmp", &self.i2c3_fmp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfgr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfgr2 {{ fwdis: {=bool:?}, lcd_capa: {=u8:?}, i2c_pb6_fmp: {=bool:?}, i2c_pb7_fmp: {=bool:?}, i2c_pb8_fmp: {=bool:?}, i2c_pb9_fmp: {=bool:?}, i2c1_fmp: {=bool:?}, i2c2_fmp: {=bool:?}, i2c3_fmp: {=bool:?} }}",
                self.fwdis(),
                self.lcd_capa(),
                self.i2c_pb6_fmp(),
                self.i2c_pb7_fmp(),
                self.i2c_pb8_fmp(),
                self.i2c_pb9_fmp(),
                self.i2c1_fmp(),
                self.i2c2_fmp(),
                self.i2c3_fmp()
            )
        }
    }
    #[doc = "Reference control and status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfgr3(pub u32);
    impl Cfgr3 {
        #[doc = "VREFINT enable and scaler control for COMP2 enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn en_vrefint(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "VREFINT enable and scaler control for COMP2 enable bit"]
        #[inline(always)]
        pub const fn set_en_vrefint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "VREFINT_ADC connection bit"]
        #[must_use]
        #[inline(always)]
        pub const fn sel_vref_out(&self) -> super::vals::SelVrefOut {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::SelVrefOut::from_bits(val as u8)
        }
        #[doc = "VREFINT_ADC connection bit"]
        #[inline(always)]
        pub const fn set_sel_vref_out(&mut self, val: super::vals::SelVrefOut) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "VREFINT reference for ADC enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn enbuf_vrefint_adc(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "VREFINT reference for ADC enable bit"]
        #[inline(always)]
        pub const fn set_enbuf_vrefint_adc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Temperature sensor reference for ADC enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn enbuf_sensor_adc(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Temperature sensor reference for ADC enable bit"]
        #[inline(always)]
        pub const fn set_enbuf_sensor_adc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "VREFINT reference for COMP2 scaler enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn enbuf_vrefint_comp2(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "VREFINT reference for COMP2 scaler enable bit"]
        #[inline(always)]
        pub const fn set_enbuf_vrefint_comp2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "VREFINT reference for HSI48 oscillator enable bit"]
        #[must_use]
        #[inline(always)]
        pub const fn enref_hsi48(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "VREFINT reference for HSI48 oscillator enable bit"]
        #[inline(always)]
        pub const fn set_enref_hsi48(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "VREFINT ready flag (read-only)"]
        #[must_use]
        #[inline(always)]
        pub const fn vrefint_rdyf(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "VREFINT ready flag (read-only)"]
        #[inline(always)]
        pub const fn set_vrefint_rdyf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "SYSCFG_CFGR3 lock bit"]
        #[must_use]
        #[inline(always)]
        pub const fn ref_lock(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "SYSCFG_CFGR3 lock bit"]
        #[inline(always)]
        pub const fn set_ref_lock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Cfgr3 {
        #[inline(always)]
        fn default() -> Cfgr3 {
            Cfgr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cfgr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfgr3")
                .field("en_vrefint", &self.en_vrefint())
                .field("sel_vref_out", &self.sel_vref_out())
                .field("enbuf_vrefint_adc", &self.enbuf_vrefint_adc())
                .field("enbuf_sensor_adc", &self.enbuf_sensor_adc())
                .field("enbuf_vrefint_comp2", &self.enbuf_vrefint_comp2())
                .field("enref_hsi48", &self.enref_hsi48())
                .field("vrefint_rdyf", &self.vrefint_rdyf())
                .field("ref_lock", &self.ref_lock())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfgr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfgr3 {{ en_vrefint: {=bool:?}, sel_vref_out: {:?}, enbuf_vrefint_adc: {=bool:?}, enbuf_sensor_adc: {=bool:?}, enbuf_vrefint_comp2: {=bool:?}, enref_hsi48: {=bool:?}, vrefint_rdyf: {=bool:?}, ref_lock: {=bool:?} }}",
                self.en_vrefint(),
                self.sel_vref_out(),
                self.enbuf_vrefint_adc(),
                self.enbuf_sensor_adc(),
                self.enbuf_vrefint_comp2(),
                self.enref_hsi48(),
                self.vrefint_rdyf(),
                self.ref_lock()
            )
        }
    }
    #[doc = "external interrupt configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Exticr(pub u32);
    impl Exticr {
        #[doc = "EXTI configuration bits"]
        #[must_use]
        #[inline(always)]
        pub const fn exti(&self, n: usize) -> u8 {
            assert!(n < 4usize);
            let offs = 0usize + n * 4usize;
            let val = (self.0 >> offs) & 0x0f;
            val as u8
        }
        #[doc = "EXTI configuration bits"]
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
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum BootMode {
        #[doc = "Main Flash memory boot mode"]
        MainFlash = 0x0,
        #[doc = "System Flash memory boot mode"]
        SystemFlash = 0x01,
        _RESERVED_2 = 0x02,
        #[doc = "Embedded SRAM boot mode"]
        Sram = 0x03,
    }
    impl BootMode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> BootMode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for BootMode {
        #[inline(always)]
        fn from(val: u8) -> BootMode {
            BootMode::from_bits(val)
        }
    }
    impl From<BootMode> for u8 {
        #[inline(always)]
        fn from(val: BootMode) -> u8 {
            BootMode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum MemMode {
        #[doc = "Main Flash memory mapped at 0x0000 0000"]
        MainFlash = 0x0,
        #[doc = "System Flash memory mapped at 0x0000 0000"]
        SystemFlash = 0x01,
        _RESERVED_2 = 0x02,
        #[doc = "SRAM mapped at 0x0000 0000"]
        Sram = 0x03,
    }
    impl MemMode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> MemMode {
            unsafe { core::mem::transmute(val & 0x03) }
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
    pub enum SelVrefOut {
        #[doc = "No pad connected"]
        Disable = 0x0,
        #[doc = "PB0 connected"]
        Pb0 = 0x01,
        #[doc = "PB1 connected"]
        Pb1 = 0x02,
        #[doc = "PB0 and PB1 connected"]
        Pb0Pb1 = 0x03,
    }
    impl SelVrefOut {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> SelVrefOut {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for SelVrefOut {
        #[inline(always)]
        fn from(val: u8) -> SelVrefOut {
            SelVrefOut::from_bits(val)
        }
    }
    impl From<SelVrefOut> for u8 {
        #[inline(always)]
        fn from(val: SelVrefOut) -> u8 {
            SelVrefOut::to_bits(val)
        }
    }
}
