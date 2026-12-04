#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Coupling and chaining bridge"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Ccb {
    ptr: *mut u8,
}
unsafe impl Send for Ccb {}
unsafe impl Sync for Ccb {}
impl Ccb {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "CCB control register"]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "CCB status register"]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "CCB reference tag register"]
    #[inline(always)]
    pub const fn reftagr(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 4usize) as _) }
    }
}
pub mod regs {
    #[doc = "CCB control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Coupling and chaining operation"]
        #[must_use]
        #[inline(always)]
        pub const fn ccop(&self) -> super::vals::Ccop {
            let val = (self.0 >> 0usize) & 0xff;
            super::vals::Ccop::from_bits(val as u8)
        }
        #[doc = "Coupling and chaining operation"]
        #[inline(always)]
        pub const fn set_ccop(&mut self, val: super::vals::Ccop) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u32) & 0xff) << 0usize);
        }
        #[doc = "CCB reset"]
        #[must_use]
        #[inline(always)]
        pub const fn iprst(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "CCB reset"]
        #[inline(always)]
        pub const fn set_iprst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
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
                .field("ccop", &self.ccop())
                .field("iprst", &self.iprst())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cr {{ ccop: {:?}, iprst: {=bool:?} }}", self.ccop(), self.iprst())
        }
    }
    #[doc = "CCB status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "Operation step"]
        #[must_use]
        #[inline(always)]
        pub const fn opstep(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x1f;
            val as u8
        }
        #[doc = "Operation step"]
        #[inline(always)]
        pub const fn set_opstep(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
        }
        #[doc = "Operation error"]
        #[must_use]
        #[inline(always)]
        pub const fn operr(&self) -> super::vals::Operr {
            let val = (self.0 >> 8usize) & 0x3f;
            super::vals::Operr::from_bits(val as u8)
        }
        #[doc = "Operation error"]
        #[inline(always)]
        pub const fn set_operr(&mut self, val: super::vals::Operr) {
            self.0 = (self.0 & !(0x3f << 8usize)) | (((val.to_bits() as u32) & 0x3f) << 8usize);
        }
        #[doc = "CCB busy"]
        #[must_use]
        #[inline(always)]
        pub const fn busy(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "CCB busy"]
        #[inline(always)]
        pub const fn set_busy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Tamper event flag"]
        #[must_use]
        #[inline(always)]
        pub const fn tamp_evt(&self, n: usize) -> bool {
            assert!(n < 6usize);
            let offs = 24usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Tamper event flag"]
        #[inline(always)]
        pub const fn set_tamp_evt(&mut self, n: usize, val: bool) {
            assert!(n < 6usize);
            let offs = 24usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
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
                .field("opstep", &self.opstep())
                .field("operr", &self.operr())
                .field("busy", &self.busy())
                .field("tamp_evt[0]", &self.tamp_evt(0usize))
                .field("tamp_evt[1]", &self.tamp_evt(1usize))
                .field("tamp_evt[2]", &self.tamp_evt(2usize))
                .field("tamp_evt[3]", &self.tamp_evt(3usize))
                .field("tamp_evt[4]", &self.tamp_evt(4usize))
                .field("tamp_evt[5]", &self.tamp_evt(5usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ opstep: {=u8:?}, operr: {:?}, busy: {=bool:?}, tamp_evt[0]: {=bool:?}, tamp_evt[1]: {=bool:?}, tamp_evt[2]: {=bool:?}, tamp_evt[3]: {=bool:?}, tamp_evt[4]: {=bool:?}, tamp_evt[5]: {=bool:?} }}",
                self.opstep(),
                self.operr(),
                self.busy(),
                self.tamp_evt(0usize),
                self.tamp_evt(1usize),
                self.tamp_evt(2usize),
                self.tamp_evt(3usize),
                self.tamp_evt(4usize),
                self.tamp_evt(5usize)
            )
        }
    }
}
pub mod vals {
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Ccop(u8);
    impl Ccop {
        #[doc = "Modular exponentiation blob creation with private key from the CPU."]
        pub const ModExpBlobCreateCpu: Self = Self(0x44);
        #[doc = "Modular exponentiation blob use."]
        pub const ModExpBlobUse: Self = Self(0x45);
        #[doc = "ECC scalar multiplication blob creation with private key from the CPU."]
        pub const EccMulBlobCreateCpu: Self = Self(0x80);
        #[doc = "ECC scalar multiplication blob use, or ECDSA signature blob use for public key computation."]
        pub const EccMulBlobUse: Self = Self(0x81);
        #[doc = "ECC scalar multiplication blob creation with private key from the RNG."]
        pub const EccMulBlobCreateRng: Self = Self(0x82);
        #[doc = "ECDSA signature blob creation with private key from the CPU."]
        pub const EcdsaSignBlobCreateCpu: Self = Self(0xc0);
        #[doc = "ECDSA signature blob creation with private key from the RNG."]
        pub const EcdsaSignBlobCreateRng: Self = Self(0xc2);
        #[doc = "ECDSA signature blob use for ECDSA signature."]
        pub const EcdsaSignBlobUse: Self = Self(0xc3);
    }
    impl Ccop {
        pub const fn from_bits(val: u8) -> Ccop {
            Self(val & 0xff)
        }
        pub const fn to_bits(self) -> u8 {
            self.0
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ccop {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x44 => f.write_str("ModExpBlobCreateCpu"),
                0x45 => f.write_str("ModExpBlobUse"),
                0x80 => f.write_str("EccMulBlobCreateCpu"),
                0x81 => f.write_str("EccMulBlobUse"),
                0x82 => f.write_str("EccMulBlobCreateRng"),
                0xc0 => f.write_str("EcdsaSignBlobCreateCpu"),
                0xc2 => f.write_str("EcdsaSignBlobCreateRng"),
                0xc3 => f.write_str("EcdsaSignBlobUse"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ccop {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x44 => defmt::write!(f, "ModExpBlobCreateCpu"),
                0x45 => defmt::write!(f, "ModExpBlobUse"),
                0x80 => defmt::write!(f, "EccMulBlobCreateCpu"),
                0x81 => defmt::write!(f, "EccMulBlobUse"),
                0x82 => defmt::write!(f, "EccMulBlobCreateRng"),
                0xc0 => defmt::write!(f, "EcdsaSignBlobCreateCpu"),
                0xc2 => defmt::write!(f, "EcdsaSignBlobCreateRng"),
                0xc3 => defmt::write!(f, "EcdsaSignBlobUse"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u8> for Ccop {
        #[inline(always)]
        fn from(val: u8) -> Ccop {
            Ccop::from_bits(val)
        }
    }
    impl From<Ccop> for u8 {
        #[inline(always)]
        fn from(val: Ccop) -> u8 {
            Ccop::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Operr {
        #[doc = "No error detected during protected PKA operation."]
        NoError = 0x0,
        #[doc = "CCB RCC reset detected when OPSTEP > 0x0."]
        CcbReset = 0x01,
        #[doc = "SAES RCC reset detected when OPSTEP > 0x0."]
        SaesReset = 0x02,
        #[doc = "PKA RCC reset detected when OPSTEP > 0x0."]
        PkaReset = 0x03,
        #[doc = "RNG RCC reset detected when OPSTEP > 0x0."]
        RngReset = 0x04,
        #[doc = "RCC gated the CCB clock when OPSTEP > 0x0."]
        CcbClockGated = 0x05,
        #[doc = "RCC gated the SAES clock when OPSTEP > 0x0."]
        SaesClockGated = 0x06,
        #[doc = "RCC gated the PKA clock when OPSTEP > 0x0."]
        PkaClockGated = 0x07,
        #[doc = "RCC gated the RNG clock when OPSTEP > 0x0."]
        RngClockGated = 0x08,
        #[doc = "Random in SAES_IV1 is trivial (all 0s or all 1s) when OPSTEP = 0x2."]
        SaesIv1trivial = 0x09,
        #[doc = "Random in SAES_IV2 is trivial (all 0s or all 1s) when OPSTEP = 0x2."]
        SaesIv2trivial = 0x0a,
        #[doc = "Random in SAES_IV3 is trivial (all 0s or all 1s) when OPSTEP = 0x2."]
        SaesIv3trivial = 0x0b,
        #[doc = "SAES GCM tag comparison with CCB_REFTAG failed when OPSTEP = 0x17, or a register other than SAES_DOUT was read."]
        TagMismatch = 0x0c,
        #[doc = "KEYSIZE is not 256 bits in SAES_CR."]
        SaesKeysize = 0x0d,
        #[doc = "CHMOD is not GCM in SAES_CR, or SAES not enabled, or KEYVALID cleared when GCMPH > 0x0."]
        SaesChmod = 0x0e,
        #[doc = "KMOD is not wrapped key mode in SAES_CR."]
        SaesKmod = 0x0f,
        #[doc = "KEYSEL is not 0x1 or 0x4 in SAES_CR."]
        SaesKeysel = 0x10,
        #[doc = "GCMPH not correct (not incremented) in SAES_CR."]
        SaesGcmph = 0x11,
        #[doc = "MODE in SAES_CR does not match the expected value."]
        SaesMode = 0x12,
        #[doc = "BUSY = 1 in SAES_SR when OPSTEP = 0x18 or 0x19."]
        SaesBusy = 0x13,
        #[doc = "EN = 0 in PKA_CR when OPSTEP > 0x2 (except 0x12)."]
        PkaNotEnabled = 0x14,
        #[doc = "INITOK = 0 in PKA_SR when OPSTEP > 0x2 (except 0x12)."]
        PkaNotInitok = 0x15,
        #[doc = "Unexpected AHB error when OPSTEP > 0x0."]
        AhbError = 0x16,
        #[doc = "LMF = 1 in PKA_SR (only ECDSA verification available)."]
        PkaLmf = 0x17,
        #[doc = "CCB_REFTAGRx registers are equal to 0 when OPSTEP > 0x12."]
        ReftagZero = 0x18,
        _RESERVED_19 = 0x19,
        #[doc = "Security/privilege protections of SAES, PKA, RNG and CCB inconsistent or changed when OPSTEP > 0x0."]
        ProtectionInconsistent = 0x1a,
        #[doc = "MODE in PKA_CR does not match the expected value."]
        PkaMode = 0x1b,
        #[doc = "OPSTEP end-step event not found at OPSTEP = 0x0."]
        Step0timeout = 0x1c,
        #[doc = "OPSTEP end-step event not found at OPSTEP = 0x1."]
        Step1timeout = 0x1d,
        #[doc = "OPSTEP end-step event not found at OPSTEP = 0x2."]
        Step2timeout = 0x1e,
        #[doc = "OPSTEP end-step event not found at OPSTEP = 0x3."]
        Step3timeout = 0x1f,
        #[doc = "OPSTEP end-step event not found at OPSTEP = 0xA."]
        StepATimeout = 0x20,
        #[doc = "OPSTEP end-step event not found at OPSTEP = 0x12."]
        Step12timeout = 0x21,
        #[doc = "OPSTEP end-step event not found at OPSTEP = 0x13."]
        Step13timeout = 0x22,
        #[doc = "OPSTEP end-step event not found at OPSTEP = 0x17."]
        Step17timeout = 0x23,
        _RESERVED_24 = 0x24,
        _RESERVED_25 = 0x25,
        _RESERVED_26 = 0x26,
        _RESERVED_27 = 0x27,
        _RESERVED_28 = 0x28,
        _RESERVED_29 = 0x29,
        _RESERVED_2a = 0x2a,
        _RESERVED_2b = 0x2b,
        _RESERVED_2c = 0x2c,
        _RESERVED_2d = 0x2d,
        _RESERVED_2e = 0x2e,
        _RESERVED_2f = 0x2f,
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
    impl Operr {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Operr {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Operr {
        #[inline(always)]
        fn from(val: u8) -> Operr {
            Operr::from_bits(val)
        }
    }
    impl From<Operr> for u8 {
        #[inline(always)]
        fn from(val: Operr) -> u8 {
            Operr::to_bits(val)
        }
    }
}
