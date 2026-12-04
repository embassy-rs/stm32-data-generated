#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "General purpose comparators."]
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
    #[doc = "control and status register."]
    #[inline(always)]
    pub const fn csr(self) -> crate::common::Reg<regs::Csr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
}
pub mod regs {
    #[doc = "control and status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csr(pub u16);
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
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u16) & 0x01) << 0usize);
        }
        #[doc = "Comparator 1 non inverting input connection to DAC output. Only available on COMP1"]
        #[must_use]
        #[inline(always)]
        pub const fn inp_dac(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Comparator 1 non inverting input connection to DAC output. Only available on COMP1"]
        #[inline(always)]
        pub const fn set_inp_dac(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u16) & 0x01) << 1usize);
        }
        #[doc = "Comparator power mode."]
        #[must_use]
        #[inline(always)]
        pub const fn pwrmode(&self) -> super::vals::PowerMode {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::PowerMode::from_bits(val as u8)
        }
        #[doc = "Comparator power mode."]
        #[inline(always)]
        pub const fn set_pwrmode(&mut self, val: super::vals::PowerMode) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u16) & 0x03) << 2usize);
        }
        #[doc = "Comparator inverting input selection."]
        #[must_use]
        #[inline(always)]
        pub const fn inmsel(&self) -> super::vals::Inm {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Inm::from_bits(val as u8)
        }
        #[doc = "Comparator inverting input selection."]
        #[inline(always)]
        pub const fn set_inmsel(&mut self, val: super::vals::Inm) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u16) & 0x07) << 4usize);
        }
        #[doc = "Window mode enable. Only available on COMP2"]
        #[must_use]
        #[inline(always)]
        pub const fn winmode(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Window mode enable. Only available on COMP2"]
        #[inline(always)]
        pub const fn set_winmode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u16) & 0x01) << 7usize);
        }
        #[doc = "Comparator output selection."]
        #[must_use]
        #[inline(always)]
        pub const fn outsel(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x07;
            val as u8
        }
        #[doc = "Comparator output selection."]
        #[inline(always)]
        pub const fn set_outsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 8usize)) | (((val as u16) & 0x07) << 8usize);
        }
        #[doc = "Comparator output polarity."]
        #[must_use]
        #[inline(always)]
        pub const fn polarity(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Comparator output polarity."]
        #[inline(always)]
        pub const fn set_polarity(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u16) & 0x01) << 11usize);
        }
        #[doc = "Comparator hysteresis."]
        #[must_use]
        #[inline(always)]
        pub const fn hyst(&self) -> super::vals::Hysteresis {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Hysteresis::from_bits(val as u8)
        }
        #[doc = "Comparator hysteresis."]
        #[inline(always)]
        pub const fn set_hyst(&mut self, val: super::vals::Hysteresis) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u16) & 0x03) << 12usize);
        }
        #[doc = "Comparator output."]
        #[must_use]
        #[inline(always)]
        pub const fn value(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Comparator output."]
        #[inline(always)]
        pub const fn set_value(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u16) & 0x01) << 14usize);
        }
        #[doc = "Comparator lock."]
        #[must_use]
        #[inline(always)]
        pub const fn lock(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Comparator lock."]
        #[inline(always)]
        pub const fn set_lock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u16) & 0x01) << 15usize);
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
                .field("inp_dac", &self.inp_dac())
                .field("pwrmode", &self.pwrmode())
                .field("inmsel", &self.inmsel())
                .field("winmode", &self.winmode())
                .field("outsel", &self.outsel())
                .field("polarity", &self.polarity())
                .field("hyst", &self.hyst())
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
                "Csr {{ en: {=bool:?}, inp_dac: {=bool:?}, pwrmode: {:?}, inmsel: {:?}, winmode: {=bool:?}, outsel: {=u8:?}, polarity: {=bool:?}, hyst: {:?}, value: {=bool:?}, lock: {=bool:?} }}",
                self.en(),
                self.inp_dac(),
                self.pwrmode(),
                self.inmsel(),
                self.winmode(),
                self.outsel(),
                self.polarity(),
                self.hyst(),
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
    pub enum Hysteresis {
        #[doc = "No hysteresis"]
        None = 0x0,
        #[doc = "Low hysteresis"]
        Low = 0x01,
        #[doc = "Medium hysteresis"]
        Medium = 0x02,
        #[doc = "High hysteresis"]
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
        #[doc = "PA4, with DAC1_OUT1 if enabled."]
        Dac1 = 0x04,
        #[doc = "PA5, with DAC1_OUT2 if present and enabled."]
        Dac2 = 0x05,
        #[doc = "GPIO. COMP1: PA0, COMP2: PA2."]
        Inm1 = 0x06,
        #[doc = "PA6, with DAC2_OUT1 if enabled (STM32F37x only, reserved on STM32F0)."]
        Inm2 = 0x07,
    }
    impl Inm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Inm {
            unsafe { core::mem::transmute(val & 0x07) }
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
    pub enum PowerMode {
        #[doc = "High speed / full power."]
        HighSpeed = 0x0,
        #[doc = "Medium speed / medium power."]
        MediumSpeed = 0x01,
        #[doc = "Low speed / low power."]
        LowSpeed = 0x02,
        #[doc = "Very-low speed / ultra-low power."]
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
