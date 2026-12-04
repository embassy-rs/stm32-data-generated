#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "PWR register block."]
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
    #[doc = "PWR status register 1."]
    #[inline(always)]
    pub const fn sr1(self) -> crate::common::Reg<regs::Sr1, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "PWR control status register 1."]
    #[inline(always)]
    pub const fn csr1(self) -> crate::common::Reg<regs::Csr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "PWR control status register 2."]
    #[inline(always)]
    pub const fn csr2(self) -> crate::common::Reg<regs::Csr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "PWR CPU control status register 3."]
    #[inline(always)]
    pub const fn csr3(self) -> crate::common::Reg<regs::Csr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "PWR control status register 4."]
    #[inline(always)]
    pub const fn csr4(self) -> crate::common::Reg<regs::Csr4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "PWR wakeup clear register."]
    #[inline(always)]
    pub const fn wkupcr(self) -> crate::common::Reg<regs::Wkupcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "PWR wakeup flag register."]
    #[inline(always)]
    pub const fn wkupfr(self) -> crate::common::Reg<regs::Wkupfr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "PWR wakeup enable and polarity register."]
    #[inline(always)]
    pub const fn wkupepr(self) -> crate::common::Reg<regs::Wkupepr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "PWR USB Type-C and power delivery register."]
    #[inline(always)]
    pub const fn ucpdr(self) -> crate::common::Reg<regs::Ucpdr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "PWR apply pull register."]
    #[inline(always)]
    pub const fn apcr(self) -> crate::common::Reg<regs::Apcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "PWR I3C pull-up control register."]
    #[inline(always)]
    pub const fn i3cpucr(self) -> crate::common::Reg<regs::I3cpucr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "PWR XSPI pull-up control register."]
    #[inline(always)]
    pub const fn xspipucr(self) -> crate::common::Reg<regs::Xspipucr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "PWR XSPI pull-down control register."]
    #[inline(always)]
    pub const fn xspipdcr(self) -> crate::common::Reg<regs::Xspipdcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
}
pub mod regs {
    #[doc = "PWR apply pull register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Apcr(pub u32);
    impl Apcr {
        #[doc = "Apply pull-up and pull-down configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn apc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Apply pull-up and pull-down configuration."]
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
    #[doc = "PWR control register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr1(pub u32);
    impl Cr1 {
        #[doc = "System Stop mode voltage scaling selection."]
        #[must_use]
        #[inline(always)]
        pub const fn svos(&self) -> super::vals::Svos {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Svos::from_bits(val as u8)
        }
        #[doc = "System Stop mode voltage scaling selection."]
        #[inline(always)]
        pub const fn set_svos(&mut self, val: super::vals::Svos) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "Programmable voltage detector enable."]
        #[must_use]
        #[inline(always)]
        pub const fn pvde(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Programmable voltage detector enable."]
        #[inline(always)]
        pub const fn set_pvde(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Programmable voltage detector level selection."]
        #[must_use]
        #[inline(always)]
        pub const fn pls(&self) -> super::vals::Pls {
            let val = (self.0 >> 5usize) & 0x07;
            super::vals::Pls::from_bits(val as u8)
        }
        #[doc = "Programmable voltage detector level selection."]
        #[inline(always)]
        pub const fn set_pls(&mut self, val: super::vals::Pls) {
            self.0 = (self.0 & !(0x07 << 5usize)) | (((val.to_bits() as u32) & 0x07) << 5usize);
        }
        #[doc = "Disable backup domain write protection."]
        #[must_use]
        #[inline(always)]
        pub const fn dbp(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Disable backup domain write protection."]
        #[inline(always)]
        pub const fn set_dbp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Flash low-power mode in Stop mode."]
        #[must_use]
        #[inline(always)]
        pub const fn flps(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Flash low-power mode in Stop mode."]
        #[inline(always)]
        pub const fn set_flps(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Analog switch VBoost control."]
        #[must_use]
        #[inline(always)]
        pub const fn booste(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Analog switch VBoost control."]
        #[inline(always)]
        pub const fn set_booste(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Analog voltage ready."]
        #[must_use]
        #[inline(always)]
        pub const fn avdready(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Analog voltage ready."]
        #[inline(always)]
        pub const fn set_avdready(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Peripheral voltage monitor on VDDA enable."]
        #[must_use]
        #[inline(always)]
        pub const fn avden(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Peripheral voltage monitor on VDDA enable."]
        #[inline(always)]
        pub const fn set_avden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Analog voltage detector level selection."]
        #[must_use]
        #[inline(always)]
        pub const fn als(&self) -> super::vals::Als {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Als::from_bits(val as u8)
        }
        #[doc = "Analog voltage detector level selection."]
        #[inline(always)]
        pub const fn set_als(&mut self, val: super::vals::Als) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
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
                .field("svos", &self.svos())
                .field("pvde", &self.pvde())
                .field("pls", &self.pls())
                .field("dbp", &self.dbp())
                .field("flps", &self.flps())
                .field("booste", &self.booste())
                .field("avdready", &self.avdready())
                .field("avden", &self.avden())
                .field("als", &self.als())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr1 {{ svos: {:?}, pvde: {=bool:?}, pls: {:?}, dbp: {=bool:?}, flps: {=bool:?}, booste: {=bool:?}, avdready: {=bool:?}, avden: {=bool:?}, als: {:?} }}",
                self.svos(),
                self.pvde(),
                self.pls(),
                self.dbp(),
                self.flps(),
                self.booste(),
                self.avdready(),
                self.avden(),
                self.als()
            )
        }
    }
    #[doc = "PWR control status register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csr1(pub u32);
    impl Csr1 {
        #[doc = "Backup regulator enable."]
        #[must_use]
        #[inline(always)]
        pub const fn bren(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Backup regulator enable."]
        #[inline(always)]
        pub const fn set_bren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "V_BAT and temperature monitoring enable."]
        #[must_use]
        #[inline(always)]
        pub const fn monen(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "V_BAT and temperature monitoring enable."]
        #[inline(always)]
        pub const fn set_monen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Backup regulator ready."]
        #[must_use]
        #[inline(always)]
        pub const fn brrdy(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Backup regulator ready."]
        #[inline(always)]
        pub const fn set_brrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "V_BAT level monitoring versus low threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn vbatl(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "V_BAT level monitoring versus low threshold."]
        #[inline(always)]
        pub const fn set_vbatl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "V_BAT level monitoring versus high threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn vbath(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "V_BAT level monitoring versus high threshold."]
        #[inline(always)]
        pub const fn set_vbath(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Temperature level monitoring versus low threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn templ(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Temperature level monitoring versus low threshold."]
        #[inline(always)]
        pub const fn set_templ(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Temperature level monitoring versus high threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn temph(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Temperature level monitoring versus high threshold."]
        #[inline(always)]
        pub const fn set_temph(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
    }
    impl Default for Csr1 {
        #[inline(always)]
        fn default() -> Csr1 {
            Csr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csr1")
                .field("bren", &self.bren())
                .field("monen", &self.monen())
                .field("brrdy", &self.brrdy())
                .field("vbatl", &self.vbatl())
                .field("vbath", &self.vbath())
                .field("templ", &self.templ())
                .field("temph", &self.temph())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csr1 {{ bren: {=bool:?}, monen: {=bool:?}, brrdy: {=bool:?}, vbatl: {=bool:?}, vbath: {=bool:?}, templ: {=bool:?}, temph: {=bool:?} }}",
                self.bren(),
                self.monen(),
                self.brrdy(),
                self.vbatl(),
                self.vbath(),
                self.templ(),
                self.temph()
            )
        }
    }
    #[doc = "PWR control status register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csr2(pub u32);
    impl Csr2 {
        #[doc = "Power management unit bypass."]
        #[must_use]
        #[inline(always)]
        pub const fn bypass(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Power management unit bypass."]
        #[inline(always)]
        pub const fn set_bypass(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Integrated low drop-out regulator enable (read only)."]
        #[must_use]
        #[inline(always)]
        pub const fn ldoen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Integrated low drop-out regulator enable (read only)."]
        #[inline(always)]
        pub const fn set_ldoen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Integrated SMPS step-down converter enable (read only)."]
        #[must_use]
        #[inline(always)]
        pub const fn smpsen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Integrated SMPS step-down converter enable (read only)."]
        #[inline(always)]
        pub const fn set_smpsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "VBAT charging enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vbe(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "VBAT charging enable."]
        #[inline(always)]
        pub const fn set_vbe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "VBAT charging resistor selection."]
        #[must_use]
        #[inline(always)]
        pub const fn vbrs(&self) -> super::vals::Vbrs {
            let val = (self.0 >> 9usize) & 0x01;
            super::vals::Vbrs::from_bits(val as u8)
        }
        #[doc = "VBAT charging resistor selection."]
        #[inline(always)]
        pub const fn set_vbrs(&mut self, val: super::vals::Vbrs) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
        }
        #[doc = "Integrated SMPS step-down converter supply ready."]
        #[must_use]
        #[inline(always)]
        pub const fn sdrdy(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Integrated SMPS step-down converter supply ready."]
        #[inline(always)]
        pub const fn set_sdrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Csr2 {
        #[inline(always)]
        fn default() -> Csr2 {
            Csr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csr2")
                .field("bypass", &self.bypass())
                .field("ldoen", &self.ldoen())
                .field("smpsen", &self.smpsen())
                .field("vbe", &self.vbe())
                .field("vbrs", &self.vbrs())
                .field("sdrdy", &self.sdrdy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csr2 {{ bypass: {=bool:?}, ldoen: {=bool:?}, smpsen: {=bool:?}, vbe: {=bool:?}, vbrs: {:?}, sdrdy: {=bool:?} }}",
                self.bypass(),
                self.ldoen(),
                self.smpsen(),
                self.vbe(),
                self.vbrs(),
                self.sdrdy()
            )
        }
    }
    #[doc = "PWR CPU control status register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csr3(pub u32);
    impl Csr3 {
        #[doc = "Power-down Deepsleep."]
        #[must_use]
        #[inline(always)]
        pub const fn pdds(&self) -> super::vals::Pdds {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Pdds::from_bits(val as u8)
        }
        #[doc = "Power-down Deepsleep."]
        #[inline(always)]
        pub const fn set_pdds(&mut self, val: super::vals::Pdds) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "Clear Standby and Stop flags (always read as 0)."]
        #[must_use]
        #[inline(always)]
        pub const fn cssf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Clear Standby and Stop flags (always read as 0)."]
        #[inline(always)]
        pub const fn set_cssf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Stop flag."]
        #[must_use]
        #[inline(always)]
        pub const fn stopf(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Stop flag."]
        #[inline(always)]
        pub const fn set_stopf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "System Standby flag."]
        #[must_use]
        #[inline(always)]
        pub const fn sbf(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "System Standby flag."]
        #[inline(always)]
        pub const fn set_sbf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
    }
    impl Default for Csr3 {
        #[inline(always)]
        fn default() -> Csr3 {
            Csr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csr3")
                .field("pdds", &self.pdds())
                .field("cssf", &self.cssf())
                .field("stopf", &self.stopf())
                .field("sbf", &self.sbf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csr3 {{ pdds: {:?}, cssf: {=bool:?}, stopf: {=bool:?}, sbf: {=bool:?} }}",
                self.pdds(),
                self.cssf(),
                self.stopf(),
                self.sbf()
            )
        }
    }
    #[doc = "PWR control status register 4."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csr4(pub u32);
    impl Csr4 {
        #[doc = "Voltage scaling selection according to performance."]
        #[must_use]
        #[inline(always)]
        pub const fn vos(&self) -> super::vals::Vos {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Vos::from_bits(val as u8)
        }
        #[doc = "Voltage scaling selection according to performance."]
        #[inline(always)]
        pub const fn set_vos(&mut self, val: super::vals::Vos) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "VOS ready bit for V_CORE voltage scaling output selection."]
        #[must_use]
        #[inline(always)]
        pub const fn vosrdy(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "VOS ready bit for V_CORE voltage scaling output selection."]
        #[inline(always)]
        pub const fn set_vosrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Csr4 {
        #[inline(always)]
        fn default() -> Csr4 {
            Csr4(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csr4 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csr4")
                .field("vos", &self.vos())
                .field("vosrdy", &self.vosrdy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csr4 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Csr4 {{ vos: {:?}, vosrdy: {=bool:?} }}", self.vos(), self.vosrdy())
        }
    }
    #[doc = "PWR I3C pull-up control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct I3cpucr(pub u32);
    impl I3cpucr {
        #[doc = "Port PA15 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpa15_pu(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Port PA15 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpa15_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Port PB3 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpb3_pu(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Port PB3 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpb3_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Port PB4 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpb4_pu(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Port PB4 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpb4_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Port PB8 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpb8_pu(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Port PB8 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpb8_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Port PB9 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpb9_pu(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Port PB9 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpb9_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Port PC8 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpc8_pu(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Port PC8 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpc8_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Port PC9 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpc9_pu(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Port PC9 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpc9_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Port PD0 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpd0_pu(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Port PD0 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpd0_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Port PD1 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpd1_pu(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Port PD1 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpd1_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Port PD6 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpd6_pu(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Port PD6 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpd6_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Port PD7 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpd7_pu(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Port PD7 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpd7_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Port PE5 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpe5_pu(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Port PE5 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpe5_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Port PE6 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpe6_pu(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Port PE6 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpe6_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Port PG13 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpg13_pu(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Port PG13 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpg13_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Port PG14 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpg14_pu(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Port PG14 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpg14_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Port PH11 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cph11_pu(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Port PH11 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cph11_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Port PH12 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cph12_pu(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Port PH12 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cph12_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Port PI2 I3C pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn i3cpi2_pu(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Port PI2 I3C pull-up bit."]
        #[inline(always)]
        pub const fn set_i3cpi2_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
    }
    impl Default for I3cpucr {
        #[inline(always)]
        fn default() -> I3cpucr {
            I3cpucr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for I3cpucr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("I3cpucr")
                .field("i3cpa15_pu", &self.i3cpa15_pu())
                .field("i3cpb3_pu", &self.i3cpb3_pu())
                .field("i3cpb4_pu", &self.i3cpb4_pu())
                .field("i3cpb8_pu", &self.i3cpb8_pu())
                .field("i3cpb9_pu", &self.i3cpb9_pu())
                .field("i3cpc8_pu", &self.i3cpc8_pu())
                .field("i3cpc9_pu", &self.i3cpc9_pu())
                .field("i3cpd0_pu", &self.i3cpd0_pu())
                .field("i3cpd1_pu", &self.i3cpd1_pu())
                .field("i3cpd6_pu", &self.i3cpd6_pu())
                .field("i3cpd7_pu", &self.i3cpd7_pu())
                .field("i3cpe5_pu", &self.i3cpe5_pu())
                .field("i3cpe6_pu", &self.i3cpe6_pu())
                .field("i3cpg13_pu", &self.i3cpg13_pu())
                .field("i3cpg14_pu", &self.i3cpg14_pu())
                .field("i3cph11_pu", &self.i3cph11_pu())
                .field("i3cph12_pu", &self.i3cph12_pu())
                .field("i3cpi2_pu", &self.i3cpi2_pu())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for I3cpucr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "I3cpucr {{ i3cpa15_pu: {=bool:?}, i3cpb3_pu: {=bool:?}, i3cpb4_pu: {=bool:?}, i3cpb8_pu: {=bool:?}, i3cpb9_pu: {=bool:?}, i3cpc8_pu: {=bool:?}, i3cpc9_pu: {=bool:?}, i3cpd0_pu: {=bool:?}, i3cpd1_pu: {=bool:?}, i3cpd6_pu: {=bool:?}, i3cpd7_pu: {=bool:?}, i3cpe5_pu: {=bool:?}, i3cpe6_pu: {=bool:?}, i3cpg13_pu: {=bool:?}, i3cpg14_pu: {=bool:?}, i3cph11_pu: {=bool:?}, i3cph12_pu: {=bool:?}, i3cpi2_pu: {=bool:?} }}",
                self.i3cpa15_pu(),
                self.i3cpb3_pu(),
                self.i3cpb4_pu(),
                self.i3cpb8_pu(),
                self.i3cpb9_pu(),
                self.i3cpc8_pu(),
                self.i3cpc9_pu(),
                self.i3cpd0_pu(),
                self.i3cpd1_pu(),
                self.i3cpd6_pu(),
                self.i3cpd7_pu(),
                self.i3cpe5_pu(),
                self.i3cpe6_pu(),
                self.i3cpg13_pu(),
                self.i3cpg14_pu(),
                self.i3cph11_pu(),
                self.i3cph12_pu(),
                self.i3cpi2_pu()
            )
        }
    }
    #[doc = "PWR status register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr1(pub u32);
    impl Sr1 {
        #[doc = "VOS currently applied for V_CORE voltage scaling selection."]
        #[must_use]
        #[inline(always)]
        pub const fn actvos(&self) -> super::vals::Vos {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Vos::from_bits(val as u8)
        }
        #[doc = "VOS currently applied for V_CORE voltage scaling selection."]
        #[inline(always)]
        pub const fn set_actvos(&mut self, val: super::vals::Vos) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Voltage levels ready bit for currently used ACTVOS."]
        #[must_use]
        #[inline(always)]
        pub const fn actvosrdy(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Voltage levels ready bit for currently used ACTVOS."]
        #[inline(always)]
        pub const fn set_actvosrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Programmable voltage detect output."]
        #[must_use]
        #[inline(always)]
        pub const fn pvdo(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Programmable voltage detect output."]
        #[inline(always)]
        pub const fn set_pvdo(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Analog voltage detector output on VDDA."]
        #[must_use]
        #[inline(always)]
        pub const fn avdo(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Analog voltage detector output on VDDA."]
        #[inline(always)]
        pub const fn set_avdo(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Sr1 {
        #[inline(always)]
        fn default() -> Sr1 {
            Sr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sr1")
                .field("actvos", &self.actvos())
                .field("actvosrdy", &self.actvosrdy())
                .field("pvdo", &self.pvdo())
                .field("avdo", &self.avdo())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr1 {{ actvos: {:?}, actvosrdy: {=bool:?}, pvdo: {=bool:?}, avdo: {=bool:?} }}",
                self.actvos(),
                self.actvosrdy(),
                self.pvdo(),
                self.avdo()
            )
        }
    }
    #[doc = "PWR USB Type-C and power delivery register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ucpdr(pub u32);
    impl Ucpdr {
        #[doc = "UCPD dead battery disable."]
        #[must_use]
        #[inline(always)]
        pub const fn ucpd_dbdis(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "UCPD dead battery disable."]
        #[inline(always)]
        pub const fn set_ucpd_dbdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "UCPD Standby mode."]
        #[must_use]
        #[inline(always)]
        pub const fn ucpd_stby(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "UCPD Standby mode."]
        #[inline(always)]
        pub const fn set_ucpd_stby(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Ucpdr {
        #[inline(always)]
        fn default() -> Ucpdr {
            Ucpdr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ucpdr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ucpdr")
                .field("ucpd_dbdis", &self.ucpd_dbdis())
                .field("ucpd_stby", &self.ucpd_stby())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ucpdr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ucpdr {{ ucpd_dbdis: {=bool:?}, ucpd_stby: {=bool:?} }}",
                self.ucpd_dbdis(),
                self.ucpd_stby()
            )
        }
    }
    #[doc = "PWR wakeup clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wkupcr(pub u32);
    impl Wkupcr {
        #[doc = "Clear wakeup pin flag for WKUPn."]
        #[must_use]
        #[inline(always)]
        pub const fn wkupc(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear wakeup pin flag for WKUPn."]
        #[inline(always)]
        pub const fn set_wkupc(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Wkupcr {
        #[inline(always)]
        fn default() -> Wkupcr {
            Wkupcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wkupcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wkupcr")
                .field("wkupc[0]", &self.wkupc(0usize))
                .field("wkupc[1]", &self.wkupc(1usize))
                .field("wkupc[2]", &self.wkupc(2usize))
                .field("wkupc[3]", &self.wkupc(3usize))
                .field("wkupc[4]", &self.wkupc(4usize))
                .field("wkupc[5]", &self.wkupc(5usize))
                .field("wkupc[6]", &self.wkupc(6usize))
                .field("wkupc[7]", &self.wkupc(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wkupcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wkupcr {{ wkupc[0]: {=bool:?}, wkupc[1]: {=bool:?}, wkupc[2]: {=bool:?}, wkupc[3]: {=bool:?}, wkupc[4]: {=bool:?}, wkupc[5]: {=bool:?}, wkupc[6]: {=bool:?}, wkupc[7]: {=bool:?} }}",
                self.wkupc(0usize),
                self.wkupc(1usize),
                self.wkupc(2usize),
                self.wkupc(3usize),
                self.wkupc(4usize),
                self.wkupc(5usize),
                self.wkupc(6usize),
                self.wkupc(7usize)
            )
        }
    }
    #[doc = "PWR wakeup enable and polarity register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wkupepr(pub u32);
    impl Wkupepr {
        #[doc = "Enable wakeup pin WKUPn."]
        #[must_use]
        #[inline(always)]
        pub const fn wkupen(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Enable wakeup pin WKUPn."]
        #[inline(always)]
        pub const fn set_wkupen(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Wakeup pin polarity bit for WKUPn."]
        #[must_use]
        #[inline(always)]
        pub const fn wkupp(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 8usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Wakeup pin polarity bit for WKUPn."]
        #[inline(always)]
        pub const fn set_wkupp(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 8usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Wakeup pin pull configuration for WKUPn."]
        #[must_use]
        #[inline(always)]
        pub const fn wkuppupd(&self, n: usize) -> super::vals::Wkuppupd {
            assert!(n < 8usize);
            let offs = 16usize + n * 2usize;
            let val = (self.0 >> offs) & 0x03;
            super::vals::Wkuppupd::from_bits(val as u8)
        }
        #[doc = "Wakeup pin pull configuration for WKUPn."]
        #[inline(always)]
        pub const fn set_wkuppupd(&mut self, n: usize, val: super::vals::Wkuppupd) {
            assert!(n < 8usize);
            let offs = 16usize + n * 2usize;
            self.0 = (self.0 & !(0x03 << offs)) | (((val.to_bits() as u32) & 0x03) << offs);
        }
    }
    impl Default for Wkupepr {
        #[inline(always)]
        fn default() -> Wkupepr {
            Wkupepr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wkupepr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wkupepr")
                .field("wkupen[0]", &self.wkupen(0usize))
                .field("wkupen[1]", &self.wkupen(1usize))
                .field("wkupen[2]", &self.wkupen(2usize))
                .field("wkupen[3]", &self.wkupen(3usize))
                .field("wkupen[4]", &self.wkupen(4usize))
                .field("wkupen[5]", &self.wkupen(5usize))
                .field("wkupen[6]", &self.wkupen(6usize))
                .field("wkupen[7]", &self.wkupen(7usize))
                .field("wkupp[0]", &self.wkupp(0usize))
                .field("wkupp[1]", &self.wkupp(1usize))
                .field("wkupp[2]", &self.wkupp(2usize))
                .field("wkupp[3]", &self.wkupp(3usize))
                .field("wkupp[4]", &self.wkupp(4usize))
                .field("wkupp[5]", &self.wkupp(5usize))
                .field("wkupp[6]", &self.wkupp(6usize))
                .field("wkupp[7]", &self.wkupp(7usize))
                .field("wkuppupd[0]", &self.wkuppupd(0usize))
                .field("wkuppupd[1]", &self.wkuppupd(1usize))
                .field("wkuppupd[2]", &self.wkuppupd(2usize))
                .field("wkuppupd[3]", &self.wkuppupd(3usize))
                .field("wkuppupd[4]", &self.wkuppupd(4usize))
                .field("wkuppupd[5]", &self.wkuppupd(5usize))
                .field("wkuppupd[6]", &self.wkuppupd(6usize))
                .field("wkuppupd[7]", &self.wkuppupd(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wkupepr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wkupepr {{ wkupen[0]: {=bool:?}, wkupen[1]: {=bool:?}, wkupen[2]: {=bool:?}, wkupen[3]: {=bool:?}, wkupen[4]: {=bool:?}, wkupen[5]: {=bool:?}, wkupen[6]: {=bool:?}, wkupen[7]: {=bool:?}, wkupp[0]: {=bool:?}, wkupp[1]: {=bool:?}, wkupp[2]: {=bool:?}, wkupp[3]: {=bool:?}, wkupp[4]: {=bool:?}, wkupp[5]: {=bool:?}, wkupp[6]: {=bool:?}, wkupp[7]: {=bool:?}, wkuppupd[0]: {:?}, wkuppupd[1]: {:?}, wkuppupd[2]: {:?}, wkuppupd[3]: {:?}, wkuppupd[4]: {:?}, wkuppupd[5]: {:?}, wkuppupd[6]: {:?}, wkuppupd[7]: {:?} }}",
                self.wkupen(0usize),
                self.wkupen(1usize),
                self.wkupen(2usize),
                self.wkupen(3usize),
                self.wkupen(4usize),
                self.wkupen(5usize),
                self.wkupen(6usize),
                self.wkupen(7usize),
                self.wkupp(0usize),
                self.wkupp(1usize),
                self.wkupp(2usize),
                self.wkupp(3usize),
                self.wkupp(4usize),
                self.wkupp(5usize),
                self.wkupp(6usize),
                self.wkupp(7usize),
                self.wkuppupd(0usize),
                self.wkuppupd(1usize),
                self.wkuppupd(2usize),
                self.wkuppupd(3usize),
                self.wkuppupd(4usize),
                self.wkuppupd(5usize),
                self.wkuppupd(6usize),
                self.wkuppupd(7usize)
            )
        }
    }
    #[doc = "PWR wakeup flag register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wkupfr(pub u32);
    impl Wkupfr {
        #[doc = "Wakeup pin WKUPn flag."]
        #[must_use]
        #[inline(always)]
        pub const fn wkupf(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Wakeup pin WKUPn flag."]
        #[inline(always)]
        pub const fn set_wkupf(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Wkupfr {
        #[inline(always)]
        fn default() -> Wkupfr {
            Wkupfr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wkupfr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wkupfr")
                .field("wkupf[0]", &self.wkupf(0usize))
                .field("wkupf[1]", &self.wkupf(1usize))
                .field("wkupf[2]", &self.wkupf(2usize))
                .field("wkupf[3]", &self.wkupf(3usize))
                .field("wkupf[4]", &self.wkupf(4usize))
                .field("wkupf[5]", &self.wkupf(5usize))
                .field("wkupf[6]", &self.wkupf(6usize))
                .field("wkupf[7]", &self.wkupf(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wkupfr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wkupfr {{ wkupf[0]: {=bool:?}, wkupf[1]: {=bool:?}, wkupf[2]: {=bool:?}, wkupf[3]: {=bool:?}, wkupf[4]: {=bool:?}, wkupf[5]: {=bool:?}, wkupf[6]: {=bool:?}, wkupf[7]: {=bool:?} }}",
                self.wkupf(0usize),
                self.wkupf(1usize),
                self.wkupf(2usize),
                self.wkupf(3usize),
                self.wkupf(4usize),
                self.wkupf(5usize),
                self.wkupf(6usize),
                self.wkupf(7usize)
            )
        }
    }
    #[doc = "PWR XSPI pull-down control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Xspipdcr(pub u32);
    impl Xspipdcr {
        #[doc = "Port PG10 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipg10_pd(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Port PG10 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspipg10_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Port PD3 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipd3_pd(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Port PD3 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspipd3_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Port PD2 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipd2_pd(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Port PD2 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspipd2_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Port PD1 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipd1_pd(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Port PD1 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspipd1_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Port PD0 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipd0_pd(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Port PD0 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspipd0_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Port PB2 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipb2_pd(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Port PB2 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspipb2_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Port PB1 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipb1_pd(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Port PB1 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspipb1_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Port PA5 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipa5_pd(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Port PA5 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspipa5_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Port PA4 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipa4_pd(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Port PA4 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspipa4_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Port PA3 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipa3_pd(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Port PA3 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspipa3_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Port PA2 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipa2_pd(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Port PA2 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspipa2_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Port PA0 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipa0_pd(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Port PA0 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspipa0_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Port PF2 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipf2_pd(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Port PF2 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspipf2_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Port PH1 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspiph1_pd(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Port PH1 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspiph1_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Port PH0 XSPI pull-down bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspiph0_pd(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Port PH0 XSPI pull-down bit."]
        #[inline(always)]
        pub const fn set_xspiph0_pd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Xspipdcr {
        #[inline(always)]
        fn default() -> Xspipdcr {
            Xspipdcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Xspipdcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Xspipdcr")
                .field("xspipg10_pd", &self.xspipg10_pd())
                .field("xspipd3_pd", &self.xspipd3_pd())
                .field("xspipd2_pd", &self.xspipd2_pd())
                .field("xspipd1_pd", &self.xspipd1_pd())
                .field("xspipd0_pd", &self.xspipd0_pd())
                .field("xspipb2_pd", &self.xspipb2_pd())
                .field("xspipb1_pd", &self.xspipb1_pd())
                .field("xspipa5_pd", &self.xspipa5_pd())
                .field("xspipa4_pd", &self.xspipa4_pd())
                .field("xspipa3_pd", &self.xspipa3_pd())
                .field("xspipa2_pd", &self.xspipa2_pd())
                .field("xspipa0_pd", &self.xspipa0_pd())
                .field("xspipf2_pd", &self.xspipf2_pd())
                .field("xspiph1_pd", &self.xspiph1_pd())
                .field("xspiph0_pd", &self.xspiph0_pd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Xspipdcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Xspipdcr {{ xspipg10_pd: {=bool:?}, xspipd3_pd: {=bool:?}, xspipd2_pd: {=bool:?}, xspipd1_pd: {=bool:?}, xspipd0_pd: {=bool:?}, xspipb2_pd: {=bool:?}, xspipb1_pd: {=bool:?}, xspipa5_pd: {=bool:?}, xspipa4_pd: {=bool:?}, xspipa3_pd: {=bool:?}, xspipa2_pd: {=bool:?}, xspipa0_pd: {=bool:?}, xspipf2_pd: {=bool:?}, xspiph1_pd: {=bool:?}, xspiph0_pd: {=bool:?} }}",
                self.xspipg10_pd(),
                self.xspipd3_pd(),
                self.xspipd2_pd(),
                self.xspipd1_pd(),
                self.xspipd0_pd(),
                self.xspipb2_pd(),
                self.xspipb1_pd(),
                self.xspipa5_pd(),
                self.xspipa4_pd(),
                self.xspipa3_pd(),
                self.xspipa2_pd(),
                self.xspipa0_pd(),
                self.xspipf2_pd(),
                self.xspiph1_pd(),
                self.xspiph0_pd()
            )
        }
    }
    #[doc = "PWR XSPI pull-up control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Xspipucr(pub u32);
    impl Xspipucr {
        #[doc = "Port PG10 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipg10_pu(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Port PG10 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspipg10_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Port PD3 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipd3_pu(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Port PD3 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspipd3_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Port PD2 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipd2_pu(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Port PD2 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspipd2_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Port PD1 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipd1_pu(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Port PD1 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspipd1_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Port PD0 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipd0_pu(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Port PD0 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspipd0_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Port PB2 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipb2_pu(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Port PB2 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspipb2_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Port PB1 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipb1_pu(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Port PB1 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspipb1_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Port PA5 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipa5_pu(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Port PA5 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspipa5_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Port PA4 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipa4_pu(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Port PA4 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspipa4_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Port PA3 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipa3_pu(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Port PA3 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspipa3_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Port PA2 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipa2_pu(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Port PA2 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspipa2_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Port PA0 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipa0_pu(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Port PA0 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspipa0_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Port PF2 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspipf2_pu(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Port PF2 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspipf2_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Port PH1 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspiph1_pu(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Port PH1 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspiph1_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Port PH0 XSPI pull-up bit."]
        #[must_use]
        #[inline(always)]
        pub const fn xspiph0_pu(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Port PH0 XSPI pull-up bit."]
        #[inline(always)]
        pub const fn set_xspiph0_pu(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Xspipucr {
        #[inline(always)]
        fn default() -> Xspipucr {
            Xspipucr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Xspipucr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Xspipucr")
                .field("xspipg10_pu", &self.xspipg10_pu())
                .field("xspipd3_pu", &self.xspipd3_pu())
                .field("xspipd2_pu", &self.xspipd2_pu())
                .field("xspipd1_pu", &self.xspipd1_pu())
                .field("xspipd0_pu", &self.xspipd0_pu())
                .field("xspipb2_pu", &self.xspipb2_pu())
                .field("xspipb1_pu", &self.xspipb1_pu())
                .field("xspipa5_pu", &self.xspipa5_pu())
                .field("xspipa4_pu", &self.xspipa4_pu())
                .field("xspipa3_pu", &self.xspipa3_pu())
                .field("xspipa2_pu", &self.xspipa2_pu())
                .field("xspipa0_pu", &self.xspipa0_pu())
                .field("xspipf2_pu", &self.xspipf2_pu())
                .field("xspiph1_pu", &self.xspiph1_pu())
                .field("xspiph0_pu", &self.xspiph0_pu())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Xspipucr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Xspipucr {{ xspipg10_pu: {=bool:?}, xspipd3_pu: {=bool:?}, xspipd2_pu: {=bool:?}, xspipd1_pu: {=bool:?}, xspipd0_pu: {=bool:?}, xspipb2_pu: {=bool:?}, xspipb1_pu: {=bool:?}, xspipa5_pu: {=bool:?}, xspipa4_pu: {=bool:?}, xspipa3_pu: {=bool:?}, xspipa2_pu: {=bool:?}, xspipa0_pu: {=bool:?}, xspipf2_pu: {=bool:?}, xspiph1_pu: {=bool:?}, xspiph0_pu: {=bool:?} }}",
                self.xspipg10_pu(),
                self.xspipd3_pu(),
                self.xspipd2_pu(),
                self.xspipd1_pu(),
                self.xspipd0_pu(),
                self.xspipb2_pu(),
                self.xspipb1_pu(),
                self.xspipa5_pu(),
                self.xspipa4_pu(),
                self.xspipa3_pu(),
                self.xspipa2_pu(),
                self.xspipa0_pu(),
                self.xspipf2_pu(),
                self.xspiph1_pu(),
                self.xspiph0_pu()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Als {
        #[doc = "AVD level 1."]
        Level1 = 0x0,
        #[doc = "AVD level 2."]
        Level2 = 0x01,
        #[doc = "AVD level 3."]
        Level3 = 0x02,
        #[doc = "AVD level 4."]
        Level4 = 0x03,
    }
    impl Als {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Als {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Als {
        #[inline(always)]
        fn from(val: u8) -> Als {
            Als::from_bits(val)
        }
    }
    impl From<Als> for u8 {
        #[inline(always)]
        fn from(val: Als) -> u8 {
            Als::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pdds {
        #[doc = "Stop mode when device enters Deepsleep."]
        StopMode = 0x0,
        #[doc = "Standby mode when device enters Deepsleep."]
        StandbyMode = 0x01,
    }
    impl Pdds {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pdds {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pdds {
        #[inline(always)]
        fn from(val: u8) -> Pdds {
            Pdds::from_bits(val)
        }
    }
    impl From<Pdds> for u8 {
        #[inline(always)]
        fn from(val: Pdds) -> u8 {
            Pdds::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pls {
        #[doc = "PVD level 1."]
        Level1 = 0x0,
        #[doc = "PVD level 2."]
        Level2 = 0x01,
        #[doc = "PVD level 3."]
        Level3 = 0x02,
        #[doc = "PVD level 4."]
        Level4 = 0x03,
        #[doc = "PVD level 5."]
        Level5 = 0x04,
        #[doc = "PVD level 6."]
        Level6 = 0x05,
        #[doc = "PVD level 7."]
        Level7 = 0x06,
        #[doc = "External voltage level on PVD_IN pin, compared to internal VREFINT level."]
        External = 0x07,
    }
    impl Pls {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pls {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pls {
        #[inline(always)]
        fn from(val: u8) -> Pls {
            Pls::from_bits(val)
        }
    }
    impl From<Pls> for u8 {
        #[inline(always)]
        fn from(val: Pls) -> u8 {
            Pls::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Svos {
        #[doc = "SVOS Low."]
        Low = 0x0,
        #[doc = "SVOS High (default)."]
        High = 0x01,
    }
    impl Svos {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Svos {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Svos {
        #[inline(always)]
        fn from(val: u8) -> Svos {
            Svos::from_bits(val)
        }
    }
    impl From<Svos> for u8 {
        #[inline(always)]
        fn from(val: Svos) -> u8 {
            Svos::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Vbrs {
        #[doc = "Charge VBAT through a 5 kOhm resistor."]
        R5kOhm = 0x0,
        #[doc = "Charge VBAT through a 1.5 kOhm resistor."]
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
    pub enum Vos {
        _RESERVED_0 = 0x0,
        #[doc = "VOS2 (lowest power)."]
        Scale2 = 0x01,
        #[doc = "VOS1 (default)."]
        Scale1 = 0x02,
        #[doc = "VOS0 (highest frequency)."]
        Scale0 = 0x03,
    }
    impl Vos {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Vos {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Vos {
        #[inline(always)]
        fn from(val: u8) -> Vos {
            Vos::from_bits(val)
        }
    }
    impl From<Vos> for u8 {
        #[inline(always)]
        fn from(val: Vos) -> u8 {
            Vos::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Wkuppupd {
        #[doc = "No pull."]
        NoPull = 0x0,
        #[doc = "Pull-up."]
        PullUp = 0x01,
        #[doc = "Pull-down."]
        PullDown = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Wkuppupd {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Wkuppupd {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Wkuppupd {
        #[inline(always)]
        fn from(val: u8) -> Wkuppupd {
            Wkuppupd::from_bits(val)
        }
    }
    impl From<Wkuppupd> for u8 {
        #[inline(always)]
        fn from(val: Wkuppupd) -> u8 {
            Wkuppupd::to_bits(val)
        }
    }
}
