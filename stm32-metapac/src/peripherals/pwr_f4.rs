#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Power control"]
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
    #[doc = "power control register (PWR_CR)"]
    #[inline(always)]
    pub const fn cr1(self) -> crate::common::Reg<regs::Cr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "power control/status register (PWR_CSR)"]
    #[inline(always)]
    pub const fn csr1(self) -> crate::common::Reg<regs::Csr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
}
pub mod regs {
    #[doc = "power control register (PWR_CR)"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr1(pub u32);
    impl Cr1 {
        #[doc = "Low-power deep sleep"]
        #[must_use]
        #[inline(always)]
        pub const fn lpds(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Low-power deep sleep"]
        #[inline(always)]
        pub const fn set_lpds(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Power down deepsleep"]
        #[must_use]
        #[inline(always)]
        pub const fn pdds(&self) -> super::vals::Pdds {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Pdds::from_bits(val as u8)
        }
        #[doc = "Power down deepsleep"]
        #[inline(always)]
        pub const fn set_pdds(&mut self, val: super::vals::Pdds) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
        #[doc = "Clear wakeup flag"]
        #[must_use]
        #[inline(always)]
        pub const fn cwuf(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Clear wakeup flag"]
        #[inline(always)]
        pub const fn set_cwuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Clear standby flag"]
        #[must_use]
        #[inline(always)]
        pub const fn csbf(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Clear standby flag"]
        #[inline(always)]
        pub const fn set_csbf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Power voltage detector enable"]
        #[must_use]
        #[inline(always)]
        pub const fn pvde(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Power voltage detector enable"]
        #[inline(always)]
        pub const fn set_pvde(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "PVD level selection"]
        #[must_use]
        #[inline(always)]
        pub const fn pls(&self) -> super::vals::Pls {
            let val = (self.0 >> 5usize) & 0x07;
            super::vals::Pls::from_bits(val as u8)
        }
        #[doc = "PVD level selection"]
        #[inline(always)]
        pub const fn set_pls(&mut self, val: super::vals::Pls) {
            self.0 = (self.0 & !(0x07 << 5usize)) | (((val.to_bits() as u32) & 0x07) << 5usize);
        }
        #[doc = "Disable backup domain write protection"]
        #[must_use]
        #[inline(always)]
        pub const fn dbp(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Disable backup domain write protection"]
        #[inline(always)]
        pub const fn set_dbp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Flash power down in Stop mode"]
        #[must_use]
        #[inline(always)]
        pub const fn fpds(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Flash power down in Stop mode"]
        #[inline(always)]
        pub const fn set_fpds(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Low-power regulator Low Voltage in Deep Sleep (STM32F401/F410/F411/F412/F413/F423). On STM32F42x/F43x/F446/F469/F479 this bit is LPUDS, Low-power regulator in deepsleep under-drive mode."]
        #[must_use]
        #[inline(always)]
        pub const fn lplvds(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Low-power regulator Low Voltage in Deep Sleep (STM32F401/F410/F411/F412/F413/F423). On STM32F42x/F43x/F446/F469/F479 this bit is LPUDS, Low-power regulator in deepsleep under-drive mode."]
        #[inline(always)]
        pub const fn set_lplvds(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Main regulator Low Voltage in Deep Sleep (STM32F401/F410/F411/F412/F413/F423). On STM32F42x/F43x/F446/F469/F479 this bit is MRUDS, Main regulator in deepsleep under-drive mode."]
        #[must_use]
        #[inline(always)]
        pub const fn mrlvds(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Main regulator Low Voltage in Deep Sleep (STM32F401/F410/F411/F412/F413/F423). On STM32F42x/F43x/F446/F469/F479 this bit is MRUDS, Main regulator in deepsleep under-drive mode."]
        #[inline(always)]
        pub const fn set_mrlvds(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "ADC DC-coupling improvement, refer to AN4073. Can only be set at 2.7 to 3.6 V supply with the prefetch off."]
        #[must_use]
        #[inline(always)]
        pub const fn adcdc1(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "ADC DC-coupling improvement, refer to AN4073. Can only be set at 2.7 to 3.6 V supply with the prefetch off."]
        #[inline(always)]
        pub const fn set_adcdc1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Regulator voltage scaling output selection"]
        #[must_use]
        #[inline(always)]
        pub const fn vos(&self) -> super::vals::Vos {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Vos::from_bits(val as u8)
        }
        #[doc = "Regulator voltage scaling output selection"]
        #[inline(always)]
        pub const fn set_vos(&mut self, val: super::vals::Vos) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
        }
        #[doc = "Over-drive enable (STM32F42x/F43x/F446/F469/F479 only)"]
        #[must_use]
        #[inline(always)]
        pub const fn oden(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Over-drive enable (STM32F42x/F43x/F446/F469/F479 only)"]
        #[inline(always)]
        pub const fn set_oden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Over-drive switching enabled (STM32F42x/F43x/F446/F469/F479 only)"]
        #[must_use]
        #[inline(always)]
        pub const fn odswen(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Over-drive switching enabled (STM32F42x/F43x/F446/F469/F479 only)"]
        #[inline(always)]
        pub const fn set_odswen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Under-drive enable in stop mode (STM32F42x/F43x/F446/F469/F479 only)"]
        #[must_use]
        #[inline(always)]
        pub const fn uden(&self) -> super::vals::Uden {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Uden::from_bits(val as u8)
        }
        #[doc = "Under-drive enable in stop mode (STM32F42x/F43x/F446/F469/F479 only)"]
        #[inline(always)]
        pub const fn set_uden(&mut self, val: super::vals::Uden) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Flash Memory Stop while System Run (STM32F410/F411/F412/F413/F423/F446 only)"]
        #[must_use]
        #[inline(always)]
        pub const fn fmssr(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Flash Memory Stop while System Run (STM32F410/F411/F412/F413/F423/F446 only)"]
        #[inline(always)]
        pub const fn set_fmssr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Flash Interface Stop while System Run (STM32F410/F411/F412/F413/F423/F446 only)"]
        #[must_use]
        #[inline(always)]
        pub const fn fissr(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Flash Interface Stop while System Run (STM32F410/F411/F412/F413/F423/F446 only)"]
        #[inline(always)]
        pub const fn set_fissr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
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
                .field("lpds", &self.lpds())
                .field("pdds", &self.pdds())
                .field("cwuf", &self.cwuf())
                .field("csbf", &self.csbf())
                .field("pvde", &self.pvde())
                .field("pls", &self.pls())
                .field("dbp", &self.dbp())
                .field("fpds", &self.fpds())
                .field("lplvds", &self.lplvds())
                .field("mrlvds", &self.mrlvds())
                .field("adcdc1", &self.adcdc1())
                .field("vos", &self.vos())
                .field("oden", &self.oden())
                .field("odswen", &self.odswen())
                .field("uden", &self.uden())
                .field("fmssr", &self.fmssr())
                .field("fissr", &self.fissr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr1 {{ lpds: {=bool:?}, pdds: {:?}, cwuf: {=bool:?}, csbf: {=bool:?}, pvde: {=bool:?}, pls: {:?}, dbp: {=bool:?}, fpds: {=bool:?}, lplvds: {=bool:?}, mrlvds: {=bool:?}, adcdc1: {=bool:?}, vos: {:?}, oden: {=bool:?}, odswen: {=bool:?}, uden: {:?}, fmssr: {=bool:?}, fissr: {=bool:?} }}",
                self.lpds(),
                self.pdds(),
                self.cwuf(),
                self.csbf(),
                self.pvde(),
                self.pls(),
                self.dbp(),
                self.fpds(),
                self.lplvds(),
                self.mrlvds(),
                self.adcdc1(),
                self.vos(),
                self.oden(),
                self.odswen(),
                self.uden(),
                self.fmssr(),
                self.fissr()
            )
        }
    }
    #[doc = "power control/status register (PWR_CSR)"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csr1(pub u32);
    impl Csr1 {
        #[doc = "Wakeup flag"]
        #[must_use]
        #[inline(always)]
        pub const fn wuf(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Wakeup flag"]
        #[inline(always)]
        pub const fn set_wuf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Standby flag"]
        #[must_use]
        #[inline(always)]
        pub const fn sbf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Standby flag"]
        #[inline(always)]
        pub const fn set_sbf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "PVD output"]
        #[must_use]
        #[inline(always)]
        pub const fn pvdo(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "PVD output"]
        #[inline(always)]
        pub const fn set_pvdo(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Backup regulator ready"]
        #[must_use]
        #[inline(always)]
        pub const fn brr(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Backup regulator ready"]
        #[inline(always)]
        pub const fn set_brr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Enable WKUPx pin. EWUP1 is at bit 8, EWUP2 at bit 7 (STM32F410/F412/F413/F423/F446 only), EWUP3 at bit 6 (STM32F410/F412/F413/F423 only)."]
        #[must_use]
        #[inline(always)]
        pub const fn ewup(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 6usize + ([2usize, 1usize, 0usize][n] as usize);
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Enable WKUPx pin. EWUP1 is at bit 8, EWUP2 at bit 7 (STM32F410/F412/F413/F423/F446 only), EWUP3 at bit 6 (STM32F410/F412/F413/F423 only)."]
        #[inline(always)]
        pub const fn set_ewup(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 6usize + ([2usize, 1usize, 0usize][n] as usize);
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Backup regulator enable"]
        #[must_use]
        #[inline(always)]
        pub const fn bre(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Backup regulator enable"]
        #[inline(always)]
        pub const fn set_bre(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Regulator voltage scaling output selection ready bit"]
        #[must_use]
        #[inline(always)]
        pub const fn vosrdy(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Regulator voltage scaling output selection ready bit"]
        #[inline(always)]
        pub const fn set_vosrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Over-drive mode ready (STM32F42x/F43x/F446/F469/F479 only)"]
        #[must_use]
        #[inline(always)]
        pub const fn odrdy(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Over-drive mode ready (STM32F42x/F43x/F446/F469/F479 only)"]
        #[inline(always)]
        pub const fn set_odrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Over-drive mode switching ready (STM32F42x/F43x/F446/F469/F479 only)"]
        #[must_use]
        #[inline(always)]
        pub const fn odswrdy(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Over-drive mode switching ready (STM32F42x/F43x/F446/F469/F479 only)"]
        #[inline(always)]
        pub const fn set_odswrdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Under-drive ready flag, cleared by writing 1s (STM32F42x/F43x/F446/F469/F479 only)"]
        #[must_use]
        #[inline(always)]
        pub const fn udrdy(&self) -> super::vals::Udrdy {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Udrdy::from_bits(val as u8)
        }
        #[doc = "Under-drive ready flag, cleared by writing 1s (STM32F42x/F43x/F446/F469/F479 only)"]
        #[inline(always)]
        pub const fn set_udrdy(&mut self, val: super::vals::Udrdy) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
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
                .field("wuf", &self.wuf())
                .field("sbf", &self.sbf())
                .field("pvdo", &self.pvdo())
                .field("brr", &self.brr())
                .field("ewup[0]", &self.ewup(0usize))
                .field("ewup[1]", &self.ewup(1usize))
                .field("ewup[2]", &self.ewup(2usize))
                .field("bre", &self.bre())
                .field("vosrdy", &self.vosrdy())
                .field("odrdy", &self.odrdy())
                .field("odswrdy", &self.odswrdy())
                .field("udrdy", &self.udrdy())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csr1 {{ wuf: {=bool:?}, sbf: {=bool:?}, pvdo: {=bool:?}, brr: {=bool:?}, ewup[0]: {=bool:?}, ewup[1]: {=bool:?}, ewup[2]: {=bool:?}, bre: {=bool:?}, vosrdy: {=bool:?}, odrdy: {=bool:?}, odswrdy: {=bool:?}, udrdy: {:?} }}",
                self.wuf(),
                self.sbf(),
                self.pvdo(),
                self.brr(),
                self.ewup(0usize),
                self.ewup(1usize),
                self.ewup(2usize),
                self.bre(),
                self.vosrdy(),
                self.odrdy(),
                self.odswrdy(),
                self.udrdy()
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
        #[doc = "Enter Stop mode when the CPU enters deepsleep"]
        StopMode = 0x0,
        #[doc = "Enter Standby mode when the CPU enters deepsleep"]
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
        #[doc = "PVD threshold 0 (2.0 V on STM32F42x/F43x/F446/F469/F479, 2.2 V on STM32F401/F410/F411/F412/F413/F423)"]
        Level0 = 0x0,
        #[doc = "PVD threshold 1 (2.1 V on STM32F42x/F43x/F446/F469/F479, 2.3 V on STM32F401/F410/F411/F412/F413/F423)"]
        Level1 = 0x01,
        #[doc = "PVD threshold 2 (2.3 V on STM32F42x/F43x/F446/F469/F479, 2.4 V on STM32F401/F410/F411/F412/F413/F423)"]
        Level2 = 0x02,
        #[doc = "PVD threshold 3 (2.5 V)"]
        Level3 = 0x03,
        #[doc = "PVD threshold 4 (2.6 V)"]
        Level4 = 0x04,
        #[doc = "PVD threshold 5 (2.7 V)"]
        Level5 = 0x05,
        #[doc = "PVD threshold 6 (2.8 V)"]
        Level6 = 0x06,
        #[doc = "PVD threshold 7 (2.9 V)"]
        Level7 = 0x07,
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
    pub enum Uden {
        #[doc = "Under-drive disable"]
        Disable = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        #[doc = "Under-drive enable"]
        Enable = 0x03,
    }
    impl Uden {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Uden {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Uden {
        #[inline(always)]
        fn from(val: u8) -> Uden {
            Uden::from_bits(val)
        }
    }
    impl From<Uden> for u8 {
        #[inline(always)]
        fn from(val: Uden) -> u8 {
            Uden::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Udrdy {
        #[doc = "Under-drive is disabled"]
        Disable = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        #[doc = "Under-drive mode is activated in Stop mode"]
        Activated = 0x03,
    }
    impl Udrdy {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Udrdy {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Udrdy {
        #[inline(always)]
        fn from(val: u8) -> Udrdy {
            Udrdy::from_bits(val)
        }
    }
    impl From<Udrdy> for u8 {
        #[inline(always)]
        fn from(val: Udrdy) -> u8 {
            Udrdy::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Vos {
        _RESERVED_0 = 0x0,
        #[doc = "Scale 3 mode"]
        Scale3 = 0x01,
        #[doc = "Scale 2 mode (reset value on STM32F401/F410/F411/F412/F413/F423)"]
        Scale2 = 0x02,
        #[doc = "Scale 1 mode (reset value on STM32F42x/F43x/F446/F469/F479). Reserved on STM32F401, where it selects Scale 2."]
        Scale1 = 0x03,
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
}
