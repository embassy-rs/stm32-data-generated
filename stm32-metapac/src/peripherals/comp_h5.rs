#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Comparator (single comparator, STM32H503)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Comp {
    ptr: *mut u8,
}
unsafe impl Send for Comp {}
unsafe impl Sync for Comp {}
impl Comp {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Comparator status register."]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::SrSingle, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Comparator interrupt clear flag register."]
    #[inline(always)]
    pub const fn icfr(self) -> crate::common::Reg<regs::IcfrSingle, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "Comparator configuration register 1."]
    #[inline(always)]
    pub const fn cfgr1(self) -> crate::common::Reg<regs::Cfgr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Comparator configuration register 2."]
    #[inline(always)]
    pub const fn cfgr2(self) -> crate::common::Reg<regs::Cfgr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
}
pub mod regs {
    #[doc = "Comparator configuration register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfgr1(pub u32);
    impl Cfgr1 {
        #[doc = "COMP channel enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "COMP channel enable."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Scaler bridge enable. If SCALEN is set and BRGEN is reset, all four scaler outputs provide the same level VREF_COMP. If SCALEN and BRGEN are set, the four scaler outputs provide VREF_COMP, 3/4, 1/2 and 1/4 VREF_COMP."]
        #[must_use]
        #[inline(always)]
        pub const fn brgen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Scaler bridge enable. If SCALEN is set and BRGEN is reset, all four scaler outputs provide the same level VREF_COMP. If SCALEN and BRGEN are set, the four scaler outputs provide VREF_COMP, 3/4, 1/2 and 1/4 VREF_COMP."]
        #[inline(always)]
        pub const fn set_brgen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Voltage scaler enable. Enables the VREFINT scaler for the COMP channel."]
        #[must_use]
        #[inline(always)]
        pub const fn scalen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Voltage scaler enable. Enables the VREFINT scaler for the COMP channel."]
        #[inline(always)]
        pub const fn set_scalen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "COMP channel polarity selection."]
        #[must_use]
        #[inline(always)]
        pub const fn polarity(&self) -> super::vals::Polarity {
            let val = (self.0 >> 3usize) & 0x01;
            super::vals::Polarity::from_bits(val as u8)
        }
        #[doc = "COMP channel polarity selection."]
        #[inline(always)]
        pub const fn set_polarity(&mut self, val: super::vals::Polarity) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val.to_bits() as u32) & 0x01) << 3usize);
        }
        #[doc = "COMP channel interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn iten(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "COMP channel interrupt enable."]
        #[inline(always)]
        pub const fn set_iten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "COMP channel hysteresis selection."]
        #[must_use]
        #[inline(always)]
        pub const fn hyst(&self) -> super::vals::Hysteresis {
            let val = (self.0 >> 8usize) & 0x03;
            super::vals::Hysteresis::from_bits(val as u8)
        }
        #[doc = "COMP channel hysteresis selection."]
        #[inline(always)]
        pub const fn set_hyst(&mut self, val: super::vals::Hysteresis) {
            self.0 = (self.0 & !(0x03 << 8usize)) | (((val.to_bits() as u32) & 0x03) << 8usize);
        }
        #[doc = "Power mode of the COMP channel."]
        #[must_use]
        #[inline(always)]
        pub const fn pwrmode(&self) -> super::vals::PowerMode {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::PowerMode::from_bits(val as u8)
        }
        #[doc = "Power mode of the COMP channel."]
        #[inline(always)]
        pub const fn set_pwrmode(&mut self, val: super::vals::PowerMode) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
        #[doc = "COMP channel inverting input selection. See RM0492 Table 143."]
        #[must_use]
        #[inline(always)]
        pub const fn inmsel(&self) -> super::vals::Inm {
            let val = (self.0 >> 16usize) & 0x0f;
            super::vals::Inm::from_bits(val as u8)
        }
        #[doc = "COMP channel inverting input selection. See RM0492 Table 143."]
        #[inline(always)]
        pub const fn set_inmsel(&mut self, val: super::vals::Inm) {
            self.0 = (self.0 & !(0x0f << 16usize)) | (((val.to_bits() as u32) & 0x0f) << 16usize);
        }
        #[doc = "COMP non-inverting input selection bit 1. See RM0492 Table 142: INPSEL0 (CFGR2) = 1: COMP1_INP1; else INPSEL2/INPSEL1 = 00: COMP1_INP2, 01: COMP1_INP3, 1x: dac1_out1."]
        #[must_use]
        #[inline(always)]
        pub const fn inpsel1(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "COMP non-inverting input selection bit 1. See RM0492 Table 142: INPSEL0 (CFGR2) = 1: COMP1_INP1; else INPSEL2/INPSEL1 = 00: COMP1_INP2, 01: COMP1_INP3, 1x: dac1_out1."]
        #[inline(always)]
        pub const fn set_inpsel1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "COMP non-inverting input selection bit 2. See INPSEL1 and RM0492 Table 142."]
        #[must_use]
        #[inline(always)]
        pub const fn inpsel2(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "COMP non-inverting input selection bit 2. See INPSEL1 and RM0492 Table 142."]
        #[inline(always)]
        pub const fn set_inpsel2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "COMP channel blanking source selection."]
        #[must_use]
        #[inline(always)]
        pub const fn blanking(&self) -> super::vals::Blanking {
            let val = (self.0 >> 24usize) & 0x0f;
            super::vals::Blanking::from_bits(val as u8)
        }
        #[doc = "COMP channel blanking source selection."]
        #[inline(always)]
        pub const fn set_blanking(&mut self, val: super::vals::Blanking) {
            self.0 = (self.0 & !(0x0f << 24usize)) | (((val.to_bits() as u32) & 0x0f) << 24usize);
        }
        #[doc = "Lock. Set by software, cleared by system reset. Makes COMP_CFGR1 read-only."]
        #[must_use]
        #[inline(always)]
        pub const fn lock(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Lock. Set by software, cleared by system reset. Makes COMP_CFGR1 read-only."]
        #[inline(always)]
        pub const fn set_lock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
                .field("en", &self.en())
                .field("brgen", &self.brgen())
                .field("scalen", &self.scalen())
                .field("polarity", &self.polarity())
                .field("iten", &self.iten())
                .field("hyst", &self.hyst())
                .field("pwrmode", &self.pwrmode())
                .field("inmsel", &self.inmsel())
                .field("inpsel1", &self.inpsel1())
                .field("inpsel2", &self.inpsel2())
                .field("blanking", &self.blanking())
                .field("lock", &self.lock())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfgr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfgr1 {{ en: {=bool:?}, brgen: {=bool:?}, scalen: {=bool:?}, polarity: {:?}, iten: {=bool:?}, hyst: {:?}, pwrmode: {:?}, inmsel: {:?}, inpsel1: {=bool:?}, inpsel2: {=bool:?}, blanking: {:?}, lock: {=bool:?} }}",
                self.en(),
                self.brgen(),
                self.scalen(),
                self.polarity(),
                self.iten(),
                self.hyst(),
                self.pwrmode(),
                self.inmsel(),
                self.inpsel1(),
                self.inpsel2(),
                self.blanking(),
                self.lock()
            )
        }
    }
    #[doc = "Comparator configuration register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfgr2(pub u32);
    impl Cfgr2 {
        #[doc = "COMP non-inverting input selection bit 0. See INPSEL1 and RM0492 Table 142."]
        #[must_use]
        #[inline(always)]
        pub const fn inpsel0(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "COMP non-inverting input selection bit 0. See INPSEL1 and RM0492 Table 142."]
        #[inline(always)]
        pub const fn set_inpsel0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Lock. Set by software, cleared by system reset. Makes COMP_CFGR2 read-only."]
        #[must_use]
        #[inline(always)]
        pub const fn lock(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Lock. Set by software, cleared by system reset. Makes COMP_CFGR2 read-only."]
        #[inline(always)]
        pub const fn set_lock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
                .field("inpsel0", &self.inpsel0())
                .field("lock", &self.lock())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfgr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfgr2 {{ inpsel0: {=bool:?}, lock: {=bool:?} }}",
                self.inpsel0(),
                self.lock()
            )
        }
    }
    #[doc = "Comparator interrupt clear flag register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IcfrSingle(pub u32);
    impl IcfrSingle {
        #[doc = "Clear COMP channel interrupt flag. Writing 1 clears the CIF flag in COMP_SR."]
        #[must_use]
        #[inline(always)]
        pub const fn ccif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Clear COMP channel interrupt flag. Writing 1 clears the CIF flag in COMP_SR."]
        #[inline(always)]
        pub const fn set_ccif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for IcfrSingle {
        #[inline(always)]
        fn default() -> IcfrSingle {
            IcfrSingle(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for IcfrSingle {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("IcfrSingle").field("ccif", &self.ccif()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for IcfrSingle {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "IcfrSingle {{ ccif: {=bool:?} }}", self.ccif())
        }
    }
    #[doc = "Comparator status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct SrSingle(pub u32);
    impl SrSingle {
        #[doc = "COMP channel output status, taking POLARITY and BLANKING into account."]
        #[must_use]
        #[inline(always)]
        pub const fn cval(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "COMP channel output status, taking POLARITY and BLANKING into account."]
        #[inline(always)]
        pub const fn set_cval(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "COMP channel interrupt flag. Set by hardware when the COMP channel output is set, cleared by writing 1 to CCIF in COMP_ICFR."]
        #[must_use]
        #[inline(always)]
        pub const fn cif(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "COMP channel interrupt flag. Set by hardware when the COMP channel output is set, cleared by writing 1 to CCIF in COMP_ICFR."]
        #[inline(always)]
        pub const fn set_cif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for SrSingle {
        #[inline(always)]
        fn default() -> SrSingle {
            SrSingle(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for SrSingle {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("SrSingle")
                .field("cval", &self.cval())
                .field("cif", &self.cif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for SrSingle {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "SrSingle {{ cval: {=bool:?}, cif: {=bool:?} }}",
                self.cval(),
                self.cif()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Blanking {
        #[doc = "No blanking."]
        NoBlanking = 0x0,
        #[doc = "tim1_oc5."]
        Blank1 = 0x01,
        #[doc = "tim2_oc3."]
        Blank2 = 0x02,
        #[doc = "tim3_oc3."]
        Blank3 = 0x03,
        #[doc = "tim3_oc4."]
        Blank4 = 0x04,
        #[doc = "lptim1_ch2."]
        Blank5 = 0x05,
        #[doc = "lptim2_ch2."]
        Blank6 = 0x06,
        _RESERVED_7 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Blanking {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Blanking {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Blanking {
        #[inline(always)]
        fn from(val: u8) -> Blanking {
            Blanking::from_bits(val)
        }
    }
    impl From<Blanking> for u8 {
        #[inline(always)]
        fn from(val: Blanking) -> u8 {
            Blanking::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hysteresis {
        #[doc = "No hysteresis."]
        None = 0x0,
        #[doc = "Low hysteresis."]
        Low = 0x01,
        #[doc = "Medium hysteresis."]
        Medium = 0x02,
        #[doc = "High hysteresis."]
        High = 0x03,
    }
    impl Hysteresis {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hysteresis {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hysteresis {
        #[inline(always)]
        fn from(val: u8) -> Hysteresis {
            Hysteresis::from_bits(val)
        }
    }
    impl From<Hysteresis> for u8 {
        #[inline(always)]
        fn from(val: Hysteresis) -> u8 {
            Hysteresis::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Inm {
        #[doc = "1/4 VREFINT."]
        QuarterVRef = 0x0,
        #[doc = "1/2 VREFINT."]
        HalfVRef = 0x01,
        #[doc = "3/4 VREFINT."]
        ThreeQuarterVRef = 0x02,
        #[doc = "VREFINT."]
        VRef = 0x03,
        #[doc = "dac1_out1."]
        Dac1 = 0x04,
        #[doc = "COMP1_INM1 GPIO."]
        Inm1 = 0x05,
        #[doc = "COMP1_INM2 GPIO."]
        Inm2 = 0x06,
        #[doc = "COMP1_INM3 GPIO."]
        Inm3 = 0x07,
        #[doc = "VSENSE (temperature sensor)."]
        VSense = 0x08,
        #[doc = "VBAT/4."]
        QuarterVBat = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Inm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Inm {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Inm {
        #[inline(always)]
        fn from(val: u8) -> Inm {
            Inm::from_bits(val)
        }
    }
    impl From<Inm> for u8 {
        #[inline(always)]
        fn from(val: Inm) -> u8 {
            Inm::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Polarity {
        #[doc = "Output is not inverted."]
        NotInverted = 0x0,
        #[doc = "Output is inverted."]
        Inverted = 0x01,
    }
    impl Polarity {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Polarity {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Polarity {
        #[inline(always)]
        fn from(val: u8) -> Polarity {
            Polarity::from_bits(val)
        }
    }
    impl From<Polarity> for u8 {
        #[inline(always)]
        fn from(val: Polarity) -> u8 {
            Polarity::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum PowerMode {
        #[doc = "High speed / high power."]
        HighSpeed = 0x0,
        #[doc = "Medium speed / medium power."]
        MediumSpeed = 0x01,
        #[doc = "Medium speed / medium power (same as MediumSpeed)."]
        MediumSpeed2 = 0x02,
        #[doc = "Ultra-low power."]
        UltraLow = 0x03,
    }
    impl PowerMode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> PowerMode {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for PowerMode {
        #[inline(always)]
        fn from(val: u8) -> PowerMode {
            PowerMode::from_bits(val)
        }
    }
    impl From<PowerMode> for u8 {
        #[inline(always)]
        fn from(val: PowerMode) -> u8 {
            PowerMode::to_bits(val)
        }
    }
}
