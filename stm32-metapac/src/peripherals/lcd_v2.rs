#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Liquid crystal display controller"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lcd {
    ptr: *mut u8,
}
unsafe impl Send for Lcd {}
unsafe impl Sync for Lcd {}
impl Lcd {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "control register"]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "frame control register"]
    #[inline(always)]
    pub const fn fcr(self) -> crate::common::Reg<regs::Fcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "status register"]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "clear register"]
    #[inline(always)]
    pub const fn clr(self) -> crate::common::Reg<regs::Clr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "display memory"]
    #[inline(always)]
    pub const fn ram_com(self, n: usize) -> RamCom {
        assert!(n < 8usize);
        unsafe { RamCom::from_ptr(self.ptr.wrapping_add(0x14usize + n * 8usize) as _) }
    }
}
#[doc = "display memory"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct RamCom {
    ptr: *mut u8,
}
unsafe impl Send for RamCom {}
unsafe impl Sync for RamCom {}
impl RamCom {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "display memory low word"]
    #[inline(always)]
    pub const fn low(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "display memory high word"]
    #[inline(always)]
    pub const fn high(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
}
pub mod regs {
    #[doc = "clear register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Clr(pub u32);
    impl Clr {
        #[doc = "Start of frame flag clear"]
        #[must_use]
        #[inline(always)]
        pub const fn sofc(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Start of frame flag clear"]
        #[inline(always)]
        pub const fn set_sofc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Update display done clear"]
        #[must_use]
        #[inline(always)]
        pub const fn uddc(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Update display done clear"]
        #[inline(always)]
        pub const fn set_uddc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Clr {
        #[inline(always)]
        fn default() -> Clr {
            Clr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Clr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Clr")
                .field("sofc", &self.sofc())
                .field("uddc", &self.uddc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Clr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Clr {{ sofc: {=bool:?}, uddc: {=bool:?} }}",
                self.sofc(),
                self.uddc()
            )
        }
    }
    #[doc = "control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "LCD controller enable"]
        #[must_use]
        #[inline(always)]
        pub const fn lcden(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "LCD controller enable"]
        #[inline(always)]
        pub const fn set_lcden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Voltage source selection"]
        #[must_use]
        #[inline(always)]
        pub const fn vsel(&self) -> super::vals::Vsel {
            let val = (self.0 >> 1usize) & 0x01;
            super::vals::Vsel::from_bits(val as u8)
        }
        #[doc = "Voltage source selection"]
        #[inline(always)]
        pub const fn set_vsel(&mut self, val: super::vals::Vsel) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val.to_bits() as u32) & 0x01) << 1usize);
        }
        #[doc = "Duty selection"]
        #[must_use]
        #[inline(always)]
        pub const fn duty(&self) -> super::vals::Duty {
            let val = (self.0 >> 2usize) & 0x07;
            super::vals::Duty::from_bits(val as u8)
        }
        #[doc = "Duty selection"]
        #[inline(always)]
        pub const fn set_duty(&mut self, val: super::vals::Duty) {
            self.0 = (self.0 & !(0x07 << 2usize)) | (((val.to_bits() as u32) & 0x07) << 2usize);
        }
        #[doc = "Bias selector"]
        #[must_use]
        #[inline(always)]
        pub const fn bias(&self) -> super::vals::Bias {
            let val = (self.0 >> 5usize) & 0x03;
            super::vals::Bias::from_bits(val as u8)
        }
        #[doc = "Bias selector"]
        #[inline(always)]
        pub const fn set_bias(&mut self, val: super::vals::Bias) {
            self.0 = (self.0 & !(0x03 << 5usize)) | (((val.to_bits() as u32) & 0x03) << 5usize);
        }
        #[doc = "Mux segment enable"]
        #[must_use]
        #[inline(always)]
        pub const fn mux_seg(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Mux segment enable"]
        #[inline(always)]
        pub const fn set_mux_seg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Voltage output buffer enable"]
        #[must_use]
        #[inline(always)]
        pub const fn bufen(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Voltage output buffer enable"]
        #[inline(always)]
        pub const fn set_bufen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for Cr {
        #[inline(always)]
        fn default() -> Cr {
            Cr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cr")
                .field("lcden", &self.lcden())
                .field("vsel", &self.vsel())
                .field("duty", &self.duty())
                .field("bias", &self.bias())
                .field("mux_seg", &self.mux_seg())
                .field("bufen", &self.bufen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ lcden: {=bool:?}, vsel: {:?}, duty: {:?}, bias: {:?}, mux_seg: {=bool:?}, bufen: {=bool:?} }}",
                self.lcden(),
                self.vsel(),
                self.duty(),
                self.bias(),
                self.mux_seg(),
                self.bufen()
            )
        }
    }
    #[doc = "frame control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fcr(pub u32);
    impl Fcr {
        #[doc = "High drive enable"]
        #[must_use]
        #[inline(always)]
        pub const fn hd(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "High drive enable"]
        #[inline(always)]
        pub const fn set_hd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Start of frame interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn sofie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Start of frame interrupt enable"]
        #[inline(always)]
        pub const fn set_sofie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Update display done interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn uddie(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Update display done interrupt enable"]
        #[inline(always)]
        pub const fn set_uddie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Pulse ON duration"]
        #[must_use]
        #[inline(always)]
        pub const fn pon(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x07;
            val as u8
        }
        #[doc = "Pulse ON duration"]
        #[inline(always)]
        pub const fn set_pon(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val as u32) & 0x07) << 4usize);
        }
        #[doc = "Dead time duration"]
        #[must_use]
        #[inline(always)]
        pub const fn dead(&self) -> u8 {
            let val = (self.0 >> 7usize) & 0x07;
            val as u8
        }
        #[doc = "Dead time duration"]
        #[inline(always)]
        pub const fn set_dead(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 7usize)) | (((val as u32) & 0x07) << 7usize);
        }
        #[doc = "Contrast control"]
        #[must_use]
        #[inline(always)]
        pub const fn cc(&self) -> u8 {
            let val = (self.0 >> 10usize) & 0x07;
            val as u8
        }
        #[doc = "Contrast control"]
        #[inline(always)]
        pub const fn set_cc(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 10usize)) | (((val as u32) & 0x07) << 10usize);
        }
        #[doc = "Blink frequency selection"]
        #[must_use]
        #[inline(always)]
        pub const fn blinkf(&self) -> super::vals::Blinkf {
            let val = (self.0 >> 13usize) & 0x07;
            super::vals::Blinkf::from_bits(val as u8)
        }
        #[doc = "Blink frequency selection"]
        #[inline(always)]
        pub const fn set_blinkf(&mut self, val: super::vals::Blinkf) {
            self.0 = (self.0 & !(0x07 << 13usize)) | (((val.to_bits() as u32) & 0x07) << 13usize);
        }
        #[doc = "Blink mode selection"]
        #[must_use]
        #[inline(always)]
        pub const fn blink(&self) -> super::vals::Blink {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::Blink::from_bits(val as u8)
        }
        #[doc = "Blink mode selection"]
        #[inline(always)]
        pub const fn set_blink(&mut self, val: super::vals::Blink) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "Clock divider (ck_div = ck_ps / (16 + DIV))"]
        #[must_use]
        #[inline(always)]
        pub const fn div(&self) -> u8 {
            let val = (self.0 >> 18usize) & 0x0f;
            val as u8
        }
        #[doc = "Clock divider (ck_div = ck_ps / (16 + DIV))"]
        #[inline(always)]
        pub const fn set_div(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 18usize)) | (((val as u32) & 0x0f) << 18usize);
        }
        #[doc = "Prescaler (ck_ps = LCDCLK / 2^PS)"]
        #[must_use]
        #[inline(always)]
        pub const fn ps(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x0f;
            val as u8
        }
        #[doc = "Prescaler (ck_ps = LCDCLK / 2^PS)"]
        #[inline(always)]
        pub const fn set_ps(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 22usize)) | (((val as u32) & 0x0f) << 22usize);
        }
    }
    impl Default for Fcr {
        #[inline(always)]
        fn default() -> Fcr {
            Fcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fcr")
                .field("hd", &self.hd())
                .field("sofie", &self.sofie())
                .field("uddie", &self.uddie())
                .field("pon", &self.pon())
                .field("dead", &self.dead())
                .field("cc", &self.cc())
                .field("blinkf", &self.blinkf())
                .field("blink", &self.blink())
                .field("div", &self.div())
                .field("ps", &self.ps())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Fcr {{ hd: {=bool:?}, sofie: {=bool:?}, uddie: {=bool:?}, pon: {=u8:?}, dead: {=u8:?}, cc: {=u8:?}, blinkf: {:?}, blink: {:?}, div: {=u8:?}, ps: {=u8:?} }}",
                self.hd(),
                self.sofie(),
                self.uddie(),
                self.pon(),
                self.dead(),
                self.cc(),
                self.blinkf(),
                self.blink(),
                self.div(),
                self.ps()
            )
        }
    }
    #[doc = "status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "LCD enabled status"]
        #[must_use]
        #[inline(always)]
        pub const fn ens(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "LCD enabled status"]
        #[inline(always)]
        pub const fn set_ens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Start of frame flag"]
        #[must_use]
        #[inline(always)]
        pub const fn sof(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Start of frame flag"]
        #[inline(always)]
        pub const fn set_sof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Update display request"]
        #[must_use]
        #[inline(always)]
        pub const fn udr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Update display request"]
        #[inline(always)]
        pub const fn set_udr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Update display done"]
        #[must_use]
        #[inline(always)]
        pub const fn udd(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Update display done"]
        #[inline(always)]
        pub const fn set_udd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Ready flag"]
        #[must_use]
        #[inline(always)]
        pub const fn rdy(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Ready flag"]
        #[inline(always)]
        pub const fn set_rdy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "LCD Frame Control Register Synchronization flag"]
        #[must_use]
        #[inline(always)]
        pub const fn fcrsf(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "LCD Frame Control Register Synchronization flag"]
        #[inline(always)]
        pub const fn set_fcrsf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
    }
    impl Default for Sr {
        #[inline(always)]
        fn default() -> Sr {
            Sr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sr")
                .field("ens", &self.ens())
                .field("sof", &self.sof())
                .field("udr", &self.udr())
                .field("udd", &self.udd())
                .field("rdy", &self.rdy())
                .field("fcrsf", &self.fcrsf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ ens: {=bool:?}, sof: {=bool:?}, udr: {=bool:?}, udd: {=bool:?}, rdy: {=bool:?}, fcrsf: {=bool:?} }}",
                self.ens(),
                self.sof(),
                self.udr(),
                self.udd(),
                self.rdy(),
                self.fcrsf()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Bias {
        #[doc = "Bias 1/4"]
        Bias1_4 = 0x0,
        #[doc = "Bias 1/2"]
        Bias1_2 = 0x01,
        #[doc = "Bias 1/3"]
        Bias1_3 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Bias {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Bias {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Bias {
        #[inline(always)]
        fn from(val: u8) -> Bias {
            Bias::from_bits(val)
        }
    }
    impl From<Bias> for u8 {
        #[inline(always)]
        fn from(val: Bias) -> u8 {
            Bias::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Blink {
        #[doc = "Blink disabled"]
        Disable = 0x0,
        #[doc = "Blink enabled on SEG\\[0\\], COM\\[0\\]
(1 pixel)"]
        Seg0Com0 = 0x01,
        #[doc = "Blink enabled on SEG\\[0\\], all COMs (up to 8 pixels depending on the programmed duty)"]
        Seg0AllCom = 0x02,
        #[doc = "Blink enabled on all SEGs and all COMs (all pixels)"]
        AllSegAllCom = 0x03,
    }
    impl Blink {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Blink {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Blink {
        #[inline(always)]
        fn from(val: u8) -> Blink {
            Blink::from_bits(val)
        }
    }
    impl From<Blink> for u8 {
        #[inline(always)]
        fn from(val: Blink) -> u8 {
            Blink::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Blinkf {
        #[doc = "fLCD/8"]
        Div8 = 0x0,
        #[doc = "fLCD/16"]
        Div16 = 0x01,
        #[doc = "fLCD/32"]
        Div32 = 0x02,
        #[doc = "fLCD/64"]
        Div64 = 0x03,
        #[doc = "fLCD/128"]
        Div128 = 0x04,
        #[doc = "fLCD/256"]
        Div256 = 0x05,
        #[doc = "fLCD/512"]
        Div512 = 0x06,
        #[doc = "fLCD/1024"]
        Div1024 = 0x07,
    }
    impl Blinkf {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Blinkf {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Blinkf {
        #[inline(always)]
        fn from(val: u8) -> Blinkf {
            Blinkf::from_bits(val)
        }
    }
    impl From<Blinkf> for u8 {
        #[inline(always)]
        fn from(val: Blinkf) -> u8 {
            Blinkf::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Duty {
        #[doc = "Static duty"]
        Static = 0x0,
        #[doc = "1/2 duty"]
        Duty1_2 = 0x01,
        #[doc = "1/3 duty"]
        Duty1_3 = 0x02,
        #[doc = "1/4 duty"]
        Duty1_4 = 0x03,
        #[doc = "1/8 duty"]
        Duty1_8 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Duty {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Duty {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Duty {
        #[inline(always)]
        fn from(val: u8) -> Duty {
            Duty::from_bits(val)
        }
    }
    impl From<Duty> for u8 {
        #[inline(always)]
        fn from(val: Duty) -> u8 {
            Duty::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Vsel {
        #[doc = "Internal source (voltage step-up converter)"]
        Internal = 0x0,
        #[doc = "External source (VLCD pin)"]
        External = 0x01,
    }
    impl Vsel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Vsel {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Vsel {
        #[inline(always)]
        fn from(val: u8) -> Vsel {
            Vsel::from_bits(val)
        }
    }
    impl From<Vsel> for u8 {
        #[inline(always)]
        fn from(val: Vsel) -> u8 {
            Vsel::to_bits(val)
        }
    }
}
