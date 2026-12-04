#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "System controller"]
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
    #[doc = "Die ID register"]
    #[inline(always)]
    pub const fn die_id(self) -> crate::common::Reg<regs::DieId, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "JTAG ID register"]
    #[inline(always)]
    pub const fn jtag_id(self) -> crate::common::Reg<regs::JtagId, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "I2C Fast-mode Plus pin capability control register"]
    #[inline(always)]
    pub const fn i2c_fmp_ctrl(self) -> crate::common::Reg<regs::I2cFmpCtrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "I/O interrupt detection type register"]
    #[inline(always)]
    pub const fn io_dtr(self) -> crate::common::Reg<regs::IoDtr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "I/O interrupt edge register"]
    #[inline(always)]
    pub const fn io_iber(self) -> crate::common::Reg<regs::IoIber, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "I/O interrupt polarity event register"]
    #[inline(always)]
    pub const fn io_ievr(self) -> crate::common::Reg<regs::IoIevr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "I/O interrupt enable register"]
    #[inline(always)]
    pub const fn io_ier(self) -> crate::common::Reg<regs::IoIer, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "I/O interrupt status and clear register"]
    #[inline(always)]
    pub const fn io_iscr(self) -> crate::common::Reg<regs::IoIscr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Power controller interrupt enable register"]
    #[inline(always)]
    pub const fn pwrc_ier(self) -> crate::common::Reg<regs::PwrcIer, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Power controller interrupt status and clear register"]
    #[inline(always)]
    pub const fn pwrc_iscr(self) -> crate::common::Reg<regs::PwrcIscr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "I/O analog switch control register (only on STM32WB06/07)"]
    #[inline(always)]
    pub const fn gpio_swa_ctrl(self) -> crate::common::Reg<regs::GpioSwaCtrl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "MR_BLE RX/TX sequence information detection type register"]
    #[inline(always)]
    pub const fn blerxtx_dtr(self) -> crate::common::Reg<regs::BlerxtxDtr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "MR_BLE RX/TX sequence information detection edge register"]
    #[inline(always)]
    pub const fn blerxtx_iber(self) -> crate::common::Reg<regs::BlerxtxIber, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "MR_BLE RX/TX sequence information detection event register"]
    #[inline(always)]
    pub const fn blerxtx_ievr(self) -> crate::common::Reg<regs::BlerxtxIevr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "MR_BLE RX/TX sequence information detection interrupt enable register"]
    #[inline(always)]
    pub const fn blerxtx_ier(self) -> crate::common::Reg<regs::BlerxtxIer, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "MR_BLE RX/TX sequence information detection status and clear register"]
    #[inline(always)]
    pub const fn blerxtx_iscr(self) -> crate::common::Reg<regs::BlerxtxIscr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
}
pub mod regs {
    #[doc = "MR_BLE RX/TX sequence information detection type register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BlerxtxDtr(pub u32);
    impl BlerxtxDtr {
        #[doc = "TX_DT: detection type on TX_SEQUENCE signal: 0: detection on edge (default). 1: detection on level."]
        #[must_use]
        #[inline(always)]
        pub const fn tx_dt(&self) -> super::vals::Dt {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Dt::from_bits(val as u8)
        }
        #[doc = "TX_DT: detection type on TX_SEQUENCE signal: 0: detection on edge (default). 1: detection on level."]
        #[inline(always)]
        pub const fn set_tx_dt(&mut self, val: super::vals::Dt) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "RX_DT: detection type on RX_SEQUENCE signal: 0: detection on edge (default). 1: detection on level."]
        #[must_use]
        #[inline(always)]
        pub const fn rx_dt(&self) -> super::vals::Dt {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Dt::from_bits(val as u8)
        }
        #[doc = "RX_DT: detection type on RX_SEQUENCE signal: 0: detection on edge (default). 1: detection on level."]
        #[inline(always)]
        pub const fn set_rx_dt(&mut self, val: super::vals::Dt) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
    }
    impl Default for BlerxtxDtr {
        #[inline(always)]
        fn default() -> BlerxtxDtr {
            BlerxtxDtr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for BlerxtxDtr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("BlerxtxDtr")
                .field("tx_dt", &self.tx_dt())
                .field("rx_dt", &self.rx_dt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for BlerxtxDtr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "BlerxtxDtr {{ tx_dt: {:?}, rx_dt: {:?} }}",
                self.tx_dt(),
                self.rx_dt()
            )
        }
    }
    #[doc = "MR_BLE RX/TX sequence information detection edge register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BlerxtxIber(pub u32);
    impl BlerxtxIber {
        #[doc = "TX_IBE: interrupt edge register on TX_SEQUENCE signal: 0: detection on single edge (default). 1: detection on both edges."]
        #[must_use]
        #[inline(always)]
        pub const fn tx_ibe(&self) -> super::vals::Ibe {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Ibe::from_bits(val as u8)
        }
        #[doc = "TX_IBE: interrupt edge register on TX_SEQUENCE signal: 0: detection on single edge (default). 1: detection on both edges."]
        #[inline(always)]
        pub const fn set_tx_ibe(&mut self, val: super::vals::Ibe) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "RX_IBE: interrupt edge register on RX_SEQUENCE signal: 0: detection on single edge (default). 1: detection on both edges."]
        #[must_use]
        #[inline(always)]
        pub const fn rx_ibe(&self) -> super::vals::Ibe {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Ibe::from_bits(val as u8)
        }
        #[doc = "RX_IBE: interrupt edge register on RX_SEQUENCE signal: 0: detection on single edge (default). 1: detection on both edges."]
        #[inline(always)]
        pub const fn set_rx_ibe(&mut self, val: super::vals::Ibe) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
    }
    impl Default for BlerxtxIber {
        #[inline(always)]
        fn default() -> BlerxtxIber {
            BlerxtxIber(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for BlerxtxIber {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("BlerxtxIber")
                .field("tx_ibe", &self.tx_ibe())
                .field("rx_ibe", &self.rx_ibe())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for BlerxtxIber {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "BlerxtxIber {{ tx_ibe: {:?}, rx_ibe: {:?} }}",
                self.tx_ibe(),
                self.rx_ibe()
            )
        }
    }
    #[doc = "MR_BLE RX/TX sequence information detection interrupt enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BlerxtxIer(pub u32);
    impl BlerxtxIer {
        #[doc = "TX_IE: interrupt enable on TX_SEQUENCE signal: 0: TX_SEQUENCE interrupt is disabled (default). 1: TX_SEQUENCE interrupt is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn tx_ie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TX_IE: interrupt enable on TX_SEQUENCE signal: 0: TX_SEQUENCE interrupt is disabled (default). 1: TX_SEQUENCE interrupt is enabled."]
        #[inline(always)]
        pub const fn set_tx_ie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "RX_IE: interrupt enable on RX_SEQUENCE signal: 0: RX_SEQUENCE interrupt is disabled (default). 1: RX_SEQUENCE interrupt is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn rx_ie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "RX_IE: interrupt enable on RX_SEQUENCE signal: 0: RX_SEQUENCE interrupt is disabled (default). 1: RX_SEQUENCE interrupt is enabled."]
        #[inline(always)]
        pub const fn set_rx_ie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for BlerxtxIer {
        #[inline(always)]
        fn default() -> BlerxtxIer {
            BlerxtxIer(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for BlerxtxIer {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("BlerxtxIer")
                .field("tx_ie", &self.tx_ie())
                .field("rx_ie", &self.rx_ie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for BlerxtxIer {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "BlerxtxIer {{ tx_ie: {=bool:?}, rx_ie: {=bool:?} }}",
                self.tx_ie(),
                self.rx_ie()
            )
        }
    }
    #[doc = "MR_BLE RX/TX sequence information detection event register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BlerxtxIevr(pub u32);
    impl BlerxtxIevr {
        #[doc = "TX_IEV: interrupt polarity event on TX_SEQUENCE signal: 0: detection on falling edge / low level (default). 1: detection on rising edge / high level."]
        #[must_use]
        #[inline(always)]
        pub const fn tx_iev(&self) -> super::vals::Iev {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Iev::from_bits(val as u8)
        }
        #[doc = "TX_IEV: interrupt polarity event on TX_SEQUENCE signal: 0: detection on falling edge / low level (default). 1: detection on rising edge / high level."]
        #[inline(always)]
        pub const fn set_tx_iev(&mut self, val: super::vals::Iev) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "RX_IEV: interrupt polarity event on RX_SEQUENCE signal: 0: detection on falling edge / low level (default). 1: detection on rising edge / high level."]
        #[must_use]
        #[inline(always)]
        pub const fn rx_iev(&self) -> super::vals::Iev {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Iev::from_bits(val as u8)
        }
        #[doc = "RX_IEV: interrupt polarity event on RX_SEQUENCE signal: 0: detection on falling edge / low level (default). 1: detection on rising edge / high level."]
        #[inline(always)]
        pub const fn set_rx_iev(&mut self, val: super::vals::Iev) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
    }
    impl Default for BlerxtxIevr {
        #[inline(always)]
        fn default() -> BlerxtxIevr {
            BlerxtxIevr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for BlerxtxIevr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("BlerxtxIevr")
                .field("tx_iev", &self.tx_iev())
                .field("rx_iev", &self.rx_iev())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for BlerxtxIevr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "BlerxtxIevr {{ tx_iev: {:?}, rx_iev: {:?} }}",
                self.tx_iev(),
                self.rx_iev()
            )
        }
    }
    #[doc = "MR_BLE RX/TX sequence information detection status and clear register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct BlerxtxIscr(pub u8);
    impl BlerxtxIscr {
        #[doc = "TX_ISC:interrupt status on TX_SEQUENCE signal (can be a rising or a falling edge depending on BLERXTX_IEVR and BLERXTX_IBER): 0: no activity on TX_SEQUENCE detected. 1: activity on TX_SEQUENCE occurred."]
        #[must_use]
        #[inline(always)]
        pub const fn tx_isc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TX_ISC:interrupt status on TX_SEQUENCE signal (can be a rising or a falling edge depending on BLERXTX_IEVR and BLERXTX_IBER): 0: no activity on TX_SEQUENCE detected. 1: activity on TX_SEQUENCE occurred."]
        #[inline(always)]
        pub const fn set_tx_isc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u8) & 0x01) << 0usize);
        }
        #[doc = "RX_ISC: interrupt status on RX_SEQUENCE signal (can be a rising or a falling edge depending on BLERXTX_IEVR and BLERXTX_IBER): 0: no activity on RX_SEQUENCE detected. 1: activity on RX_SEQUENCE occurred."]
        #[must_use]
        #[inline(always)]
        pub const fn rx_isc(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "RX_ISC: interrupt status on RX_SEQUENCE signal (can be a rising or a falling edge depending on BLERXTX_IEVR and BLERXTX_IBER): 0: no activity on RX_SEQUENCE detected. 1: activity on RX_SEQUENCE occurred."]
        #[inline(always)]
        pub const fn set_rx_isc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u8) & 0x01) << 1usize);
        }
        #[doc = "Interrupt edge status on RADIO_TX_SEQUENCE signal (0 = falling edge detected, 1 = rising edge detected; only on STM32WB05/09)"]
        #[must_use]
        #[inline(always)]
        pub const fn tx_isedge(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Interrupt edge status on RADIO_TX_SEQUENCE signal (0 = falling edge detected, 1 = rising edge detected; only on STM32WB05/09)"]
        #[inline(always)]
        pub const fn set_tx_isedge(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u8) & 0x01) << 2usize);
        }
        #[doc = "Interrupt edge status on RADIO_RX_SEQUENCE signal (0 = falling edge detected, 1 = rising edge detected; only on STM32WB05/09)"]
        #[must_use]
        #[inline(always)]
        pub const fn rx_isedge(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Interrupt edge status on RADIO_RX_SEQUENCE signal (0 = falling edge detected, 1 = rising edge detected; only on STM32WB05/09)"]
        #[inline(always)]
        pub const fn set_rx_isedge(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u8) & 0x01) << 3usize);
        }
    }
    impl Default for BlerxtxIscr {
        #[inline(always)]
        fn default() -> BlerxtxIscr {
            BlerxtxIscr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for BlerxtxIscr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("BlerxtxIscr")
                .field("tx_isc", &self.tx_isc())
                .field("rx_isc", &self.rx_isc())
                .field("tx_isedge", &self.tx_isedge())
                .field("rx_isedge", &self.rx_isedge())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for BlerxtxIscr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "BlerxtxIscr {{ tx_isc: {=bool:?}, rx_isc: {=bool:?}, tx_isedge: {=bool:?}, rx_isedge: {=bool:?} }}",
                self.tx_isc(),
                self.rx_isc(),
                self.tx_isedge(),
                self.rx_isedge()
            )
        }
    }
    #[doc = "Die ID register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct DieId(pub u32);
    impl DieId {
        #[doc = "Cut revision (metal fix)."]
        #[must_use]
        #[inline(always)]
        pub const fn revision(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Cut revision (metal fix)."]
        #[inline(always)]
        pub const fn set_revision(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Cut version."]
        #[must_use]
        #[inline(always)]
        pub const fn version(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x0f;
            val as u8
        }
        #[doc = "Cut version."]
        #[inline(always)]
        pub const fn set_version(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 4usize)) | (((val as u32) & 0x0f) << 4usize);
        }
        #[doc = "Product version. May be used to discriminate several version of a same digital BLE LPH device embedding different analog versions."]
        #[must_use]
        #[inline(always)]
        pub const fn product(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "Product version. May be used to discriminate several version of a same digital BLE LPH device embedding different analog versions."]
        #[inline(always)]
        pub const fn set_product(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
    }
    impl Default for DieId {
        #[inline(always)]
        fn default() -> DieId {
            DieId(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for DieId {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("DieId")
                .field("revision", &self.revision())
                .field("version", &self.version())
                .field("product", &self.product())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for DieId {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "DieId {{ revision: {=u8:?}, version: {=u8:?}, product: {=u8:?} }}",
                self.revision(),
                self.version(),
                self.product()
            )
        }
    }
    #[doc = "I/O analog switch control register (only on STM32WB06/07)"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct GpioSwaCtrl(pub u32);
    impl GpioSwaCtrl {
        #[doc = "Select the analog feature on PB14 (in analog mode) between ATB1 and PVD"]
        #[must_use]
        #[inline(always)]
        pub const fn atb1_npvd(&self) -> super::vals::Atb1Npvd {
            let val = (self.0 >> 0usize) & 0x01;
            super::vals::Atb1Npvd::from_bits(val as u8)
        }
        #[doc = "Select the analog feature on PB14 (in analog mode) between ATB1 and PVD"]
        #[inline(always)]
        pub const fn set_atb1_npvd(&mut self, val: super::vals::Atb1Npvd) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val.to_bits() as u32) & 0x01) << 0usize);
        }
        #[doc = "Select the analog feature on PB2/PB3 (in analog mode) between external capacitors for PGA and VINM/P0 for ADC"]
        #[must_use]
        #[inline(always)]
        pub const fn pgacap_nvin0(&self) -> super::vals::PgacapNvin0 {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::PgacapNvin0::from_bits(val as u8)
        }
        #[doc = "Select the analog feature on PB2/PB3 (in analog mode) between external capacitors for PGA and VINM/P0 for ADC"]
        #[inline(always)]
        pub const fn set_pgacap_nvin0(&mut self, val: super::vals::PgacapNvin0) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
    }
    impl Default for GpioSwaCtrl {
        #[inline(always)]
        fn default() -> GpioSwaCtrl {
            GpioSwaCtrl(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for GpioSwaCtrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("GpioSwaCtrl")
                .field("atb1_npvd", &self.atb1_npvd())
                .field("pgacap_nvin0", &self.pgacap_nvin0())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for GpioSwaCtrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "GpioSwaCtrl {{ atb1_npvd: {:?}, pgacap_nvin0: {:?} }}",
                self.atb1_npvd(),
                self.pgacap_nvin0()
            )
        }
    }
    #[doc = "I2C Fast-mode Plus pin capability control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct I2cFmpCtrl(pub u32);
    impl I2cFmpCtrl {
        #[doc = "Fast-mode Plus driving capability on PA0 (I2C1_SCL)"]
        #[must_use]
        #[inline(always)]
        pub const fn pa0_fmp(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Fast-mode Plus driving capability on PA0 (I2C1_SCL)"]
        #[inline(always)]
        pub const fn set_pa0_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Fast-mode Plus driving capability on PA1 (I2C1_SDA)"]
        #[must_use]
        #[inline(always)]
        pub const fn pa1_fmp(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Fast-mode Plus driving capability on PA1 (I2C1_SDA)"]
        #[inline(always)]
        pub const fn set_pa1_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Fast-mode Plus driving capability on PB6 (I2C1_SCL on STM32WB05/09, I2C2_SCL on STM32WB06/07)"]
        #[must_use]
        #[inline(always)]
        pub const fn pb6_fmp(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Fast-mode Plus driving capability on PB6 (I2C1_SCL on STM32WB05/09, I2C2_SCL on STM32WB06/07)"]
        #[inline(always)]
        pub const fn set_pb6_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Fast-mode Plus driving capability on PB7 (I2C1_SDA on STM32WB05/09, I2C2_SDA on STM32WB06/07)"]
        #[must_use]
        #[inline(always)]
        pub const fn pb7_fmp(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Fast-mode Plus driving capability on PB7 (I2C1_SDA on STM32WB05/09, I2C2_SDA on STM32WB06/07)"]
        #[inline(always)]
        pub const fn set_pb7_fmp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for I2cFmpCtrl {
        #[inline(always)]
        fn default() -> I2cFmpCtrl {
            I2cFmpCtrl(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for I2cFmpCtrl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("I2cFmpCtrl")
                .field("pa0_fmp", &self.pa0_fmp())
                .field("pa1_fmp", &self.pa1_fmp())
                .field("pb6_fmp", &self.pb6_fmp())
                .field("pb7_fmp", &self.pb7_fmp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for I2cFmpCtrl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "I2cFmpCtrl {{ pa0_fmp: {=bool:?}, pa1_fmp: {=bool:?}, pb6_fmp: {=bool:?}, pb7_fmp: {=bool:?} }}",
                self.pa0_fmp(),
                self.pa1_fmp(),
                self.pb6_fmp(),
                self.pb7_fmp()
            )
        }
    }
    #[doc = "I/O interrupt detection type register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IoDtr(pub u32);
    impl IoDtr {
        #[doc = "Interrupt detection type for port A I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[must_use]
        #[inline(always)]
        pub const fn pa_dt(&self, n: usize) -> super::vals::Dt {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Dt::from_bits(val as u8)
        }
        #[doc = "Interrupt detection type for port A I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[inline(always)]
        pub const fn set_pa_dt(&mut self, n: usize, val: super::vals::Dt) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
        #[doc = "Interrupt detection type for port B I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[must_use]
        #[inline(always)]
        pub const fn pb_dt(&self, n: usize) -> super::vals::Dt {
            assert!(n < 16usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Dt::from_bits(val as u8)
        }
        #[doc = "Interrupt detection type for port B I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[inline(always)]
        pub const fn set_pb_dt(&mut self, n: usize, val: super::vals::Dt) {
            assert!(n < 16usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
    }
    impl Default for IoDtr {
        #[inline(always)]
        fn default() -> IoDtr {
            IoDtr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for IoDtr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("IoDtr")
                .field("pa_dt[0]", &self.pa_dt(0usize))
                .field("pa_dt[1]", &self.pa_dt(1usize))
                .field("pa_dt[2]", &self.pa_dt(2usize))
                .field("pa_dt[3]", &self.pa_dt(3usize))
                .field("pa_dt[4]", &self.pa_dt(4usize))
                .field("pa_dt[5]", &self.pa_dt(5usize))
                .field("pa_dt[6]", &self.pa_dt(6usize))
                .field("pa_dt[7]", &self.pa_dt(7usize))
                .field("pa_dt[8]", &self.pa_dt(8usize))
                .field("pa_dt[9]", &self.pa_dt(9usize))
                .field("pa_dt[10]", &self.pa_dt(10usize))
                .field("pa_dt[11]", &self.pa_dt(11usize))
                .field("pa_dt[12]", &self.pa_dt(12usize))
                .field("pa_dt[13]", &self.pa_dt(13usize))
                .field("pa_dt[14]", &self.pa_dt(14usize))
                .field("pa_dt[15]", &self.pa_dt(15usize))
                .field("pb_dt[0]", &self.pb_dt(0usize))
                .field("pb_dt[1]", &self.pb_dt(1usize))
                .field("pb_dt[2]", &self.pb_dt(2usize))
                .field("pb_dt[3]", &self.pb_dt(3usize))
                .field("pb_dt[4]", &self.pb_dt(4usize))
                .field("pb_dt[5]", &self.pb_dt(5usize))
                .field("pb_dt[6]", &self.pb_dt(6usize))
                .field("pb_dt[7]", &self.pb_dt(7usize))
                .field("pb_dt[8]", &self.pb_dt(8usize))
                .field("pb_dt[9]", &self.pb_dt(9usize))
                .field("pb_dt[10]", &self.pb_dt(10usize))
                .field("pb_dt[11]", &self.pb_dt(11usize))
                .field("pb_dt[12]", &self.pb_dt(12usize))
                .field("pb_dt[13]", &self.pb_dt(13usize))
                .field("pb_dt[14]", &self.pb_dt(14usize))
                .field("pb_dt[15]", &self.pb_dt(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for IoDtr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "IoDtr {{ pa_dt[0]: {:?}, pa_dt[1]: {:?}, pa_dt[2]: {:?}, pa_dt[3]: {:?}, pa_dt[4]: {:?}, pa_dt[5]: {:?}, pa_dt[6]: {:?}, pa_dt[7]: {:?}, pa_dt[8]: {:?}, pa_dt[9]: {:?}, pa_dt[10]: {:?}, pa_dt[11]: {:?}, pa_dt[12]: {:?}, pa_dt[13]: {:?}, pa_dt[14]: {:?}, pa_dt[15]: {:?}, pb_dt[0]: {:?}, pb_dt[1]: {:?}, pb_dt[2]: {:?}, pb_dt[3]: {:?}, pb_dt[4]: {:?}, pb_dt[5]: {:?}, pb_dt[6]: {:?}, pb_dt[7]: {:?}, pb_dt[8]: {:?}, pb_dt[9]: {:?}, pb_dt[10]: {:?}, pb_dt[11]: {:?}, pb_dt[12]: {:?}, pb_dt[13]: {:?}, pb_dt[14]: {:?}, pb_dt[15]: {:?} }}",
                self.pa_dt(0usize),
                self.pa_dt(1usize),
                self.pa_dt(2usize),
                self.pa_dt(3usize),
                self.pa_dt(4usize),
                self.pa_dt(5usize),
                self.pa_dt(6usize),
                self.pa_dt(7usize),
                self.pa_dt(8usize),
                self.pa_dt(9usize),
                self.pa_dt(10usize),
                self.pa_dt(11usize),
                self.pa_dt(12usize),
                self.pa_dt(13usize),
                self.pa_dt(14usize),
                self.pa_dt(15usize),
                self.pb_dt(0usize),
                self.pb_dt(1usize),
                self.pb_dt(2usize),
                self.pb_dt(3usize),
                self.pb_dt(4usize),
                self.pb_dt(5usize),
                self.pb_dt(6usize),
                self.pb_dt(7usize),
                self.pb_dt(8usize),
                self.pb_dt(9usize),
                self.pb_dt(10usize),
                self.pb_dt(11usize),
                self.pb_dt(12usize),
                self.pb_dt(13usize),
                self.pb_dt(14usize),
                self.pb_dt(15usize)
            )
        }
    }
    #[doc = "I/O interrupt edge register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IoIber(pub u32);
    impl IoIber {
        #[doc = "Interrupt edge selection for port A I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[must_use]
        #[inline(always)]
        pub const fn pa_ibe(&self, n: usize) -> super::vals::Ibe {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Ibe::from_bits(val as u8)
        }
        #[doc = "Interrupt edge selection for port A I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[inline(always)]
        pub const fn set_pa_ibe(&mut self, n: usize, val: super::vals::Ibe) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
        #[doc = "Interrupt edge selection for port B I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[must_use]
        #[inline(always)]
        pub const fn pb_ibe(&self, n: usize) -> super::vals::Ibe {
            assert!(n < 16usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Ibe::from_bits(val as u8)
        }
        #[doc = "Interrupt edge selection for port B I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[inline(always)]
        pub const fn set_pb_ibe(&mut self, n: usize, val: super::vals::Ibe) {
            assert!(n < 16usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
    }
    impl Default for IoIber {
        #[inline(always)]
        fn default() -> IoIber {
            IoIber(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for IoIber {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("IoIber")
                .field("pa_ibe[0]", &self.pa_ibe(0usize))
                .field("pa_ibe[1]", &self.pa_ibe(1usize))
                .field("pa_ibe[2]", &self.pa_ibe(2usize))
                .field("pa_ibe[3]", &self.pa_ibe(3usize))
                .field("pa_ibe[4]", &self.pa_ibe(4usize))
                .field("pa_ibe[5]", &self.pa_ibe(5usize))
                .field("pa_ibe[6]", &self.pa_ibe(6usize))
                .field("pa_ibe[7]", &self.pa_ibe(7usize))
                .field("pa_ibe[8]", &self.pa_ibe(8usize))
                .field("pa_ibe[9]", &self.pa_ibe(9usize))
                .field("pa_ibe[10]", &self.pa_ibe(10usize))
                .field("pa_ibe[11]", &self.pa_ibe(11usize))
                .field("pa_ibe[12]", &self.pa_ibe(12usize))
                .field("pa_ibe[13]", &self.pa_ibe(13usize))
                .field("pa_ibe[14]", &self.pa_ibe(14usize))
                .field("pa_ibe[15]", &self.pa_ibe(15usize))
                .field("pb_ibe[0]", &self.pb_ibe(0usize))
                .field("pb_ibe[1]", &self.pb_ibe(1usize))
                .field("pb_ibe[2]", &self.pb_ibe(2usize))
                .field("pb_ibe[3]", &self.pb_ibe(3usize))
                .field("pb_ibe[4]", &self.pb_ibe(4usize))
                .field("pb_ibe[5]", &self.pb_ibe(5usize))
                .field("pb_ibe[6]", &self.pb_ibe(6usize))
                .field("pb_ibe[7]", &self.pb_ibe(7usize))
                .field("pb_ibe[8]", &self.pb_ibe(8usize))
                .field("pb_ibe[9]", &self.pb_ibe(9usize))
                .field("pb_ibe[10]", &self.pb_ibe(10usize))
                .field("pb_ibe[11]", &self.pb_ibe(11usize))
                .field("pb_ibe[12]", &self.pb_ibe(12usize))
                .field("pb_ibe[13]", &self.pb_ibe(13usize))
                .field("pb_ibe[14]", &self.pb_ibe(14usize))
                .field("pb_ibe[15]", &self.pb_ibe(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for IoIber {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "IoIber {{ pa_ibe[0]: {:?}, pa_ibe[1]: {:?}, pa_ibe[2]: {:?}, pa_ibe[3]: {:?}, pa_ibe[4]: {:?}, pa_ibe[5]: {:?}, pa_ibe[6]: {:?}, pa_ibe[7]: {:?}, pa_ibe[8]: {:?}, pa_ibe[9]: {:?}, pa_ibe[10]: {:?}, pa_ibe[11]: {:?}, pa_ibe[12]: {:?}, pa_ibe[13]: {:?}, pa_ibe[14]: {:?}, pa_ibe[15]: {:?}, pb_ibe[0]: {:?}, pb_ibe[1]: {:?}, pb_ibe[2]: {:?}, pb_ibe[3]: {:?}, pb_ibe[4]: {:?}, pb_ibe[5]: {:?}, pb_ibe[6]: {:?}, pb_ibe[7]: {:?}, pb_ibe[8]: {:?}, pb_ibe[9]: {:?}, pb_ibe[10]: {:?}, pb_ibe[11]: {:?}, pb_ibe[12]: {:?}, pb_ibe[13]: {:?}, pb_ibe[14]: {:?}, pb_ibe[15]: {:?} }}",
                self.pa_ibe(0usize),
                self.pa_ibe(1usize),
                self.pa_ibe(2usize),
                self.pa_ibe(3usize),
                self.pa_ibe(4usize),
                self.pa_ibe(5usize),
                self.pa_ibe(6usize),
                self.pa_ibe(7usize),
                self.pa_ibe(8usize),
                self.pa_ibe(9usize),
                self.pa_ibe(10usize),
                self.pa_ibe(11usize),
                self.pa_ibe(12usize),
                self.pa_ibe(13usize),
                self.pa_ibe(14usize),
                self.pa_ibe(15usize),
                self.pb_ibe(0usize),
                self.pb_ibe(1usize),
                self.pb_ibe(2usize),
                self.pb_ibe(3usize),
                self.pb_ibe(4usize),
                self.pb_ibe(5usize),
                self.pb_ibe(6usize),
                self.pb_ibe(7usize),
                self.pb_ibe(8usize),
                self.pb_ibe(9usize),
                self.pb_ibe(10usize),
                self.pb_ibe(11usize),
                self.pb_ibe(12usize),
                self.pb_ibe(13usize),
                self.pb_ibe(14usize),
                self.pb_ibe(15usize)
            )
        }
    }
    #[doc = "I/O interrupt enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IoIer(pub u32);
    impl IoIer {
        #[doc = "Interrupt enable for port A I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[must_use]
        #[inline(always)]
        pub const fn pa_ie(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Interrupt enable for port A I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[inline(always)]
        pub const fn set_pa_ie(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Interrupt enable for port B I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[must_use]
        #[inline(always)]
        pub const fn pb_ie(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Interrupt enable for port B I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[inline(always)]
        pub const fn set_pb_ie(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for IoIer {
        #[inline(always)]
        fn default() -> IoIer {
            IoIer(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for IoIer {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("IoIer")
                .field("pa_ie[0]", &self.pa_ie(0usize))
                .field("pa_ie[1]", &self.pa_ie(1usize))
                .field("pa_ie[2]", &self.pa_ie(2usize))
                .field("pa_ie[3]", &self.pa_ie(3usize))
                .field("pa_ie[4]", &self.pa_ie(4usize))
                .field("pa_ie[5]", &self.pa_ie(5usize))
                .field("pa_ie[6]", &self.pa_ie(6usize))
                .field("pa_ie[7]", &self.pa_ie(7usize))
                .field("pa_ie[8]", &self.pa_ie(8usize))
                .field("pa_ie[9]", &self.pa_ie(9usize))
                .field("pa_ie[10]", &self.pa_ie(10usize))
                .field("pa_ie[11]", &self.pa_ie(11usize))
                .field("pa_ie[12]", &self.pa_ie(12usize))
                .field("pa_ie[13]", &self.pa_ie(13usize))
                .field("pa_ie[14]", &self.pa_ie(14usize))
                .field("pa_ie[15]", &self.pa_ie(15usize))
                .field("pb_ie[0]", &self.pb_ie(0usize))
                .field("pb_ie[1]", &self.pb_ie(1usize))
                .field("pb_ie[2]", &self.pb_ie(2usize))
                .field("pb_ie[3]", &self.pb_ie(3usize))
                .field("pb_ie[4]", &self.pb_ie(4usize))
                .field("pb_ie[5]", &self.pb_ie(5usize))
                .field("pb_ie[6]", &self.pb_ie(6usize))
                .field("pb_ie[7]", &self.pb_ie(7usize))
                .field("pb_ie[8]", &self.pb_ie(8usize))
                .field("pb_ie[9]", &self.pb_ie(9usize))
                .field("pb_ie[10]", &self.pb_ie(10usize))
                .field("pb_ie[11]", &self.pb_ie(11usize))
                .field("pb_ie[12]", &self.pb_ie(12usize))
                .field("pb_ie[13]", &self.pb_ie(13usize))
                .field("pb_ie[14]", &self.pb_ie(14usize))
                .field("pb_ie[15]", &self.pb_ie(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for IoIer {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "IoIer {{ pa_ie[0]: {=bool:?}, pa_ie[1]: {=bool:?}, pa_ie[2]: {=bool:?}, pa_ie[3]: {=bool:?}, pa_ie[4]: {=bool:?}, pa_ie[5]: {=bool:?}, pa_ie[6]: {=bool:?}, pa_ie[7]: {=bool:?}, pa_ie[8]: {=bool:?}, pa_ie[9]: {=bool:?}, pa_ie[10]: {=bool:?}, pa_ie[11]: {=bool:?}, pa_ie[12]: {=bool:?}, pa_ie[13]: {=bool:?}, pa_ie[14]: {=bool:?}, pa_ie[15]: {=bool:?}, pb_ie[0]: {=bool:?}, pb_ie[1]: {=bool:?}, pb_ie[2]: {=bool:?}, pb_ie[3]: {=bool:?}, pb_ie[4]: {=bool:?}, pb_ie[5]: {=bool:?}, pb_ie[6]: {=bool:?}, pb_ie[7]: {=bool:?}, pb_ie[8]: {=bool:?}, pb_ie[9]: {=bool:?}, pb_ie[10]: {=bool:?}, pb_ie[11]: {=bool:?}, pb_ie[12]: {=bool:?}, pb_ie[13]: {=bool:?}, pb_ie[14]: {=bool:?}, pb_ie[15]: {=bool:?} }}",
                self.pa_ie(0usize),
                self.pa_ie(1usize),
                self.pa_ie(2usize),
                self.pa_ie(3usize),
                self.pa_ie(4usize),
                self.pa_ie(5usize),
                self.pa_ie(6usize),
                self.pa_ie(7usize),
                self.pa_ie(8usize),
                self.pa_ie(9usize),
                self.pa_ie(10usize),
                self.pa_ie(11usize),
                self.pa_ie(12usize),
                self.pa_ie(13usize),
                self.pa_ie(14usize),
                self.pa_ie(15usize),
                self.pb_ie(0usize),
                self.pb_ie(1usize),
                self.pb_ie(2usize),
                self.pb_ie(3usize),
                self.pb_ie(4usize),
                self.pb_ie(5usize),
                self.pb_ie(6usize),
                self.pb_ie(7usize),
                self.pb_ie(8usize),
                self.pb_ie(9usize),
                self.pb_ie(10usize),
                self.pb_ie(11usize),
                self.pb_ie(12usize),
                self.pb_ie(13usize),
                self.pb_ie(14usize),
                self.pb_ie(15usize)
            )
        }
    }
    #[doc = "I/O interrupt polarity event register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IoIevr(pub u32);
    impl IoIevr {
        #[doc = "Interrupt polarity event for port A I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[must_use]
        #[inline(always)]
        pub const fn pa_iev(&self, n: usize) -> super::vals::Iev {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Iev::from_bits(val as u8)
        }
        #[doc = "Interrupt polarity event for port A I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[inline(always)]
        pub const fn set_pa_iev(&mut self, n: usize, val: super::vals::Iev) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
        #[doc = "Interrupt polarity event for port B I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[must_use]
        #[inline(always)]
        pub const fn pb_iev(&self, n: usize) -> super::vals::Iev {
            assert!(n < 16usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            super::vals::Iev::from_bits(val as u8)
        }
        #[doc = "Interrupt polarity event for port B I/Os. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[inline(always)]
        pub const fn set_pb_iev(&mut self, n: usize, val: super::vals::Iev) {
            assert!(n < 16usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val.to_bits() as u32) & 0x01) << offs);
        }
    }
    impl Default for IoIevr {
        #[inline(always)]
        fn default() -> IoIevr {
            IoIevr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for IoIevr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("IoIevr")
                .field("pa_iev[0]", &self.pa_iev(0usize))
                .field("pa_iev[1]", &self.pa_iev(1usize))
                .field("pa_iev[2]", &self.pa_iev(2usize))
                .field("pa_iev[3]", &self.pa_iev(3usize))
                .field("pa_iev[4]", &self.pa_iev(4usize))
                .field("pa_iev[5]", &self.pa_iev(5usize))
                .field("pa_iev[6]", &self.pa_iev(6usize))
                .field("pa_iev[7]", &self.pa_iev(7usize))
                .field("pa_iev[8]", &self.pa_iev(8usize))
                .field("pa_iev[9]", &self.pa_iev(9usize))
                .field("pa_iev[10]", &self.pa_iev(10usize))
                .field("pa_iev[11]", &self.pa_iev(11usize))
                .field("pa_iev[12]", &self.pa_iev(12usize))
                .field("pa_iev[13]", &self.pa_iev(13usize))
                .field("pa_iev[14]", &self.pa_iev(14usize))
                .field("pa_iev[15]", &self.pa_iev(15usize))
                .field("pb_iev[0]", &self.pb_iev(0usize))
                .field("pb_iev[1]", &self.pb_iev(1usize))
                .field("pb_iev[2]", &self.pb_iev(2usize))
                .field("pb_iev[3]", &self.pb_iev(3usize))
                .field("pb_iev[4]", &self.pb_iev(4usize))
                .field("pb_iev[5]", &self.pb_iev(5usize))
                .field("pb_iev[6]", &self.pb_iev(6usize))
                .field("pb_iev[7]", &self.pb_iev(7usize))
                .field("pb_iev[8]", &self.pb_iev(8usize))
                .field("pb_iev[9]", &self.pb_iev(9usize))
                .field("pb_iev[10]", &self.pb_iev(10usize))
                .field("pb_iev[11]", &self.pb_iev(11usize))
                .field("pb_iev[12]", &self.pb_iev(12usize))
                .field("pb_iev[13]", &self.pb_iev(13usize))
                .field("pb_iev[14]", &self.pb_iev(14usize))
                .field("pb_iev[15]", &self.pb_iev(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for IoIevr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "IoIevr {{ pa_iev[0]: {:?}, pa_iev[1]: {:?}, pa_iev[2]: {:?}, pa_iev[3]: {:?}, pa_iev[4]: {:?}, pa_iev[5]: {:?}, pa_iev[6]: {:?}, pa_iev[7]: {:?}, pa_iev[8]: {:?}, pa_iev[9]: {:?}, pa_iev[10]: {:?}, pa_iev[11]: {:?}, pa_iev[12]: {:?}, pa_iev[13]: {:?}, pa_iev[14]: {:?}, pa_iev[15]: {:?}, pb_iev[0]: {:?}, pb_iev[1]: {:?}, pb_iev[2]: {:?}, pb_iev[3]: {:?}, pb_iev[4]: {:?}, pb_iev[5]: {:?}, pb_iev[6]: {:?}, pb_iev[7]: {:?}, pb_iev[8]: {:?}, pb_iev[9]: {:?}, pb_iev[10]: {:?}, pb_iev[11]: {:?}, pb_iev[12]: {:?}, pb_iev[13]: {:?}, pb_iev[14]: {:?}, pb_iev[15]: {:?} }}",
                self.pa_iev(0usize),
                self.pa_iev(1usize),
                self.pa_iev(2usize),
                self.pa_iev(3usize),
                self.pa_iev(4usize),
                self.pa_iev(5usize),
                self.pa_iev(6usize),
                self.pa_iev(7usize),
                self.pa_iev(8usize),
                self.pa_iev(9usize),
                self.pa_iev(10usize),
                self.pa_iev(11usize),
                self.pa_iev(12usize),
                self.pa_iev(13usize),
                self.pa_iev(14usize),
                self.pa_iev(15usize),
                self.pb_iev(0usize),
                self.pb_iev(1usize),
                self.pb_iev(2usize),
                self.pb_iev(3usize),
                self.pb_iev(4usize),
                self.pb_iev(5usize),
                self.pb_iev(6usize),
                self.pb_iev(7usize),
                self.pb_iev(8usize),
                self.pb_iev(9usize),
                self.pb_iev(10usize),
                self.pb_iev(11usize),
                self.pb_iev(12usize),
                self.pb_iev(13usize),
                self.pb_iev(14usize),
                self.pb_iev(15usize)
            )
        }
    }
    #[doc = "I/O interrupt status and clear register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IoIscr(pub u32);
    impl IoIscr {
        #[doc = "Interrupt status (before mask) for port A I/Os, cleared by writing 1. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[must_use]
        #[inline(always)]
        pub const fn pa_isc(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Interrupt status (before mask) for port A I/Os, cleared by writing 1. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[inline(always)]
        pub const fn set_pa_isc(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Interrupt status (before mask) for port B I/Os, cleared by writing 1. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[must_use]
        #[inline(always)]
        pub const fn pb_isc(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 16usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Interrupt status (before mask) for port B I/Os, cleared by writing 1. PA4..7, PA12..15 and PB8..11 only on STM32WB06/07."]
        #[inline(always)]
        pub const fn set_pb_isc(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 16usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for IoIscr {
        #[inline(always)]
        fn default() -> IoIscr {
            IoIscr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for IoIscr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("IoIscr")
                .field("pa_isc[0]", &self.pa_isc(0usize))
                .field("pa_isc[1]", &self.pa_isc(1usize))
                .field("pa_isc[2]", &self.pa_isc(2usize))
                .field("pa_isc[3]", &self.pa_isc(3usize))
                .field("pa_isc[4]", &self.pa_isc(4usize))
                .field("pa_isc[5]", &self.pa_isc(5usize))
                .field("pa_isc[6]", &self.pa_isc(6usize))
                .field("pa_isc[7]", &self.pa_isc(7usize))
                .field("pa_isc[8]", &self.pa_isc(8usize))
                .field("pa_isc[9]", &self.pa_isc(9usize))
                .field("pa_isc[10]", &self.pa_isc(10usize))
                .field("pa_isc[11]", &self.pa_isc(11usize))
                .field("pa_isc[12]", &self.pa_isc(12usize))
                .field("pa_isc[13]", &self.pa_isc(13usize))
                .field("pa_isc[14]", &self.pa_isc(14usize))
                .field("pa_isc[15]", &self.pa_isc(15usize))
                .field("pb_isc[0]", &self.pb_isc(0usize))
                .field("pb_isc[1]", &self.pb_isc(1usize))
                .field("pb_isc[2]", &self.pb_isc(2usize))
                .field("pb_isc[3]", &self.pb_isc(3usize))
                .field("pb_isc[4]", &self.pb_isc(4usize))
                .field("pb_isc[5]", &self.pb_isc(5usize))
                .field("pb_isc[6]", &self.pb_isc(6usize))
                .field("pb_isc[7]", &self.pb_isc(7usize))
                .field("pb_isc[8]", &self.pb_isc(8usize))
                .field("pb_isc[9]", &self.pb_isc(9usize))
                .field("pb_isc[10]", &self.pb_isc(10usize))
                .field("pb_isc[11]", &self.pb_isc(11usize))
                .field("pb_isc[12]", &self.pb_isc(12usize))
                .field("pb_isc[13]", &self.pb_isc(13usize))
                .field("pb_isc[14]", &self.pb_isc(14usize))
                .field("pb_isc[15]", &self.pb_isc(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for IoIscr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "IoIscr {{ pa_isc[0]: {=bool:?}, pa_isc[1]: {=bool:?}, pa_isc[2]: {=bool:?}, pa_isc[3]: {=bool:?}, pa_isc[4]: {=bool:?}, pa_isc[5]: {=bool:?}, pa_isc[6]: {=bool:?}, pa_isc[7]: {=bool:?}, pa_isc[8]: {=bool:?}, pa_isc[9]: {=bool:?}, pa_isc[10]: {=bool:?}, pa_isc[11]: {=bool:?}, pa_isc[12]: {=bool:?}, pa_isc[13]: {=bool:?}, pa_isc[14]: {=bool:?}, pa_isc[15]: {=bool:?}, pb_isc[0]: {=bool:?}, pb_isc[1]: {=bool:?}, pb_isc[2]: {=bool:?}, pb_isc[3]: {=bool:?}, pb_isc[4]: {=bool:?}, pb_isc[5]: {=bool:?}, pb_isc[6]: {=bool:?}, pb_isc[7]: {=bool:?}, pb_isc[8]: {=bool:?}, pb_isc[9]: {=bool:?}, pb_isc[10]: {=bool:?}, pb_isc[11]: {=bool:?}, pb_isc[12]: {=bool:?}, pb_isc[13]: {=bool:?}, pb_isc[14]: {=bool:?}, pb_isc[15]: {=bool:?} }}",
                self.pa_isc(0usize),
                self.pa_isc(1usize),
                self.pa_isc(2usize),
                self.pa_isc(3usize),
                self.pa_isc(4usize),
                self.pa_isc(5usize),
                self.pa_isc(6usize),
                self.pa_isc(7usize),
                self.pa_isc(8usize),
                self.pa_isc(9usize),
                self.pa_isc(10usize),
                self.pa_isc(11usize),
                self.pa_isc(12usize),
                self.pa_isc(13usize),
                self.pa_isc(14usize),
                self.pa_isc(15usize),
                self.pb_isc(0usize),
                self.pb_isc(1usize),
                self.pb_isc(2usize),
                self.pb_isc(3usize),
                self.pb_isc(4usize),
                self.pb_isc(5usize),
                self.pb_isc(6usize),
                self.pb_isc(7usize),
                self.pb_isc(8usize),
                self.pb_isc(9usize),
                self.pb_isc(10usize),
                self.pb_isc(11usize),
                self.pb_isc(12usize),
                self.pb_isc(13usize),
                self.pb_isc(14usize),
                self.pb_isc(15usize)
            )
        }
    }
    #[doc = "JTAG ID register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct JtagId(pub u32);
    impl JtagId {
        #[doc = "Manufacturer ID."]
        #[must_use]
        #[inline(always)]
        pub const fn manuf_id(&self) -> u16 {
            let val = (self.0 >> 1usize) & 0x07ff;
            val as u16
        }
        #[doc = "Manufacturer ID."]
        #[inline(always)]
        pub const fn set_manuf_id(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 1usize)) | (((val as u32) & 0x07ff) << 1usize);
        }
        #[doc = "Part number."]
        #[must_use]
        #[inline(always)]
        pub const fn part_number(&self) -> u16 {
            let val = (self.0 >> 12usize) & 0xffff;
            val as u16
        }
        #[doc = "Part number."]
        #[inline(always)]
        pub const fn set_part_number(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 12usize)) | (((val as u32) & 0xffff) << 12usize);
        }
        #[doc = "Version."]
        #[must_use]
        #[inline(always)]
        pub const fn version_number(&self) -> u8 {
            let val = (self.0 >> 28usize) & 0x0f;
            val as u8
        }
        #[doc = "Version."]
        #[inline(always)]
        pub const fn set_version_number(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 28usize)) | (((val as u32) & 0x0f) << 28usize);
        }
    }
    impl Default for JtagId {
        #[inline(always)]
        fn default() -> JtagId {
            JtagId(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for JtagId {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("JtagId")
                .field("manuf_id", &self.manuf_id())
                .field("part_number", &self.part_number())
                .field("version_number", &self.version_number())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for JtagId {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "JtagId {{ manuf_id: {=u16:?}, part_number: {=u16:?}, version_number: {=u8:?} }}",
                self.manuf_id(),
                self.part_number(),
                self.version_number()
            )
        }
    }
    #[doc = "Power controller interrupt enable register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PwrcIer(pub u32);
    impl PwrcIer {
        #[doc = "PVD_IE: Programmable Voltage Detector interrupt enable. 0: PVD interrupt is disabled. 1: PVD interrupt is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn pvd_ie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "PVD_IE: Programmable Voltage Detector interrupt enable. 0: PVD interrupt is disabled. 1: PVD interrupt is enabled."]
        #[inline(always)]
        pub const fn set_pvd_ie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "WKUP_IE: Power Controller Wakeup event interrupt enable. 0: Interrupt on wakeup event seen by the PWRC is disabled. 1: Interrupt on wakeup event seen by the PWRC is enabled."]
        #[must_use]
        #[inline(always)]
        pub const fn wkup_ie(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "WKUP_IE: Power Controller Wakeup event interrupt enable. 0: Interrupt on wakeup event seen by the PWRC is disabled. 1: Interrupt on wakeup event seen by the PWRC is enabled."]
        #[inline(always)]
        pub const fn set_wkup_ie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for PwrcIer {
        #[inline(always)]
        fn default() -> PwrcIer {
            PwrcIer(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for PwrcIer {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("PwrcIer")
                .field("pvd_ie", &self.pvd_ie())
                .field("wkup_ie", &self.wkup_ie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for PwrcIer {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "PwrcIer {{ pvd_ie: {=bool:?}, wkup_ie: {=bool:?} }}",
                self.pvd_ie(),
                self.wkup_ie()
            )
        }
    }
    #[doc = "Power controller interrupt status and clear register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PwrcIscr(pub u32);
    impl PwrcIscr {
        #[doc = "PVD_ISC: Programmable Voltage Detector status. 0: no pending interrupt. 1: voltage went under programmed threshold / interrupt occurred (if enabled). Cleared by writing 1 in the bit."]
        #[must_use]
        #[inline(always)]
        pub const fn pvd_isc(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "PVD_ISC: Programmable Voltage Detector status. 0: no pending interrupt. 1: voltage went under programmed threshold / interrupt occurred (if enabled). Cleared by writing 1 in the bit."]
        #[inline(always)]
        pub const fn set_pvd_isc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "WKUP_ISC: Indicates the Power Controller receives a Wakeup event. 0: no pending interrupt. 1: Wakeup event on PWRC occurred / interrupt occurred (if enabled). Cleared by writing 1 in the bit. This flag will be read at 1 if a wakeup event arrives so close to the low power mode entry requests that the PWRC aborts before shutting down the system."]
        #[must_use]
        #[inline(always)]
        pub const fn wkup_isc(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "WKUP_ISC: Indicates the Power Controller receives a Wakeup event. 0: no pending interrupt. 1: Wakeup event on PWRC occurred / interrupt occurred (if enabled). Cleared by writing 1 in the bit. This flag will be read at 1 if a wakeup event arrives so close to the low power mode entry requests that the PWRC aborts before shutting down the system."]
        #[inline(always)]
        pub const fn set_wkup_isc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for PwrcIscr {
        #[inline(always)]
        fn default() -> PwrcIscr {
            PwrcIscr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for PwrcIscr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("PwrcIscr")
                .field("pvd_isc", &self.pvd_isc())
                .field("wkup_isc", &self.wkup_isc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for PwrcIscr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "PwrcIscr {{ pvd_isc: {=bool:?}, wkup_isc: {=bool:?} }}",
                self.pvd_isc(),
                self.wkup_isc()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Atb1Npvd {
        #[doc = "PVD external voltage feature selected"]
        Pvd = 0x0,
        #[doc = "ATB1 feature selected"]
        Atb1 = 0x01,
    }
    impl Atb1Npvd {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Atb1Npvd {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Atb1Npvd {
        #[inline(always)]
        fn from(val: u8) -> Atb1Npvd {
            Atb1Npvd::from_bits(val)
        }
    }
    impl From<Atb1Npvd> for u8 {
        #[inline(always)]
        fn from(val: Atb1Npvd) -> u8 {
            Atb1Npvd::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dt {
        #[doc = "Edge detection"]
        Edge = 0x0,
        #[doc = "Level detection"]
        Level = 0x01,
    }
    impl Dt {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dt {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dt {
        #[inline(always)]
        fn from(val: u8) -> Dt {
            Dt::from_bits(val)
        }
    }
    impl From<Dt> for u8 {
        #[inline(always)]
        fn from(val: Dt) -> u8 {
            Dt::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ibe {
        #[doc = "Single edge detection"]
        SingleEdge = 0x0,
        #[doc = "Both edges detection"]
        BothEdges = 0x01,
    }
    impl Ibe {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ibe {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ibe {
        #[inline(always)]
        fn from(val: u8) -> Ibe {
            Ibe::from_bits(val)
        }
    }
    impl From<Ibe> for u8 {
        #[inline(always)]
        fn from(val: Ibe) -> u8 {
            Ibe::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Iev {
        #[doc = "Falling edge / low level"]
        FallingLow = 0x0,
        #[doc = "Rising edge / high level"]
        RisingHigh = 0x01,
    }
    impl Iev {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Iev {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Iev {
        #[inline(always)]
        fn from(val: u8) -> Iev {
            Iev::from_bits(val)
        }
    }
    impl From<Iev> for u8 {
        #[inline(always)]
        fn from(val: Iev) -> u8 {
            Iev::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum PgacapNvin0 {
        #[doc = "VINM/P0 feature selected"]
        VinmP0 = 0x0,
        #[doc = "External capacitors for PGA feature selected"]
        PgaCap = 0x01,
    }
    impl PgacapNvin0 {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> PgacapNvin0 {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for PgacapNvin0 {
        #[inline(always)]
        fn from(val: u8) -> PgacapNvin0 {
            PgacapNvin0::from_bits(val)
        }
    }
    impl From<PgacapNvin0> for u8 {
        #[inline(always)]
        fn from(val: PgacapNvin0) -> u8 {
            PgacapNvin0::to_bits(val)
        }
    }
}
