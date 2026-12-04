#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Comparator."]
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
    #[doc = "Comparator control and status register."]
    #[inline(always)]
    pub const fn csr(self) -> crate::common::Reg<regs::Csr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
}
pub mod regs {
    #[doc = "Comparator control and status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csr(pub u32);
    impl Csr {
        #[doc = "Comparator enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Comparator enable."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Comparator signal selector for inverting input INM."]
        #[must_use]
        #[inline(always)]
        pub const fn inmsel(&self) -> super::vals::Inm {
            let val = (self.0 >> 4usize) & 0x0f;
            super::vals::Inm::from_bits(val as u8)
        }
        #[doc = "Comparator signal selector for inverting input INM."]
        #[inline(always)]
        pub const fn set_inmsel(&mut self, val: super::vals::Inm) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val.to_bits() as u32) & 0x0f) << 4usize);
        }
        #[doc = "Comparator signal selector for non-inverting input INP. 3 bits on COMP1, 2 bits (bit 10 reserved) on COMP2."]
        #[must_use]
        #[inline(always)]
        pub const fn inpsel(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x07;
            val as u8
        }
        #[doc = "Comparator signal selector for non-inverting input INP. 3 bits on COMP1, 2 bits (bit 10 reserved) on COMP2."]
        #[inline(always)]
        pub const fn set_inpsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val as u32) & 0x07) << 8usize);
        }
        #[doc = "Comparator non-inverting input selector for window mode. Must be kept at zero on STM32U535/545 (no window mode)."]
        #[must_use]
        #[inline(always)]
        pub const fn winmode(&self) -> super::vals::WindowMode {
            let val = (self.0 >> 11usize) & 0x01;
            super::vals::WindowMode::from_bits(val as u8)
        }
        #[doc = "Comparator non-inverting input selector for window mode. Must be kept at zero on STM32U535/545 (no window mode)."]
        #[inline(always)]
        pub const fn set_winmode(&mut self, val: super::vals::WindowMode) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
        }
        #[doc = "Comparator output selector. Must be kept at zero on STM32U535/545 (no window mode)."]
        #[must_use]
        #[inline(always)]
        pub const fn winout(&self) -> super::vals::WindowOut {
            let val = (self.0 >> 14usize) & 0x01;
            super::vals::WindowOut::from_bits(val as u8)
        }
        #[doc = "Comparator output selector. Must be kept at zero on STM32U535/545 (no window mode)."]
        #[inline(always)]
        pub const fn set_winout(&mut self, val: super::vals::WindowOut) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val.to_bits() as u32) & 0x01) << 14usize);
        }
        #[doc = "Comparator polarity selector."]
        #[must_use]
        #[inline(always)]
        pub const fn polarity(&self) -> super::vals::Polarity {
            let val = (self.0 >> 15usize) & 0x01;
            super::vals::Polarity::from_bits(val as u8)
        }
        #[doc = "Comparator polarity selector."]
        #[inline(always)]
        pub const fn set_polarity(&mut self, val: super::vals::Polarity) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val.to_bits() as u32) & 0x01) << 15usize);
        }
        #[doc = "Comparator hysteresis selector."]
        #[must_use]
        #[inline(always)]
        pub const fn hyst(&self) -> super::vals::Hysteresis {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::Hysteresis::from_bits(val as u8)
        }
        #[doc = "Comparator hysteresis selector."]
        #[inline(always)]
        pub const fn set_hyst(&mut self, val: super::vals::Hysteresis) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "Comparator power mode selector."]
        #[must_use]
        #[inline(always)]
        pub const fn pwrmode(&self) -> super::vals::PowerMode {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::PowerMode::from_bits(val as u8)
        }
        #[doc = "Comparator power mode selector."]
        #[inline(always)]
        pub const fn set_pwrmode(&mut self, val: super::vals::PowerMode) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Comparator blanking source selector."]
        #[must_use]
        #[inline(always)]
        pub const fn blanksel(&self) -> super::vals::Blanking {
            let val = (self.0 >> 20usize) & 0x1f;
            super::vals::Blanking::from_bits(val as u8)
        }
        #[doc = "Comparator blanking source selector."]
        #[inline(always)]
        pub const fn set_blanksel(&mut self, val: super::vals::Blanking) {
            self.0 = (self.0 & !(0x1f << 20usize)) | (((val.to_bits() as u32) & 0x1f) << 20usize);
        }
        #[doc = "Comparator output status."]
        #[must_use]
        #[inline(always)]
        pub const fn value(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Comparator output status."]
        #[inline(always)]
        pub const fn set_value(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "CSR register lock (set only, cleared by system reset)."]
        #[must_use]
        #[inline(always)]
        pub const fn lock(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "CSR register lock (set only, cleared by system reset)."]
        #[inline(always)]
        pub const fn set_lock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
                .field("en", &self.en())
                .field("inmsel", &self.inmsel())
                .field("inpsel", &self.inpsel())
                .field("winmode", &self.winmode())
                .field("winout", &self.winout())
                .field("polarity", &self.polarity())
                .field("hyst", &self.hyst())
                .field("pwrmode", &self.pwrmode())
                .field("blanksel", &self.blanksel())
                .field("value", &self.value())
                .field("lock", &self.lock())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csr {{ en: {=bool:?}, inmsel: {:?}, inpsel: {=u8:?}, winmode: {:?}, winout: {:?}, polarity: {:?}, hyst: {:?}, pwrmode: {:?}, blanksel: {:?}, value: {=bool:?}, lock: {=bool:?} }}",
                self.en(),
                self.inmsel(),
                self.inpsel(),
                self.winmode(),
                self.winout(),
                self.polarity(),
                self.hyst(),
                self.pwrmode(),
                self.blanksel(),
                self.value(),
                self.lock()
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
        #[doc = "COMP1: TIM1_OC5. COMP2: TIM3_OC4."]
        Blank1 = 0x01,
        #[doc = "COMP1: TIM2_OC3. COMP2: TIM8_OC5 (not available on STM32WBA)."]
        Blank2 = 0x02,
        _RESERVED_3 = 0x03,
        #[doc = "COMP1: TIM3_OC3. COMP2: TIM15_OC1 (not available on STM32WBA)."]
        Blank3 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        _RESERVED_10 = 0x10,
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
    impl Blanking {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Blanking {
            unsafe { core::mem::transmute(val & 0x1f) }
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
        #[doc = "DAC1 channel 1 (open on STM32WBA)."]
        Dac1 = 0x04,
        #[doc = "DAC1 channel 2 (open on STM32WBA)."]
        Dac2 = 0x05,
        #[doc = "COMPx_INM1 GPIO."]
        Inm1 = 0x06,
        #[doc = "COMPx_INM2 GPIO (open on STM32WBA)."]
        Inm2 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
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
        #[doc = "High speed."]
        HighSpeed = 0x0,
        #[doc = "Intermediate speed and power on STM32WBA. Medium speed and power on STM32U5 (same as MediumSpeed)."]
        IntermediateSpeed = 0x01,
        #[doc = "Medium speed and power."]
        MediumSpeed = 0x02,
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
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum WindowMode {
        #[doc = "Signal selected with the INPSEL bitfield of this register."]
        ThisInpsel = 0x0,
        #[doc = "INP signal of the other comparator of the pair (required for window mode)."]
        OtherInpsel = 0x01,
    }
    impl WindowMode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> WindowMode {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for WindowMode {
        #[inline(always)]
        fn from(val: u8) -> WindowMode {
            WindowMode::from_bits(val)
        }
    }
    impl From<WindowMode> for u8 {
        #[inline(always)]
        fn from(val: WindowMode) -> u8 {
            WindowMode::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum WindowOut {
        #[doc = "This comparator's VALUE."]
        OwnValue = 0x0,
        #[doc = "COMP1_VALUE XOR COMP2_VALUE (required for window mode)."]
        XorValue = 0x01,
    }
    impl WindowOut {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> WindowOut {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for WindowOut {
        #[inline(always)]
        fn from(val: u8) -> WindowOut {
            WindowOut::from_bits(val)
        }
    }
    impl From<WindowOut> for u8 {
        #[inline(always)]
        fn from(val: WindowOut) -> u8 {
            WindowOut::to_bits(val)
        }
    }
}
