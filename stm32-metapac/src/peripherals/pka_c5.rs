#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Public key accelerator."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Pka {
    ptr: *mut u8,
}
unsafe impl Send for Pka {}
unsafe impl Sync for Pka {}
impl Pka {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "PKA control register."]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "PKA status register."]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "PKA clear flag register."]
    #[inline(always)]
    pub const fn clrfr(self) -> crate::common::Reg<regs::Clrfr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "PKA internal memory."]
    #[inline(always)]
    pub const fn ram(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 1334usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0400usize + n * 4usize) as _) }
    }
}
pub mod regs {
    #[doc = "PKA clear flag register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Clrfr(pub u32);
    impl Clrfr {
        #[doc = "Clear PKA end of operation flag."]
        #[must_use]
        #[inline(always)]
        pub const fn procendfc(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Clear PKA end of operation flag."]
        #[inline(always)]
        pub const fn set_procendfc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Clear PKA RAM error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ramerrfc(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Clear PKA RAM error flag."]
        #[inline(always)]
        pub const fn set_ramerrfc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Clear address error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn addrerrfc(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Clear address error flag."]
        #[inline(always)]
        pub const fn set_addrerrfc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Clear operation error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn operrfc(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Clear operation error flag."]
        #[inline(always)]
        pub const fn set_operrfc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Clear chaining mode flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[must_use]
        #[inline(always)]
        pub const fn cmfc(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Clear chaining mode flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[inline(always)]
        pub const fn set_cmfc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
    }
    impl Default for Clrfr {
        #[inline(always)]
        fn default() -> Clrfr {
            Clrfr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Clrfr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Clrfr")
                .field("procendfc", &self.procendfc())
                .field("ramerrfc", &self.ramerrfc())
                .field("addrerrfc", &self.addrerrfc())
                .field("operrfc", &self.operrfc())
                .field("cmfc", &self.cmfc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Clrfr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Clrfr {{ procendfc: {=bool:?}, ramerrfc: {=bool:?}, addrerrfc: {=bool:?}, operrfc: {=bool:?}, cmfc: {=bool:?} }}",
                self.procendfc(),
                self.ramerrfc(),
                self.addrerrfc(),
                self.operrfc(),
                self.cmfc()
            )
        }
    }
    #[doc = "PKA control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "PKA enable."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "PKA enable."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Start the operation."]
        #[must_use]
        #[inline(always)]
        pub const fn start(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Start the operation."]
        #[inline(always)]
        pub const fn set_start(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "PKA operation code."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> super::vals::Mode {
            let val = (self.0 >> 8usize) & 0x3f;
            super::vals::Mode::from_bits(val as u8)
        }
        #[doc = "PKA operation code."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: super::vals::Mode) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val.to_bits() as u32) & 0x3f) << 8usize);
        }
        #[doc = "End of operation interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn procendie(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "End of operation interrupt enable."]
        #[inline(always)]
        pub const fn set_procendie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "RAM error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ramerrie(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "RAM error interrupt enable."]
        #[inline(always)]
        pub const fn set_ramerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Address error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn addrerrie(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Address error interrupt enable."]
        #[inline(always)]
        pub const fn set_addrerrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Operation error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn operrie(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Operation error interrupt enable."]
        #[inline(always)]
        pub const fn set_operrie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Chaining mode flags interrupt enable (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[must_use]
        #[inline(always)]
        pub const fn cmfie(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Chaining mode flags interrupt enable (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[inline(always)]
        pub const fn set_cmfie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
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
                .field("en", &self.en())
                .field("start", &self.start())
                .field("mode", &self.mode())
                .field("procendie", &self.procendie())
                .field("ramerrie", &self.ramerrie())
                .field("addrerrie", &self.addrerrie())
                .field("operrie", &self.operrie())
                .field("cmfie", &self.cmfie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ en: {=bool:?}, start: {=bool:?}, mode: {:?}, procendie: {=bool:?}, ramerrie: {=bool:?}, addrerrie: {=bool:?}, operrie: {=bool:?}, cmfie: {=bool:?} }}",
                self.en(),
                self.start(),
                self.mode(),
                self.procendie(),
                self.ramerrie(),
                self.addrerrie(),
                self.operrie(),
                self.cmfie()
            )
        }
    }
    #[doc = "PKA status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "PKA initialization OK."]
        #[must_use]
        #[inline(always)]
        pub const fn initok(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "PKA initialization OK."]
        #[inline(always)]
        pub const fn set_initok(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Limited mode flag."]
        #[must_use]
        #[inline(always)]
        pub const fn lmf(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Limited mode flag."]
        #[inline(always)]
        pub const fn set_lmf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Coupling and chaining mode enable (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[must_use]
        #[inline(always)]
        pub const fn ccen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Coupling and chaining mode enable (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[inline(always)]
        pub const fn set_ccen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "RNG OK flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[must_use]
        #[inline(always)]
        pub const fn rngokf(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "RNG OK flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[inline(always)]
        pub const fn set_rngokf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Data OK flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[must_use]
        #[inline(always)]
        pub const fn dataokf(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Data OK flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[inline(always)]
        pub const fn set_dataokf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Increment error flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[must_use]
        #[inline(always)]
        pub const fn increrrf(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Increment error flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[inline(always)]
        pub const fn set_increrrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Data 0-ed error flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[must_use]
        #[inline(always)]
        pub const fn datazf(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Data 0-ed error flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[inline(always)]
        pub const fn set_datazf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Trailing 0s error flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[must_use]
        #[inline(always)]
        pub const fn trzerrf(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Trailing 0s error flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[inline(always)]
        pub const fn set_trzerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Mode error flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[must_use]
        #[inline(always)]
        pub const fn mderrf(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Mode error flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[inline(always)]
        pub const fn set_mderrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "RNG error flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[must_use]
        #[inline(always)]
        pub const fn rngerrf(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "RNG error flag (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[inline(always)]
        pub const fn set_rngerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Busy flag."]
        #[must_use]
        #[inline(always)]
        pub const fn busy(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Busy flag."]
        #[inline(always)]
        pub const fn set_busy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "PKA end of operation flag."]
        #[must_use]
        #[inline(always)]
        pub const fn procendf(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "PKA end of operation flag."]
        #[inline(always)]
        pub const fn set_procendf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "PKA RAM error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn ramerrf(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "PKA RAM error flag."]
        #[inline(always)]
        pub const fn set_ramerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Address error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn addrerrf(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Address error flag."]
        #[inline(always)]
        pub const fn set_addrerrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Operation error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn operrf(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Operation error flag."]
        #[inline(always)]
        pub const fn set_operrf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Chaining mode flags (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[must_use]
        #[inline(always)]
        pub const fn cmf(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Chaining mode flags (coupling and chaining bridge; not present on STM32G534/G544)."]
        #[inline(always)]
        pub const fn set_cmf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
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
                .field("initok", &self.initok())
                .field("lmf", &self.lmf())
                .field("ccen", &self.ccen())
                .field("rngokf", &self.rngokf())
                .field("dataokf", &self.dataokf())
                .field("increrrf", &self.increrrf())
                .field("datazf", &self.datazf())
                .field("trzerrf", &self.trzerrf())
                .field("mderrf", &self.mderrf())
                .field("rngerrf", &self.rngerrf())
                .field("busy", &self.busy())
                .field("procendf", &self.procendf())
                .field("ramerrf", &self.ramerrf())
                .field("addrerrf", &self.addrerrf())
                .field("operrf", &self.operrf())
                .field("cmf", &self.cmf())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ initok: {=bool:?}, lmf: {=bool:?}, ccen: {=bool:?}, rngokf: {=bool:?}, dataokf: {=bool:?}, increrrf: {=bool:?}, datazf: {=bool:?}, trzerrf: {=bool:?}, mderrf: {=bool:?}, rngerrf: {=bool:?}, busy: {=bool:?}, procendf: {=bool:?}, ramerrf: {=bool:?}, addrerrf: {=bool:?}, operrf: {=bool:?}, cmf: {=bool:?} }}",
                self.initok(),
                self.lmf(),
                self.ccen(),
                self.rngokf(),
                self.dataokf(),
                self.increrrf(),
                self.datazf(),
                self.trzerrf(),
                self.mderrf(),
                self.rngerrf(),
                self.busy(),
                self.procendf(),
                self.ramerrf(),
                self.addrerrf(),
                self.operrf(),
                self.cmf()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mode {
        #[doc = "Montgomery parameter computation then modular exponentiation."]
        MontgomeryParamModularExp = 0x0,
        #[doc = "Montgomery parameter computation only."]
        MontgomeryParam = 0x01,
        #[doc = "Modular exponentiation only (Montgomery parameter must be loaded first)."]
        ModularExpFast = 0x02,
        #[doc = "Modular exponentiation (protected, used when manipulating secrets)."]
        ModularExpProtect = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        #[doc = "RSA CRT exponentiation."]
        RsaCrtExp = 0x07,
        #[doc = "Modular inversion."]
        ModularInv = 0x08,
        #[doc = "Arithmetic addition."]
        ArithmeticAdd = 0x09,
        #[doc = "Arithmetic subtraction."]
        ArithmeticSub = 0x0a,
        #[doc = "Arithmetic multiplication."]
        ArithmeticMul = 0x0b,
        #[doc = "Arithmetic comparison."]
        Comparison = 0x0c,
        #[doc = "Modular reduction."]
        ModularRed = 0x0d,
        #[doc = "Modular addition."]
        ModularAdd = 0x0e,
        #[doc = "Modular subtraction."]
        ModularSub = 0x0f,
        #[doc = "Montgomery multiplication."]
        MontgomeryMul = 0x10,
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
        #[doc = "Montgomery parameter computation then ECC scalar multiplication."]
        EccMul = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        #[doc = "ECC complete addition."]
        EccCompleteAdd = 0x23,
        #[doc = "ECDSA sign."]
        EcdsaSign = 0x24,
        _RESERVED_25 = 0x25,
        #[doc = "ECDSA verification."]
        EcdsaVerification = 0x26,
        #[doc = "ECC double base ladder."]
        EccDoubleBaseLadder = 0x27,
        #[doc = "Point on elliptic curve Fp check."]
        PointCheck = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        #[doc = "ECC projective to affine."]
        EccProjectiveToAffine = 0x2f,
        _RESERVED_30 = 0x30,
        _RESERVED_31 = 0x31,
        _RESERVED_32 = 0x32,
        _RESERVED_33 = 0x33,
        _RESERVED_34 = 0x34,
        _RESERVED_35 = 0x35,
        _RESERVED_36 = 0x36,
        _RESERVED_37 = 0x37,
        _RESERVED_38 = 0x38,
        _RESERVED_39 = 0x39,
        _RESERVED_3a = 0x3a,
        _RESERVED_3b = 0x3b,
        _RESERVED_3c = 0x3c,
        _RESERVED_3d = 0x3d,
        _RESERVED_3e = 0x3e,
        _RESERVED_3f = 0x3f,
    }
    impl Mode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mode {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Mode {
        #[inline(always)]
        fn from(val: u8) -> Mode {
            Mode::from_bits(val)
        }
    }
    impl From<Mode> for u8 {
        #[inline(always)]
        fn from(val: Mode) -> u8 {
            Mode::to_bits(val)
        }
    }
}
