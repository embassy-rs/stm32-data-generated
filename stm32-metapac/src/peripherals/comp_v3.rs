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
        #[doc = "Comparator power mode selector."]
        #[must_use]
        #[inline(always)]
        pub const fn pwrmode(&self) -> super::vals::PowerMode {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::PowerMode::from_bits(val as u8)
        }
        #[doc = "Comparator power mode selector."]
        #[inline(always)]
        pub const fn set_pwrmode(&mut self, val: super::vals::PowerMode) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "Comparator signal selector for inverting input INM."]
        #[must_use]
        #[inline(always)]
        pub const fn inmsel(&self) -> super::vals::Inm {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Inm::from_bits(val as u8)
        }
        #[doc = "Comparator signal selector for inverting input INM."]
        #[inline(always)]
        pub const fn set_inmsel(&mut self, val: super::vals::Inm) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "Comparator signal selector for non-inverting input INP. Bit 8 (INPSEL\\[1\\]) only on STM32L41x-L46x, WB, WL and L5 COMP1; reserved on STM32L47x-L4Ax, L4+ and L5 COMP2."]
        #[must_use]
        #[inline(always)]
        pub const fn inpsel(&self) -> u8 {
            let val = (self.0 >> 7usize) & 0x03;
            val as u8
        }
        #[doc = "Comparator signal selector for non-inverting input INP. Bit 8 (INPSEL\\[1\\]) only on STM32L41x-L46x, WB, WL and L5 COMP1; reserved on STM32L47x-L4Ax, L4+ and L5 COMP2."]
        #[inline(always)]
        pub const fn set_inpsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 7usize)) | (((val as u32) & 0x03) << 7usize);
        }
        #[doc = "Window mode selection bit (COMP2 only). Connects the non-inverting input of COMP2 to the one of COMP1."]
        #[must_use]
        #[inline(always)]
        pub const fn winmode(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Window mode selection bit (COMP2 only). Connects the non-inverting input of COMP2 to the one of COMP1."]
        #[inline(always)]
        pub const fn set_winmode(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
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
        #[doc = "Comparator blanking source selector."]
        #[must_use]
        #[inline(always)]
        pub const fn blanking(&self) -> super::vals::Blanking {
            let val = (self.0 >> 18usize) & 0x07;
            super::vals::Blanking::from_bits(val as u8)
        }
        #[doc = "Comparator blanking source selector."]
        #[inline(always)]
        pub const fn set_blanking(&mut self, val: super::vals::Blanking) {
            self.0 = (self.0 & !(0x07 << 18usize)) | (((val.to_bits() as u32) & 0x07) << 18usize);
        }
        #[doc = "Scaler bridge enable."]
        #[must_use]
        #[inline(always)]
        pub const fn brgen(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Scaler bridge enable."]
        #[inline(always)]
        pub const fn set_brgen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Voltage scaler enable."]
        #[must_use]
        #[inline(always)]
        pub const fn scalen(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Voltage scaler enable."]
        #[inline(always)]
        pub const fn set_scalen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Inverting input extended selection, used when INMSEL = INM2. Only on STM32L41x-L46x, WB and WL; reserved on STM32L47x-L4Ax, L4+ and L5."]
        #[must_use]
        #[inline(always)]
        pub const fn inmesel(&self) -> u8 {
            let val = (self.0 >> 25usize) & 0x03;
            val as u8
        }
        #[doc = "Inverting input extended selection, used when INMSEL = INM2. Only on STM32L41x-L46x, WB and WL; reserved on STM32L47x-L4Ax, L4+ and L5."]
        #[inline(always)]
        pub const fn set_inmesel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 25usize)) | (((val as u32) & 0x03) << 25usize);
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
                .field("pwrmode", &self.pwrmode())
                .field("inmsel", &self.inmsel())
                .field("inpsel", &self.inpsel())
                .field("winmode", &self.winmode())
                .field("polarity", &self.polarity())
                .field("hyst", &self.hyst())
                .field("blanking", &self.blanking())
                .field("brgen", &self.brgen())
                .field("scalen", &self.scalen())
                .field("inmesel", &self.inmesel())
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
                "Csr {{ en: {=bool:?}, pwrmode: {:?}, inmsel: {:?}, inpsel: {=u8:?}, winmode: {=bool:?}, polarity: {:?}, hyst: {:?}, blanking: {:?}, brgen: {=bool:?}, scalen: {=bool:?}, inmesel: {=u8:?}, value: {=bool:?}, lock: {=bool:?} }}",
                self.en(),
                self.pwrmode(),
                self.inmsel(),
                self.inpsel(),
                self.winmode(),
                self.polarity(),
                self.hyst(),
                self.blanking(),
                self.brgen(),
                self.scalen(),
                self.inmesel(),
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
        #[doc = "COMP1: TIM1 OC5. COMP2: TIM1 OC5 on WB/WL, TIM3 OC4 on L5, reserved on L4/L4+."]
        Blank1 = 0x01,
        #[doc = "COMP1: TIM2 OC3. COMP2: TIM2 OC3 on WB/WL, TIM8 OC5 on L5, reserved on L4/L4+."]
        Blank2 = 0x02,
        _RESERVED_3 = 0x03,
        #[doc = "COMP1: TIM3 OC3 on L5, reserved elsewhere. COMP2: TIM15 OC1 on L4/L4+/L5, reserved on WB/WL."]
        Blank3 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Blanking {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Blanking {
            unsafe { core::mem::transmute(val & 0x07) }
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
        #[doc = "DAC channel 1 (reserved on WB)."]
        Dac1 = 0x04,
        #[doc = "DAC channel 2 (reserved on WB and WL)."]
        Dac2 = 0x05,
        #[doc = "COMPx_INM1 GPIO."]
        Inm1 = 0x06,
        #[doc = "COMPx_INM2 GPIO. On STM32L41x-L46x, WB and WL the GPIO is selected by INMESEL."]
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
        #[doc = "Medium speed."]
        MediumSpeed = 0x01,
        #[doc = "Medium speed (same as MediumSpeed)."]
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
