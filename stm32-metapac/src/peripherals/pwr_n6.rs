#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Power control."]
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
    #[doc = "PWR control register 4."]
    #[inline(always)]
    pub const fn cr4(self) -> crate::common::Reg<regs::Cr4, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "PWR voltage scaling control register."]
    #[inline(always)]
    pub const fn voscr(self) -> crate::common::Reg<regs::Voscr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "PWR backup domain control register 1."]
    #[inline(always)]
    pub const fn bdcr1(self) -> crate::common::Reg<regs::Bdcr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "PWR backup domain control register 2."]
    #[inline(always)]
    pub const fn bdcr2(self) -> crate::common::Reg<regs::Bdcr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "PWR disable backup protection control register."]
    #[inline(always)]
    pub const fn dbpcr(self) -> crate::common::Reg<regs::Dbpcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "PWR CPU control register."]
    #[inline(always)]
    pub const fn cpucr(self) -> crate::common::Reg<regs::Cpucr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "PWR supply voltage monitoring control register 1."]
    #[inline(always)]
    pub const fn svmcr1(self) -> crate::common::Reg<regs::Svmcr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "PWR supply voltage monitoring control register 2."]
    #[inline(always)]
    pub const fn svmcr2(self) -> crate::common::Reg<regs::Svmcr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "PWR supply voltage monitoring control register 3."]
    #[inline(always)]
    pub const fn svmcr3(self) -> crate::common::Reg<regs::Svmcr3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "PWR wake-up clear register."]
    #[inline(always)]
    pub const fn wkupcr(self) -> crate::common::Reg<regs::Wkupcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "PWR wake-up status register."]
    #[inline(always)]
    pub const fn wkupsr(self) -> crate::common::Reg<regs::Wkupsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "PWR wake-up enable and polarity register."]
    #[inline(always)]
    pub const fn wkupepr(self) -> crate::common::Reg<regs::Wkupepr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "PWR security configuration register."]
    #[inline(always)]
    pub const fn seccfgr(self) -> crate::common::Reg<regs::Seccfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x70usize) as _) }
    }
    #[doc = "PWR privilege configuration register."]
    #[inline(always)]
    pub const fn privcfgr(self) -> crate::common::Reg<regs::Privcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x74usize) as _) }
    }
}
pub mod regs {
    #[doc = "PWR backup domain control register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bdcr1(pub u32);
    impl Bdcr1 {
        #[doc = "VBAT and temperature monitoring enable."]
        #[must_use]
        #[inline(always)]
        pub const fn monen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "VBAT and temperature monitoring enable."]
        #[inline(always)]
        pub const fn set_monen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "V08CAP level monitoring versus low threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn v08capl(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "V08CAP level monitoring versus low threshold."]
        #[inline(always)]
        pub const fn set_v08capl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "V08CAP level monitoring versus high threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn v08caph(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "V08CAP level monitoring versus high threshold."]
        #[inline(always)]
        pub const fn set_v08caph(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Temperature level monitoring versus low threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn templ(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Temperature level monitoring versus low threshold."]
        #[inline(always)]
        pub const fn set_templ(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Temperature level monitoring versus high threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn temph(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Temperature level monitoring versus high threshold."]
        #[inline(always)]
        pub const fn set_temph(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Bdcr1 {
        #[inline(always)]
        fn default() -> Bdcr1 {
            Bdcr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bdcr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bdcr1")
                .field("monen", &self.monen())
                .field("v08capl", &self.v08capl())
                .field("v08caph", &self.v08caph())
                .field("templ", &self.templ())
                .field("temph", &self.temph())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bdcr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Bdcr1 {{ monen: {=bool:?}, v08capl: {=bool:?}, v08caph: {=bool:?}, templ: {=bool:?}, temph: {=bool:?} }}",
                self.monen(),
                self.v08capl(),
                self.v08caph(),
                self.templ(),
                self.temph()
            )
        }
    }
    #[doc = "PWR backup domain control register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Bdcr2(pub u32);
    impl Bdcr2 {
        #[doc = "Backup RAM backup supply enable (used to maintain BKPRAM content in Standby and VBAT modes)."]
        #[must_use]
        #[inline(always)]
        pub const fn bkprbsen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Backup RAM backup supply enable (used to maintain BKPRAM content in Standby and VBAT modes)."]
        #[inline(always)]
        pub const fn set_bkprbsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Bdcr2 {
        #[inline(always)]
        fn default() -> Bdcr2 {
            Bdcr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Bdcr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Bdcr2").field("bkprbsen", &self.bkprbsen()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Bdcr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Bdcr2 {{ bkprbsen: {=bool:?} }}", self.bkprbsen())
        }
    }
    #[doc = "PWR CPU control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cpucr(pub u32);
    impl Cpucr {
        #[doc = "Power-down deepsleep selection."]
        #[must_use]
        #[inline(always)]
        pub const fn pdds(&self) -> super::vals::Pdds {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Pdds::from_bits(val as u8)
        }
        #[doc = "Power-down deepsleep selection."]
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
        #[doc = "Standby flag."]
        #[must_use]
        #[inline(always)]
        pub const fn sbf(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Standby flag."]
        #[inline(always)]
        pub const fn set_sbf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "System Stop mode voltage scaling selection."]
        #[must_use]
        #[inline(always)]
        pub const fn svos(&self) -> super::vals::Svos {
            let val = (self.0 >> 16usize) & 0x01;
            super::vals::Svos::from_bits(val as u8)
        }
        #[doc = "System Stop mode voltage scaling selection."]
        #[inline(always)]
        pub const fn set_svos(&mut self, val: super::vals::Svos) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val.to_bits() as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Cpucr {
        #[inline(always)]
        fn default() -> Cpucr {
            Cpucr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cpucr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cpucr")
                .field("pdds", &self.pdds())
                .field("cssf", &self.cssf())
                .field("stopf", &self.stopf())
                .field("sbf", &self.sbf())
                .field("svos", &self.svos())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cpucr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cpucr {{ pdds: {:?}, cssf: {=bool:?}, stopf: {=bool:?}, sbf: {=bool:?}, svos: {:?} }}",
                self.pdds(),
                self.cssf(),
                self.stopf(),
                self.sbf(),
                self.svos()
            )
        }
    }
    #[doc = "PWR control register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr1(pub u32);
    impl Cr1 {
        #[doc = "SMPS step-down converter enable."]
        #[must_use]
        #[inline(always)]
        pub const fn sden(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "SMPS step-down converter enable."]
        #[inline(always)]
        pub const fn set_sden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Enables the pull down on output voltage during power-down mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mode_pdn(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Enables the pull down on output voltage during power-down mode."]
        #[inline(always)]
        pub const fn set_mode_pdn(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "SMPS low-power mode enable (SVOS high only)."]
        #[must_use]
        #[inline(always)]
        pub const fn lpds08v(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "SMPS low-power mode enable (SVOS high only)."]
        #[inline(always)]
        pub const fn set_lpds08v(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "pwr_on pulse low configuration."]
        #[must_use]
        #[inline(always)]
        pub const fn popl(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x1f;
            val as u8
        }
        #[doc = "pwr_on pulse low configuration."]
        #[inline(always)]
        pub const fn set_popl(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 16usize)) | (((val as u32) & 0x1f) << 16usize);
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
                .field("sden", &self.sden())
                .field("mode_pdn", &self.mode_pdn())
                .field("lpds08v", &self.lpds08v())
                .field("popl", &self.popl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr1 {{ sden: {=bool:?}, mode_pdn: {=bool:?}, lpds08v: {=bool:?}, popl: {=u8:?} }}",
                self.sden(),
                self.mode_pdn(),
                self.lpds08v(),
                self.popl()
            )
        }
    }
    #[doc = "PWR control register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr2(pub u32);
    impl Cr2 {
        #[doc = "Programmable voltage detector enable."]
        #[must_use]
        #[inline(always)]
        pub const fn pvden(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Programmable voltage detector enable."]
        #[inline(always)]
        pub const fn set_pvden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Programmable voltage detect output."]
        #[must_use]
        #[inline(always)]
        pub const fn pvdo(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Programmable voltage detect output."]
        #[inline(always)]
        pub const fn set_pvdo(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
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
                .field("pvden", &self.pvden())
                .field("pvdo", &self.pvdo())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr2 {{ pvden: {=bool:?}, pvdo: {=bool:?} }}",
                self.pvden(),
                self.pvdo()
            )
        }
    }
    #[doc = "PWR control register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr3(pub u32);
    impl Cr3 {
        #[doc = "VDDCORE monitoring enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vcoremonen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "VDDCORE monitoring enable."]
        #[inline(always)]
        pub const fn set_vcoremonen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "VDDCORE voltage detector low-level selection."]
        #[must_use]
        #[inline(always)]
        pub const fn vcorells(&self) -> super::vals::Vcorells {
            let val = (self.0 >> 4usize) & 0x01;
            super::vals::Vcorells::from_bits(val as u8)
        }
        #[doc = "VDDCORE voltage detector low-level selection."]
        #[inline(always)]
        pub const fn set_vcorells(&mut self, val: super::vals::Vcorells) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val.to_bits() as u32) & 0x01) << 4usize);
        }
        #[doc = "Monitored VDDCORE level above low threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn vcorel(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Monitored VDDCORE level above low threshold."]
        #[inline(always)]
        pub const fn set_vcorel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Monitored VDDCORE level above high threshold."]
        #[must_use]
        #[inline(always)]
        pub const fn vcoreh(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Monitored VDDCORE level above high threshold."]
        #[inline(always)]
        pub const fn set_vcoreh(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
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
                .field("vcoremonen", &self.vcoremonen())
                .field("vcorells", &self.vcorells())
                .field("vcorel", &self.vcorel())
                .field("vcoreh", &self.vcoreh())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr3 {{ vcoremonen: {=bool:?}, vcorells: {:?}, vcorel: {=bool:?}, vcoreh: {=bool:?} }}",
                self.vcoremonen(),
                self.vcorells(),
                self.vcorel(),
                self.vcoreh()
            )
        }
    }
    #[doc = "PWR control register 4."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr4(pub u32);
    impl Cr4 {
        #[doc = "I-TCM and D-TCM RAMs backup supply enable (used to maintain TCM RAMs content in Standby mode)."]
        #[must_use]
        #[inline(always)]
        pub const fn tcmrbsen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "I-TCM and D-TCM RAMs backup supply enable (used to maintain TCM RAMs content in Standby mode)."]
        #[inline(always)]
        pub const fn set_tcmrbsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "I-TCM FLEXMEM backup supply enable (used to maintain I-TCM FLEX MEM content in Standby mode)."]
        #[must_use]
        #[inline(always)]
        pub const fn tcmflxrbsen(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "I-TCM FLEXMEM backup supply enable (used to maintain I-TCM FLEX MEM content in Standby mode)."]
        #[inline(always)]
        pub const fn set_tcmflxrbsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
    }
    impl Default for Cr4 {
        #[inline(always)]
        fn default() -> Cr4 {
            Cr4(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr4 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr4")
                .field("tcmrbsen", &self.tcmrbsen())
                .field("tcmflxrbsen", &self.tcmflxrbsen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr4 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr4 {{ tcmrbsen: {=bool:?}, tcmflxrbsen: {=bool:?} }}",
                self.tcmrbsen(),
                self.tcmflxrbsen()
            )
        }
    }
    #[doc = "PWR disable backup protection control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dbpcr(pub u32);
    impl Dbpcr {
        #[doc = "Disable backup domain write protection."]
        #[must_use]
        #[inline(always)]
        pub const fn dbp(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Disable backup domain write protection."]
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
    #[doc = "PWR privilege configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Privcfgr(pub u32);
    impl Privcfgr {
        #[doc = "Privileged protection (0: system supply configuration, 1: programmable voltage detector, 2: VDDCORE monitor, 3: I-TCM, D-TCM and I-TCM FLEXMEM low power control, 4: voltage scaling selection, 5: backup domain, 6: CPU power control, 7: peripheral voltage monitor)."]
        #[must_use]
        #[inline(always)]
        pub const fn priv_(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Privileged protection (0: system supply configuration, 1: programmable voltage detector, 2: VDDCORE monitor, 3: I-TCM, D-TCM and I-TCM FLEXMEM low power control, 4: voltage scaling selection, 5: backup domain, 6: CPU power control, 7: peripheral voltage monitor)."]
        #[inline(always)]
        pub const fn set_priv_(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "WKUPn pin privileged protection."]
        #[must_use]
        #[inline(always)]
        pub const fn wkuppriv(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "WKUPn pin privileged protection."]
        #[inline(always)]
        pub const fn set_wkuppriv(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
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
                .field("priv_[0]", &self.priv_(0usize))
                .field("priv_[1]", &self.priv_(1usize))
                .field("priv_[2]", &self.priv_(2usize))
                .field("priv_[3]", &self.priv_(3usize))
                .field("priv_[4]", &self.priv_(4usize))
                .field("priv_[5]", &self.priv_(5usize))
                .field("priv_[6]", &self.priv_(6usize))
                .field("priv_[7]", &self.priv_(7usize))
                .field("wkuppriv[0]", &self.wkuppriv(0usize))
                .field("wkuppriv[1]", &self.wkuppriv(1usize))
                .field("wkuppriv[2]", &self.wkuppriv(2usize))
                .field("wkuppriv[3]", &self.wkuppriv(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr {{ priv_[0]: {=bool:?}, priv_[1]: {=bool:?}, priv_[2]: {=bool:?}, priv_[3]: {=bool:?}, priv_[4]: {=bool:?}, priv_[5]: {=bool:?}, priv_[6]: {=bool:?}, priv_[7]: {=bool:?}, wkuppriv[0]: {=bool:?}, wkuppriv[1]: {=bool:?}, wkuppriv[2]: {=bool:?}, wkuppriv[3]: {=bool:?} }}",
                self.priv_(0usize),
                self.priv_(1usize),
                self.priv_(2usize),
                self.priv_(3usize),
                self.priv_(4usize),
                self.priv_(5usize),
                self.priv_(6usize),
                self.priv_(7usize),
                self.wkuppriv(0usize),
                self.wkuppriv(1usize),
                self.wkuppriv(2usize),
                self.wkuppriv(3usize)
            )
        }
    }
    #[doc = "PWR security configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Seccfgr(pub u32);
    impl Seccfgr {
        #[doc = "Secure protection (0: system supply configuration, 1: programmable voltage detector, 2: VDDCORE monitor, 3: I-TCM, D-TCM and I-TCM FLEXMEM low power control, 4: voltage scaling selection, 5: backup domain, 6: CPU power control, 7: peripheral voltage monitor)."]
        #[must_use]
        #[inline(always)]
        pub const fn sec(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Secure protection (0: system supply configuration, 1: programmable voltage detector, 2: VDDCORE monitor, 3: I-TCM, D-TCM and I-TCM FLEXMEM low power control, 4: voltage scaling selection, 5: backup domain, 6: CPU power control, 7: peripheral voltage monitor)."]
        #[inline(always)]
        pub const fn set_sec(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "WKUPn pin secure protection."]
        #[must_use]
        #[inline(always)]
        pub const fn wkupsec(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "WKUPn pin secure protection."]
        #[inline(always)]
        pub const fn set_wkupsec(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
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
                .field("sec[0]", &self.sec(0usize))
                .field("sec[1]", &self.sec(1usize))
                .field("sec[2]", &self.sec(2usize))
                .field("sec[3]", &self.sec(3usize))
                .field("sec[4]", &self.sec(4usize))
                .field("sec[5]", &self.sec(5usize))
                .field("sec[6]", &self.sec(6usize))
                .field("sec[7]", &self.sec(7usize))
                .field("wkupsec[0]", &self.wkupsec(0usize))
                .field("wkupsec[1]", &self.wkupsec(1usize))
                .field("wkupsec[2]", &self.wkupsec(2usize))
                .field("wkupsec[3]", &self.wkupsec(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seccfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seccfgr {{ sec[0]: {=bool:?}, sec[1]: {=bool:?}, sec[2]: {=bool:?}, sec[3]: {=bool:?}, sec[4]: {=bool:?}, sec[5]: {=bool:?}, sec[6]: {=bool:?}, sec[7]: {=bool:?}, wkupsec[0]: {=bool:?}, wkupsec[1]: {=bool:?}, wkupsec[2]: {=bool:?}, wkupsec[3]: {=bool:?} }}",
                self.sec(0usize),
                self.sec(1usize),
                self.sec(2usize),
                self.sec(3usize),
                self.sec(4usize),
                self.sec(5usize),
                self.sec(6usize),
                self.sec(7usize),
                self.wkupsec(0usize),
                self.wkupsec(1usize),
                self.wkupsec(2usize),
                self.wkupsec(3usize)
            )
        }
    }
    #[doc = "PWR supply voltage monitoring control register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Svmcr1(pub u32);
    impl Svmcr1 {
        #[doc = "VDDIO4 independent I/O voltage monitor enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio4vmen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO4 independent I/O voltage monitor enable."]
        #[inline(always)]
        pub const fn set_vddio4vmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "VDDIO4 independent I/O supply valid."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio4sv(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO4 independent I/O supply valid."]
        #[inline(always)]
        pub const fn set_vddio4sv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "VDDIO4 ready."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio4rdy(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO4 ready."]
        #[inline(always)]
        pub const fn set_vddio4rdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "VDDIO4 I/O voltage range selection."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio4vrsel(&self) -> super::vals::Vddiovrsel {
            let val = (self.0 >> 24usize) & 0x01;
            super::vals::Vddiovrsel::from_bits(val as u8)
        }
        #[doc = "VDDIO4 I/O voltage range selection."]
        #[inline(always)]
        pub const fn set_vddio4vrsel(&mut self, val: super::vals::Vddiovrsel) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val.to_bits() as u32) & 0x01) << 24usize);
        }
        #[doc = "VDDIO4 I/O voltage range Standby mode."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio4vrstby(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO4 I/O voltage range Standby mode."]
        #[inline(always)]
        pub const fn set_vddio4vrstby(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
    }
    impl Default for Svmcr1 {
        #[inline(always)]
        fn default() -> Svmcr1 {
            Svmcr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Svmcr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Svmcr1")
                .field("vddio4vmen", &self.vddio4vmen())
                .field("vddio4sv", &self.vddio4sv())
                .field("vddio4rdy", &self.vddio4rdy())
                .field("vddio4vrsel", &self.vddio4vrsel())
                .field("vddio4vrstby", &self.vddio4vrstby())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Svmcr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Svmcr1 {{ vddio4vmen: {=bool:?}, vddio4sv: {=bool:?}, vddio4rdy: {=bool:?}, vddio4vrsel: {:?}, vddio4vrstby: {=bool:?} }}",
                self.vddio4vmen(),
                self.vddio4sv(),
                self.vddio4rdy(),
                self.vddio4vrsel(),
                self.vddio4vrstby()
            )
        }
    }
    #[doc = "PWR supply voltage monitoring control register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Svmcr2(pub u32);
    impl Svmcr2 {
        #[doc = "VDDIO5 independent voltage monitor enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio5vmen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO5 independent voltage monitor enable."]
        #[inline(always)]
        pub const fn set_vddio5vmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "VDDIO5 independent supply valid."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio5sv(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO5 independent supply valid."]
        #[inline(always)]
        pub const fn set_vddio5sv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "VDDIO5 ready."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio5rdy(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO5 ready."]
        #[inline(always)]
        pub const fn set_vddio5rdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "VDDIO5 I/O voltage range selection."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio5vrsel(&self) -> super::vals::Vddiovrsel {
            let val = (self.0 >> 24usize) & 0x01;
            super::vals::Vddiovrsel::from_bits(val as u8)
        }
        #[doc = "VDDIO5 I/O voltage range selection."]
        #[inline(always)]
        pub const fn set_vddio5vrsel(&mut self, val: super::vals::Vddiovrsel) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val.to_bits() as u32) & 0x01) << 24usize);
        }
        #[doc = "VDDIO5 I/O voltage range Standby mode."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio5vrstby(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO5 I/O voltage range Standby mode."]
        #[inline(always)]
        pub const fn set_vddio5vrstby(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
    }
    impl Default for Svmcr2 {
        #[inline(always)]
        fn default() -> Svmcr2 {
            Svmcr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Svmcr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Svmcr2")
                .field("vddio5vmen", &self.vddio5vmen())
                .field("vddio5sv", &self.vddio5sv())
                .field("vddio5rdy", &self.vddio5rdy())
                .field("vddio5vrsel", &self.vddio5vrsel())
                .field("vddio5vrstby", &self.vddio5vrstby())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Svmcr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Svmcr2 {{ vddio5vmen: {=bool:?}, vddio5sv: {=bool:?}, vddio5rdy: {=bool:?}, vddio5vrsel: {:?}, vddio5vrstby: {=bool:?} }}",
                self.vddio5vmen(),
                self.vddio5sv(),
                self.vddio5rdy(),
                self.vddio5vrsel(),
                self.vddio5vrstby()
            )
        }
    }
    #[doc = "PWR supply voltage monitoring control register 3."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Svmcr3(pub u32);
    impl Svmcr3 {
        #[doc = "VDDIO2 independent voltage monitor enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio2vmen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO2 independent voltage monitor enable."]
        #[inline(always)]
        pub const fn set_vddio2vmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "VDDIO3 independent voltage monitor enable."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio3vmen(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO3 independent voltage monitor enable."]
        #[inline(always)]
        pub const fn set_vddio3vmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "VDD33USB independent USB 33 voltage monitor enable."]
        #[must_use]
        #[inline(always)]
        pub const fn usb33vmen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "VDD33USB independent USB 33 voltage monitor enable."]
        #[inline(always)]
        pub const fn set_usb33vmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "VDDA18ADC independent ADC voltage monitor enable."]
        #[must_use]
        #[inline(always)]
        pub const fn avmen(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "VDDA18ADC independent ADC voltage monitor enable."]
        #[inline(always)]
        pub const fn set_avmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "VDDIO2 independent supply valid."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio2sv(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO2 independent supply valid."]
        #[inline(always)]
        pub const fn set_vddio2sv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "VDDIO3 independent supply valid."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio3sv(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO3 independent supply valid."]
        #[inline(always)]
        pub const fn set_vddio3sv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "VDD33USB independent supply valid."]
        #[must_use]
        #[inline(always)]
        pub const fn usb33sv(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "VDD33USB independent supply valid."]
        #[inline(always)]
        pub const fn set_usb33sv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "VDDA18ADC independent supply valid."]
        #[must_use]
        #[inline(always)]
        pub const fn asv(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "VDDA18ADC independent supply valid."]
        #[inline(always)]
        pub const fn set_asv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "VDDIO2 ready."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio2rdy(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO2 ready."]
        #[inline(always)]
        pub const fn set_vddio2rdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "VDDIO3 ready."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio3rdy(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "VDDIO3 ready."]
        #[inline(always)]
        pub const fn set_vddio3rdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "VDD33USB ready."]
        #[must_use]
        #[inline(always)]
        pub const fn usb33rdy(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "VDD33USB ready."]
        #[inline(always)]
        pub const fn set_usb33rdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "VDDA18ADC ready."]
        #[must_use]
        #[inline(always)]
        pub const fn ardy(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "VDDA18ADC ready."]
        #[inline(always)]
        pub const fn set_ardy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "VDD I/O voltage range selection."]
        #[must_use]
        #[inline(always)]
        pub const fn vddiovrsel(&self) -> super::vals::Vddiovrsel {
            let val = (self.0 >> 24usize) & 0x01;
            super::vals::Vddiovrsel::from_bits(val as u8)
        }
        #[doc = "VDD I/O voltage range selection."]
        #[inline(always)]
        pub const fn set_vddiovrsel(&mut self, val: super::vals::Vddiovrsel) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val.to_bits() as u32) & 0x01) << 24usize);
        }
        #[doc = "VDDIO2 I/O voltage range selection."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio2vrsel(&self) -> super::vals::Vddiovrsel {
            let val = (self.0 >> 25usize) & 0x01;
            super::vals::Vddiovrsel::from_bits(val as u8)
        }
        #[doc = "VDDIO2 I/O voltage range selection."]
        #[inline(always)]
        pub const fn set_vddio2vrsel(&mut self, val: super::vals::Vddiovrsel) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val.to_bits() as u32) & 0x01) << 25usize);
        }
        #[doc = "VDDIO3 I/O voltage range selection."]
        #[must_use]
        #[inline(always)]
        pub const fn vddio3vrsel(&self) -> super::vals::Vddiovrsel {
            let val = (self.0 >> 26usize) & 0x01;
            super::vals::Vddiovrsel::from_bits(val as u8)
        }
        #[doc = "VDDIO3 I/O voltage range selection."]
        #[inline(always)]
        pub const fn set_vddio3vrsel(&mut self, val: super::vals::Vddiovrsel) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val.to_bits() as u32) & 0x01) << 26usize);
        }
    }
    impl Default for Svmcr3 {
        #[inline(always)]
        fn default() -> Svmcr3 {
            Svmcr3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Svmcr3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Svmcr3")
                .field("vddio2vmen", &self.vddio2vmen())
                .field("vddio3vmen", &self.vddio3vmen())
                .field("usb33vmen", &self.usb33vmen())
                .field("avmen", &self.avmen())
                .field("vddio2sv", &self.vddio2sv())
                .field("vddio3sv", &self.vddio3sv())
                .field("usb33sv", &self.usb33sv())
                .field("asv", &self.asv())
                .field("vddio2rdy", &self.vddio2rdy())
                .field("vddio3rdy", &self.vddio3rdy())
                .field("usb33rdy", &self.usb33rdy())
                .field("ardy", &self.ardy())
                .field("vddiovrsel", &self.vddiovrsel())
                .field("vddio2vrsel", &self.vddio2vrsel())
                .field("vddio3vrsel", &self.vddio3vrsel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Svmcr3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Svmcr3 {{ vddio2vmen: {=bool:?}, vddio3vmen: {=bool:?}, usb33vmen: {=bool:?}, avmen: {=bool:?}, vddio2sv: {=bool:?}, vddio3sv: {=bool:?}, usb33sv: {=bool:?}, asv: {=bool:?}, vddio2rdy: {=bool:?}, vddio3rdy: {=bool:?}, usb33rdy: {=bool:?}, ardy: {=bool:?}, vddiovrsel: {:?}, vddio2vrsel: {:?}, vddio3vrsel: {:?} }}",
                self.vddio2vmen(),
                self.vddio3vmen(),
                self.usb33vmen(),
                self.avmen(),
                self.vddio2sv(),
                self.vddio3sv(),
                self.usb33sv(),
                self.asv(),
                self.vddio2rdy(),
                self.vddio3rdy(),
                self.usb33rdy(),
                self.ardy(),
                self.vddiovrsel(),
                self.vddio2vrsel(),
                self.vddio3vrsel()
            )
        }
    }
    #[doc = "PWR voltage scaling control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Voscr(pub u32);
    impl Voscr {
        #[doc = "Voltage scaling selection according to performance."]
        #[must_use]
        #[inline(always)]
        pub const fn vos(&self) -> super::vals::Vos {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Vos::from_bits(val as u8)
        }
        #[doc = "Voltage scaling selection according to performance."]
        #[inline(always)]
        pub const fn set_vos(&mut self, val: super::vals::Vos) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "VOS ready bit for VCORE voltage scaling output selection."]
        #[must_use]
        #[inline(always)]
        pub const fn vosrdy(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "VOS ready bit for VCORE voltage scaling output selection."]
        #[inline(always)]
        pub const fn set_vosrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "VOS currently applied for VCORE voltage scaling selection."]
        #[must_use]
        #[inline(always)]
        pub const fn actvos(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "VOS currently applied for VCORE voltage scaling selection."]
        #[inline(always)]
        pub const fn set_actvos(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Voltage level ready bit for currently used ACTVOS."]
        #[must_use]
        #[inline(always)]
        pub const fn actvosrdy(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Voltage level ready bit for currently used ACTVOS."]
        #[inline(always)]
        pub const fn set_actvosrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
    }
    impl Default for Voscr {
        #[inline(always)]
        fn default() -> Voscr {
            Voscr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Voscr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Voscr")
                .field("vos", &self.vos())
                .field("vosrdy", &self.vosrdy())
                .field("actvos", &self.actvos())
                .field("actvosrdy", &self.actvosrdy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Voscr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Voscr {{ vos: {:?}, vosrdy: {=bool:?}, actvos: {=bool:?}, actvosrdy: {=bool:?} }}",
                self.vos(),
                self.vosrdy(),
                self.actvos(),
                self.actvosrdy()
            )
        }
    }
    #[doc = "PWR wake-up clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wkupcr(pub u32);
    impl Wkupcr {
        #[doc = "Clear wake-up pin flag for WKUPn (always read as 0)."]
        #[must_use]
        #[inline(always)]
        pub const fn wkupc(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear wake-up pin flag for WKUPn (always read as 0)."]
        #[inline(always)]
        pub const fn set_wkupc(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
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
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wkupcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wkupcr {{ wkupc[0]: {=bool:?}, wkupc[1]: {=bool:?}, wkupc[2]: {=bool:?}, wkupc[3]: {=bool:?} }}",
                self.wkupc(0usize),
                self.wkupc(1usize),
                self.wkupc(2usize),
                self.wkupc(3usize)
            )
        }
    }
    #[doc = "PWR wake-up enable and polarity register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wkupepr(pub u32);
    impl Wkupepr {
        #[doc = "Enable wake-up pin WKUPn."]
        #[must_use]
        #[inline(always)]
        pub const fn wkupen(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Enable wake-up pin WKUPn."]
        #[inline(always)]
        pub const fn set_wkupen(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Wake-up pin polarity for WKUPn."]
        #[must_use]
        #[inline(always)]
        pub const fn wkupp(&self, n: usize) -> super::vals::Wkupp {
            assert!(n < 4usize);
            let offs = 8usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Wkupp::from_bits(val as u8)
        }
        #[doc = "Wake-up pin polarity for WKUPn."]
        #[inline(always)]
        pub const fn set_wkupp(&mut self, n: usize, val: super::vals::Wkupp) {
            assert!(n < 4usize);
            let offs = 8usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
        #[doc = "Wake-up pin pull configuration for WKUPn."]
        #[must_use]
        #[inline(always)]
        pub const fn wkuppupd(&self, n: usize) -> super::vals::Wkuppupd {
            assert!(n < 4usize);
            let offs = 16usize + n * 2usize;
            let val = (self.0 >> offs) & 0x03;
            super::vals::Wkuppupd::from_bits(val as u8)
        }
        #[doc = "Wake-up pin pull configuration for WKUPn."]
        #[inline(always)]
        pub const fn set_wkuppupd(&mut self, n: usize, val: super::vals::Wkuppupd) {
            assert!(n < 4usize);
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
                .field("wkupp[0]", &self.wkupp(0usize))
                .field("wkupp[1]", &self.wkupp(1usize))
                .field("wkupp[2]", &self.wkupp(2usize))
                .field("wkupp[3]", &self.wkupp(3usize))
                .field("wkuppupd[0]", &self.wkuppupd(0usize))
                .field("wkuppupd[1]", &self.wkuppupd(1usize))
                .field("wkuppupd[2]", &self.wkuppupd(2usize))
                .field("wkuppupd[3]", &self.wkuppupd(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wkupepr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wkupepr {{ wkupen[0]: {=bool:?}, wkupen[1]: {=bool:?}, wkupen[2]: {=bool:?}, wkupen[3]: {=bool:?}, wkupp[0]: {:?}, wkupp[1]: {:?}, wkupp[2]: {:?}, wkupp[3]: {:?}, wkuppupd[0]: {:?}, wkuppupd[1]: {:?}, wkuppupd[2]: {:?}, wkuppupd[3]: {:?} }}",
                self.wkupen(0usize),
                self.wkupen(1usize),
                self.wkupen(2usize),
                self.wkupen(3usize),
                self.wkupp(0usize),
                self.wkupp(1usize),
                self.wkupp(2usize),
                self.wkupp(3usize),
                self.wkuppupd(0usize),
                self.wkuppupd(1usize),
                self.wkuppupd(2usize),
                self.wkuppupd(3usize)
            )
        }
    }
    #[doc = "PWR wake-up status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wkupsr(pub u32);
    impl Wkupsr {
        #[doc = "Wake-up pin WKUPn flag."]
        #[must_use]
        #[inline(always)]
        pub const fn wkupf(&self, n: usize) -> bool {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Wake-up pin WKUPn flag."]
        #[inline(always)]
        pub const fn set_wkupf(&mut self, n: usize, val: bool) {
            assert!(n < 4usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Wkupsr {
        #[inline(always)]
        fn default() -> Wkupsr {
            Wkupsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wkupsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wkupsr")
                .field("wkupf[0]", &self.wkupf(0usize))
                .field("wkupf[1]", &self.wkupf(1usize))
                .field("wkupf[2]", &self.wkupf(2usize))
                .field("wkupf[3]", &self.wkupf(3usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wkupsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wkupsr {{ wkupf[0]: {=bool:?}, wkupf[1]: {=bool:?}, wkupf[2]: {=bool:?}, wkupf[3]: {=bool:?} }}",
                self.wkupf(0usize),
                self.wkupf(1usize),
                self.wkupf(2usize),
                self.wkupf(3usize)
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pdds {
        #[doc = "Stop mode when device enters deepsleep."]
        StopMode = 0x0,
        #[doc = "Standby mode when device enters deepsleep."]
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
    pub enum Svos {
        #[doc = "SVOS low."]
        Low = 0x0,
        #[doc = "SVOS high (default)."]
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
    pub enum Vcorells {
        #[doc = "VDDCORE low-voltage threshold 1 selected (VOS low)."]
        Threshold1 = 0x0,
        #[doc = "VDDCORE low-voltage threshold 2 selected (VOS high)."]
        Threshold2 = 0x01,
    }
    impl Vcorells {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Vcorells {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Vcorells {
        #[inline(always)]
        fn from(val: u8) -> Vcorells {
            Vcorells::from_bits(val)
        }
    }
    impl From<Vcorells> for u8 {
        #[inline(always)]
        fn from(val: Vcorells) -> u8 {
            Vcorells::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Vddiovrsel {
        #[doc = "3v3 voltage range selected. If VDD is in 1v8 range with this setting, I/Os work in degraded mode."]
        Range3v3 = 0x0,
        #[doc = "1v8 voltage range selected. HSLV_VDD option bit must be set to allow 1v8 voltage range operation. Setting this configuration while VDD is in 3v3 range damages the device."]
        Range1v8 = 0x01,
    }
    impl Vddiovrsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Vddiovrsel {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Vddiovrsel {
        #[inline(always)]
        fn from(val: u8) -> Vddiovrsel {
            Vddiovrsel::from_bits(val)
        }
    }
    impl From<Vddiovrsel> for u8 {
        #[inline(always)]
        fn from(val: Vddiovrsel) -> u8 {
            Vddiovrsel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Vos {
        #[doc = "VOS low level (default)."]
        Low = 0x0,
        #[doc = "VOS high level."]
        High = 0x01,
    }
    impl Vos {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Vos {
            unsafe { core::mem::transmute(val & 0x01) }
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
    pub enum Wkupp {
        #[doc = "Detection on high level (rising edge)."]
        High = 0x0,
        #[doc = "Detection on low level (falling edge)."]
        Low = 0x01,
    }
    impl Wkupp {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Wkupp {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Wkupp {
        #[inline(always)]
        fn from(val: u8) -> Wkupp {
            Wkupp::from_bits(val)
        }
    }
    impl From<Wkupp> for u8 {
        #[inline(always)]
        fn from(val: Wkupp) -> u8 {
            Wkupp::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Wkuppupd {
        #[doc = "No pulls."]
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
