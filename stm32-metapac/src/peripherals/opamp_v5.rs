#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Operational amplifier"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Opamp {
    ptr: *mut u8,
}
unsafe impl Send for Opamp {}
unsafe impl Sync for Opamp {}
impl Opamp {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Control/status register"]
    #[inline(always)]
    pub const fn csr(self) -> crate::common::Reg<regs::Csr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Timer controlled mode register"]
    #[inline(always)]
    pub const fn tcmr(self) -> crate::common::Reg<regs::Tcmr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
}
pub mod regs {
    #[doc = "Control/status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csr(pub u32);
    impl Csr {
        #[doc = "Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn opampen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable"]
        #[inline(always)]
        pub const fn set_opampen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Force internal reference on VP (reserved for test)"]
        #[must_use]
        #[inline(always)]
        pub const fn force_vp(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Force internal reference on VP (reserved for test)"]
        #[inline(always)]
        pub const fn set_force_vp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Non-inverting input selection"]
        #[must_use]
        #[inline(always)]
        pub const fn vp_sel(&self) -> super::vals::VpSel {
            let val = (self.0 >> 2usize) & 0x03;
            super::vals::VpSel::from_bits(val as u8)
        }
        #[doc = "Non-inverting input selection"]
        #[inline(always)]
        pub const fn set_vp_sel(&mut self, val: super::vals::VpSel) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val.to_bits() as u32) & 0x03) << 2usize);
        }
        #[doc = "User trimming enable"]
        #[must_use]
        #[inline(always)]
        pub const fn usertrim(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "User trimming enable"]
        #[inline(always)]
        pub const fn set_usertrim(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Inverting input selection"]
        #[must_use]
        #[inline(always)]
        pub const fn vm_sel(&self) -> super::vals::VmSel {
            let val = (self.0 >> 5usize) & 0x03;
            super::vals::VmSel::from_bits(val as u8)
        }
        #[doc = "Inverting input selection"]
        #[inline(always)]
        pub const fn set_vm_sel(&mut self, val: super::vals::VmSel) {
            self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u32) & 0x03) << 5usize);
        }
        #[doc = "High-speed mode enable"]
        #[must_use]
        #[inline(always)]
        pub const fn opahsm(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "High-speed mode enable"]
        #[inline(always)]
        pub const fn set_opahsm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Internal output enable"]
        #[must_use]
        #[inline(always)]
        pub const fn opaintoen(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Internal output enable"]
        #[inline(always)]
        pub const fn set_opaintoen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Calibration mode enable"]
        #[must_use]
        #[inline(always)]
        pub const fn calon(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Calibration mode enable"]
        #[inline(always)]
        pub const fn set_calon(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Calibration selection"]
        #[must_use]
        #[inline(always)]
        pub const fn calsel(&self) -> super::vals::Calsel {
            let val = (self.0 >> 12usize) & 0x03;
            super::vals::Calsel::from_bits(val as u8)
        }
        #[doc = "Calibration selection"]
        #[inline(always)]
        pub const fn set_calsel(&mut self, val: super::vals::Calsel) {
            self.0 = (self.0 & !(0x03 << 12usize)) | (((val.to_bits() as u32) & 0x03) << 12usize);
        }
        #[doc = "Gain in PGA mode"]
        #[must_use]
        #[inline(always)]
        pub const fn pga_gain(&self) -> super::vals::PgaGain {
            let val = (self.0 >> 14usize) & 0x1f;
            super::vals::PgaGain::from_bits(val as u8)
        }
        #[doc = "Gain in PGA mode"]
        #[inline(always)]
        pub const fn set_pga_gain(&mut self, val: super::vals::PgaGain) {
            self.0 = (self.0 & !(0x1f << 14usize)) | (((val.to_bits() as u32) & 0x1f) << 14usize);
        }
        #[doc = "Offset trimming value (PMOS)"]
        #[must_use]
        #[inline(always)]
        pub const fn trimoffsetp(&self) -> u8 {
            let val = (self.0 >> 19usize) & 0x1f;
            val as u8
        }
        #[doc = "Offset trimming value (PMOS)"]
        #[inline(always)]
        pub const fn set_trimoffsetp(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 19usize)) | (((val as u32) & 0x1f) << 19usize);
        }
        #[doc = "Offset trimming value (NMOS)"]
        #[must_use]
        #[inline(always)]
        pub const fn trimoffsetn(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x1f;
            val as u8
        }
        #[doc = "Offset trimming value (NMOS)"]
        #[inline(always)]
        pub const fn set_trimoffsetn(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 24usize)) | (((val as u32) & 0x1f) << 24usize);
        }
        #[doc = "Calibration output"]
        #[must_use]
        #[inline(always)]
        pub const fn calout(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Calibration output"]
        #[inline(always)]
        pub const fn set_calout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "CSR lock (write-once, makes CSR read-only until system reset)"]
        #[must_use]
        #[inline(always)]
        pub const fn lock(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "CSR lock (write-once, makes CSR read-only until system reset)"]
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
                .field("opampen", &self.opampen())
                .field("force_vp", &self.force_vp())
                .field("vp_sel", &self.vp_sel())
                .field("usertrim", &self.usertrim())
                .field("vm_sel", &self.vm_sel())
                .field("opahsm", &self.opahsm())
                .field("opaintoen", &self.opaintoen())
                .field("calon", &self.calon())
                .field("calsel", &self.calsel())
                .field("pga_gain", &self.pga_gain())
                .field("trimoffsetp", &self.trimoffsetp())
                .field("trimoffsetn", &self.trimoffsetn())
                .field("calout", &self.calout())
                .field("lock", &self.lock())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csr {{ opampen: {=bool:?}, force_vp: {=bool:?}, vp_sel: {:?}, usertrim: {=bool:?}, vm_sel: {:?}, opahsm: {=bool:?}, opaintoen: {=bool:?}, calon: {=bool:?}, calsel: {:?}, pga_gain: {:?}, trimoffsetp: {=u8:?}, trimoffsetn: {=u8:?}, calout: {=bool:?}, lock: {=bool:?} }}",
                self.opampen(),
                self.force_vp(),
                self.vp_sel(),
                self.usertrim(),
                self.vm_sel(),
                self.opahsm(),
                self.opaintoen(),
                self.calon(),
                self.calsel(),
                self.pga_gain(),
                self.trimoffsetp(),
                self.trimoffsetn(),
                self.calout(),
                self.lock()
            )
        }
    }
    #[doc = "OPAMP timer controlled mode register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Tcmr(pub u32);
    impl Tcmr {
        #[doc = "Inverting input secondary selection. If VM_SEL = 00 or 01: 0 = VINM0, 1 = VINM1. If VM_SEL = 10 or 11: 0 = internal resistor divider middle point (PGA mode), 1 = opamp output (follower mode)"]
        #[must_use]
        #[inline(always)]
        pub const fn vms_sel(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Inverting input secondary selection. If VM_SEL = 00 or 01: 0 = VINM0, 1 = VINM1. If VM_SEL = 10 or 11: 0 = internal resistor divider middle point (PGA mode), 1 = opamp output (follower mode)"]
        #[inline(always)]
        pub const fn set_vms_sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Non-inverting input secondary selection"]
        #[must_use]
        #[inline(always)]
        pub const fn vps_sel(&self) -> super::vals::VpSel {
            let val = (self.0 >> 1usize) & 0x03;
            super::vals::VpSel::from_bits(val as u8)
        }
        #[doc = "Non-inverting input secondary selection"]
        #[inline(always)]
        pub const fn set_vps_sel(&mut self, val: super::vals::VpSel) {
            self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u32) & 0x03) << 1usize);
        }
        #[doc = "TIM1 controlled mux mode enable"]
        #[must_use]
        #[inline(always)]
        pub const fn t1cm_en(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "TIM1 controlled mux mode enable"]
        #[inline(always)]
        pub const fn set_t1cm_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "TIM8 controlled mux mode enable"]
        #[must_use]
        #[inline(always)]
        pub const fn t8cm_en(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "TIM8 controlled mux mode enable"]
        #[inline(always)]
        pub const fn set_t8cm_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "TIM20 controlled mux mode enable"]
        #[must_use]
        #[inline(always)]
        pub const fn t20cm_en(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "TIM20 controlled mux mode enable"]
        #[inline(always)]
        pub const fn set_t20cm_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "TCMR lock (write-once, makes TCMR read-only until system reset)"]
        #[must_use]
        #[inline(always)]
        pub const fn lock(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "TCMR lock (write-once, makes TCMR read-only until system reset)"]
        #[inline(always)]
        pub const fn set_lock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Tcmr {
        #[inline(always)]
        fn default() -> Tcmr {
            Tcmr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Tcmr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Tcmr")
                .field("vms_sel", &self.vms_sel())
                .field("vps_sel", &self.vps_sel())
                .field("t1cm_en", &self.t1cm_en())
                .field("t8cm_en", &self.t8cm_en())
                .field("t20cm_en", &self.t20cm_en())
                .field("lock", &self.lock())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Tcmr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Tcmr {{ vms_sel: {=bool:?}, vps_sel: {:?}, t1cm_en: {=bool:?}, t8cm_en: {=bool:?}, t20cm_en: {=bool:?}, lock: {=bool:?} }}",
                self.vms_sel(),
                self.vps_sel(),
                self.t1cm_en(),
                self.t8cm_en(),
                self.t20cm_en(),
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
    pub enum Calsel {
        #[doc = "VREFOPAMP = 3.3% VDDA"]
        Percent3_3 = 0x0,
        #[doc = "VREFOPAMP = 10% VDDA"]
        Percent10 = 0x01,
        #[doc = "VREFOPAMP = 50% VDDA"]
        Percent50 = 0x02,
        #[doc = "VREFOPAMP = 90% VDDA"]
        Percent90 = 0x03,
    }
    impl Calsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Calsel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Calsel {
        #[inline(always)]
        fn from(val: u8) -> Calsel {
            Calsel::from_bits(val)
        }
    }
    impl From<Calsel> for u8 {
        #[inline(always)]
        fn from(val: Calsel) -> u8 {
            Calsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum PgaGain {
        #[doc = "Non-inverting gain 2"]
        Gain2 = 0x0,
        #[doc = "Non-inverting gain 4"]
        Gain4 = 0x01,
        #[doc = "Non-inverting gain 8"]
        Gain8 = 0x02,
        #[doc = "Non-inverting gain 16"]
        Gain16 = 0x03,
        #[doc = "Non-inverting gain 32"]
        Gain32 = 0x04,
        #[doc = "Non-inverting gain 64"]
        Gain64 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        #[doc = "Inverting gain -1 / non-inverting gain 2 with VINM0 for input or bias"]
        Gain2InputVinm0 = 0x08,
        #[doc = "Inverting gain -3 / non-inverting gain 4 with VINM0 for input or bias"]
        Gain4InputVinm0 = 0x09,
        #[doc = "Inverting gain -7 / non-inverting gain 8 with VINM0 for input or bias"]
        Gain8InputVinm0 = 0x0a,
        #[doc = "Inverting gain -15 / non-inverting gain 16 with VINM0 for input or bias"]
        Gain16InputVinm0 = 0x0b,
        #[doc = "Inverting gain -31 / non-inverting gain 32 with VINM0 for input or bias"]
        Gain32InputVinm0 = 0x0c,
        #[doc = "Inverting gain -63 / non-inverting gain 64 with VINM0 for input or bias"]
        Gain64InputVinm0 = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        #[doc = "Non-inverting gain 2 with filtering on VINM0"]
        Gain2FilteringVinm0 = 0x10,
        #[doc = "Non-inverting gain 4 with filtering on VINM0"]
        Gain4FilteringVinm0 = 0x11,
        #[doc = "Non-inverting gain 8 with filtering on VINM0"]
        Gain8FilteringVinm0 = 0x12,
        #[doc = "Non-inverting gain 16 with filtering on VINM0"]
        Gain16FilteringVinm0 = 0x13,
        #[doc = "Non-inverting gain 32 with filtering on VINM0"]
        Gain32FilteringVinm0 = 0x14,
        #[doc = "Non-inverting gain 64 with filtering on VINM0"]
        Gain64FilteringVinm0 = 0x15,
        _RESERVED_16 = 0x16,
        _RESERVED_17 = 0x17,
        #[doc = "Inverting gain -1 / non-inverting gain 2 with VINM0 for input or bias, VINM1 for filtering"]
        Gain2InputVinm0filteringVinm1 = 0x18,
        #[doc = "Inverting gain -3 / non-inverting gain 4 with VINM0 for input or bias, VINM1 for filtering"]
        Gain4InputVinm0filteringVinm1 = 0x19,
        #[doc = "Inverting gain -7 / non-inverting gain 8 with VINM0 for input or bias, VINM1 for filtering"]
        Gain8InputVinm0filteringVinm1 = 0x1a,
        #[doc = "Inverting gain -15 / non-inverting gain 16 with VINM0 for input or bias, VINM1 for filtering"]
        Gain16InputVinm0filteringVinm1 = 0x1b,
        #[doc = "Inverting gain -31 / non-inverting gain 32 with VINM0 for input or bias, VINM1 for filtering"]
        Gain32InputVinm0filteringVinm1 = 0x1c,
        #[doc = "Inverting gain -63 / non-inverting gain 64 with VINM0 for input or bias, VINM1 for filtering"]
        Gain64InputVinm0filteringVinm1 = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
    }
    impl PgaGain {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> PgaGain {
            unsafe { core::mem::transmute(val & 0x1f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for PgaGain {
        #[inline(always)]
        fn from(val: u8) -> PgaGain {
            PgaGain::from_bits(val)
        }
    }
    impl From<PgaGain> for u8 {
        #[inline(always)]
        fn from(val: PgaGain) -> u8 {
            PgaGain::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum VmSel {
        #[doc = "VINM0 connected to VINM input"]
        Vinm0 = 0x0,
        #[doc = "VINM1 connected to VINM input"]
        Vinm1 = 0x01,
        #[doc = "Feedback resistor connected to VINM (PGA mode)"]
        Pga = 0x02,
        #[doc = "Opamp output connected to VINM (follower mode)"]
        Follower = 0x03,
    }
    impl VmSel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> VmSel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for VmSel {
        #[inline(always)]
        fn from(val: u8) -> VmSel {
            VmSel::from_bits(val)
        }
    }
    impl From<VmSel> for u8 {
        #[inline(always)]
        fn from(val: VmSel) -> u8 {
            VmSel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum VpSel {
        #[doc = "VINP0 connected to VINP input"]
        Vinp0 = 0x0,
        #[doc = "VINP1 connected to VINP input"]
        Vinp1 = 0x01,
        #[doc = "VINP2 connected to VINP input"]
        Vinp2 = 0x02,
        #[doc = "VINP3 pin (OPAMP2) or DAC channel (OPAMP1/6 DAC3_CH1, OPAMP3 DAC3_CH2, OPAMP4 DAC4_CH1, OPAMP5 DAC4_CH2) connected to VINP input"]
        Vinp3OrDac = 0x03,
    }
    impl VpSel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> VpSel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for VpSel {
        #[inline(always)]
        fn from(val: u8) -> VpSel {
            VpSel::from_bits(val)
        }
    }
    impl From<VpSel> for u8 {
        #[inline(always)]
        fn from(val: VpSel) -> u8 {
            VpSel::to_bits(val)
        }
    }
}
