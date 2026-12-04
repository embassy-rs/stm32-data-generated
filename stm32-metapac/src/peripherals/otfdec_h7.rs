#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "On-The-Fly Decryption engine (STM32H7 AXI variant)."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Otfdec {
    ptr: *mut u8,
}
unsafe impl Send for Otfdec {}
unsafe impl Sync for Otfdec {}
impl Otfdec {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[inline(always)]
    pub const fn region(self, n: usize) -> Region {
        assert!(n < 4usize);
        unsafe { Region::from_ptr(self.ptr.wrapping_add(0x20usize + n * 48usize) as _) }
    }
    #[doc = "OTFDEC interrupt status register."]
    #[inline(always)]
    pub const fn isr(self) -> crate::common::Reg<regs::Isr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0300usize) as _) }
    }
    #[doc = "OTFDEC interrupt clear register."]
    #[inline(always)]
    pub const fn icr(self) -> crate::common::Reg<regs::Icr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0304usize) as _) }
    }
    #[doc = "OTFDEC interrupt enable register."]
    #[inline(always)]
    pub const fn ier(self) -> crate::common::Reg<regs::Ier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0308usize) as _) }
    }
}
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Region {
    ptr: *mut u8,
}
unsafe impl Send for Region {}
unsafe impl Sync for Region {}
impl Region {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "OTFDEC region x configuration register."]
    #[inline(always)]
    pub const fn cfgr(self) -> crate::common::Reg<regs::RegionCfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "OTFDEC region x start address register."]
    #[inline(always)]
    pub const fn startaddr(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "OTFDEC region x end address register."]
    #[inline(always)]
    pub const fn endaddr(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "OTFDEC region x nonce registers (NONCER0 = nonce bits 31:0, NONCER1 = bits 63:32)."]
    #[inline(always)]
    pub const fn noncer(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize + n * 4usize) as _) }
    }
    #[doc = "OTFDEC region x key registers (KEYR0 = key bits 31:0 ... KEYR3 = bits 127:96). Write-only, reads return zero."]
    #[inline(always)]
    pub const fn keyr(self, n: usize) -> crate::common::Reg<u32, crate::common::W> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize + n * 4usize) as _) }
    }
}
pub mod regs {
    #[doc = "OTFDEC interrupt clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Icr(pub u32);
    impl Icr {
        #[doc = "Security error interrupt flag clear This bit is written by application, and always read as 0."]
        #[must_use]
        #[inline(always)]
        pub const fn seif(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Security error interrupt flag clear This bit is written by application, and always read as 0."]
        #[inline(always)]
        pub const fn set_seif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Execute-only execute-never error interrupt flag clear This bit is written by application, and always read as 0."]
        #[must_use]
        #[inline(always)]
        pub const fn xoneif(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Execute-only execute-never error interrupt flag clear This bit is written by application, and always read as 0."]
        #[inline(always)]
        pub const fn set_xoneif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Key error interrupt flag clear This bit is written by application, and always read as 0. Note: Clearing KEIF does not solve the source of the problem (bad key registers). To be able to access again any encrypted region, OTFDEC key registers must be properly initialized again."]
        #[must_use]
        #[inline(always)]
        pub const fn keif(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Key error interrupt flag clear This bit is written by application, and always read as 0. Note: Clearing KEIF does not solve the source of the problem (bad key registers). To be able to access again any encrypted region, OTFDEC key registers must be properly initialized again."]
        #[inline(always)]
        pub const fn set_keif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Icr {
        #[inline(always)]
        fn default() -> Icr {
            Icr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Icr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Icr")
                .field("seif", &self.seif())
                .field("xoneif", &self.xoneif())
                .field("keif", &self.keif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Icr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Icr {{ seif: {=bool:?}, xoneif: {=bool:?}, keif: {=bool:?} }}",
                self.seif(),
                self.xoneif(),
                self.keif()
            )
        }
    }
    #[doc = "OTFDEC interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ier(pub u32);
    impl Ier {
        #[doc = "Security error interrupt enable This bit is read and written by application. It controls the OTFDEC interrupt generation when SEIF flag status is set."]
        #[must_use]
        #[inline(always)]
        pub const fn seie(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Security error interrupt enable This bit is read and written by application. It controls the OTFDEC interrupt generation when SEIF flag status is set."]
        #[inline(always)]
        pub const fn set_seie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Execute-only execute-never error interrupt enable This bit is read and written by application. It controls the OTFDEC interrupt generation when XONEIF flag status is set."]
        #[must_use]
        #[inline(always)]
        pub const fn xoneie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Execute-only execute-never error interrupt enable This bit is read and written by application. It controls the OTFDEC interrupt generation when XONEIF flag status is set."]
        #[inline(always)]
        pub const fn set_xoneie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Key error interrupt enable This bit is read and written by application. It controls the OTFDEC interrupt generation when KEIF flag status is set."]
        #[must_use]
        #[inline(always)]
        pub const fn keie(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Key error interrupt enable This bit is read and written by application. It controls the OTFDEC interrupt generation when KEIF flag status is set."]
        #[inline(always)]
        pub const fn set_keie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Ier {
        #[inline(always)]
        fn default() -> Ier {
            Ier(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ier {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ier")
                .field("seie", &self.seie())
                .field("xoneie", &self.xoneie())
                .field("keie", &self.keie())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ier {{ seie: {=bool:?}, xoneie: {=bool:?}, keie: {=bool:?} }}",
                self.seie(),
                self.xoneie(),
                self.keie()
            )
        }
    }
    #[doc = "OTFDEC interrupt status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Isr(pub u32);
    impl Isr {
        #[doc = "Security error interrupt flag status. Set by hardware when at least one security error has been detected (illegal access to keys, illegal write on locked configuration). Cleared by writing 1 to the corresponding bit in OTFDEC_ICR."]
        #[must_use]
        #[inline(always)]
        pub const fn seif(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Security error interrupt flag status. Set by hardware when at least one security error has been detected (illegal access to keys, illegal write on locked configuration). Cleared by writing 1 to the corresponding bit in OTFDEC_ICR."]
        #[inline(always)]
        pub const fn set_seif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Execute-only execute-never error interrupt flag status. Set by hardware when a read access and not an instruction fetch is detected on any encrypted region with MODE = 00 or 11, or when an instruction fetch is detected on any encrypted region with MODE = 01. Cleared by writing 1 to the corresponding bit in OTFDEC_ICR."]
        #[must_use]
        #[inline(always)]
        pub const fn xoneif(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Execute-only execute-never error interrupt flag status. Set by hardware when a read access and not an instruction fetch is detected on any encrypted region with MODE = 00 or 11, or when an instruction fetch is detected on any encrypted region with MODE = 01. Cleared by writing 1 to the corresponding bit in OTFDEC_ICR."]
        #[inline(always)]
        pub const fn set_xoneif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Key error interrupt flag status. Set by hardware when a read access occurs on any encrypted region following the reset of the key registers by an abort event (tamper detection, unauthorized debugger connection, untrusted boot, RDP level regression). After KEIF is set any subsequent read to any enabled encrypted region returns a zeroed value, until OTFDEC keys are initialized again. Cleared by writing 1 to the corresponding bit in OTFDEC_ICR."]
        #[must_use]
        #[inline(always)]
        pub const fn keif(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Key error interrupt flag status. Set by hardware when a read access occurs on any encrypted region following the reset of the key registers by an abort event (tamper detection, unauthorized debugger connection, untrusted boot, RDP level regression). After KEIF is set any subsequent read to any enabled encrypted region returns a zeroed value, until OTFDEC keys are initialized again. Cleared by writing 1 to the corresponding bit in OTFDEC_ICR."]
        #[inline(always)]
        pub const fn set_keif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Isr {
        #[inline(always)]
        fn default() -> Isr {
            Isr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Isr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Isr")
                .field("seif", &self.seif())
                .field("xoneif", &self.xoneif())
                .field("keif", &self.keif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Isr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Isr {{ seif: {=bool:?}, xoneif: {=bool:?}, keif: {=bool:?} }}",
                self.seif(),
                self.xoneif(),
                self.keif()
            )
        }
    }
    #[doc = "OTFDEC region x configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct RegionCfgr(pub u32);
    impl RegionCfgr {
        #[doc = "region on-the-fly decryption enable Note: Garbage is decrypted if region context (version, key, nonce) is not valid when this bit is set."]
        #[must_use]
        #[inline(always)]
        pub const fn reg_en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "region on-the-fly decryption enable Note: Garbage is decrypted if region context (version, key, nonce) is not valid when this bit is set."]
        #[inline(always)]
        pub const fn set_reg_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "region config lock Note: This bit is set once. If this bit is set, it can only be reset to 0 if OTFDEC is reset. Setting this bit forces KEYLOCK bit to 1."]
        #[must_use]
        #[inline(always)]
        pub const fn configlock(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "region config lock Note: This bit is set once. If this bit is set, it can only be reset to 0 if OTFDEC is reset. Setting this bit forces KEYLOCK bit to 1."]
        #[inline(always)]
        pub const fn set_configlock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "region key lock Note: This bit is set once: if this bit is set, it can only be reset to 0 if the OTFDEC is reset."]
        #[must_use]
        #[inline(always)]
        pub const fn keylock(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "region key lock Note: This bit is set once: if this bit is set, it can only be reset to 0 if the OTFDEC is reset."]
        #[inline(always)]
        pub const fn set_keylock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "operating mode. Selects the OTFDEC operating mode for this region. When MODE != 11, the standard AES encryption mode is activated. When either of the MODE bits are changed, the region key and associated CRC are zeroed."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> super::vals::Mode {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Mode::from_bits(val as u8)
        }
        #[doc = "operating mode. Selects the OTFDEC operating mode for this region. When MODE != 11, the standard AES encryption mode is activated. When either of the MODE bits are changed, the region key and associated CRC are zeroed."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: super::vals::Mode) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "region key 8-bit CRC When KEYLOCK = 0, KEYCRC bitfield is automatically computed by hardware while loading the key of this region in this exact sequence: KEYR0 then KEYR1 then KEYR2 then finally KEYR3 (all written once). A new computation starts as soon as a new valid sequence is initiated, and KEYCRC is read as zero until a valid sequence is completed. When KEYLOCK = 1, KEYCRC remains unchanged until the next reset. CRC computation is an 8-bit checksum using the standard CRC-8-CCITT algorithm X8 + X2 + X + 1 (according the convention). This field is read only. Note: CRC information is updated only after the last bit of the key has been written."]
        #[must_use]
        #[inline(always)]
        pub const fn keycrc(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "region key 8-bit CRC When KEYLOCK = 0, KEYCRC bitfield is automatically computed by hardware while loading the key of this region in this exact sequence: KEYR0 then KEYR1 then KEYR2 then finally KEYR3 (all written once). A new computation starts as soon as a new valid sequence is initiated, and KEYCRC is read as zero until a valid sequence is completed. When KEYLOCK = 1, KEYCRC remains unchanged until the next reset. CRC computation is an 8-bit checksum using the standard CRC-8-CCITT algorithm X8 + X2 + X + 1 (according the convention). This field is read only. Note: CRC information is updated only after the last bit of the key has been written."]
        #[inline(always)]
        pub const fn set_keycrc(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "region firmware version This 16-bit bitfield must be correctly initialized before the region corresponding REG_EN bit is set in OTFDEC_RxCFGR."]
        #[must_use]
        #[inline(always)]
        pub const fn reg_version(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "region firmware version This 16-bit bitfield must be correctly initialized before the region corresponding REG_EN bit is set in OTFDEC_RxCFGR."]
        #[inline(always)]
        pub const fn set_reg_version(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for RegionCfgr {
        #[inline(always)]
        fn default() -> RegionCfgr {
            RegionCfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for RegionCfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("RegionCfgr")
                .field("reg_en", &self.reg_en())
                .field("configlock", &self.configlock())
                .field("keylock", &self.keylock())
                .field("mode", &self.mode())
                .field("keycrc", &self.keycrc())
                .field("reg_version", &self.reg_version())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for RegionCfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "RegionCfgr {{ reg_en: {=bool:?}, configlock: {=bool:?}, keylock: {=bool:?}, mode: {:?}, keycrc: {=u8:?}, reg_version: {=u16:?} }}",
                self.reg_en(),
                self.configlock(),
                self.keylock(),
                self.mode(),
                self.keycrc(),
                self.reg_version()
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
        #[doc = "Only instruction accesses are decrypted."]
        InstructionOnly = 0x0,
        #[doc = "Only data accesses are decrypted."]
        DataOnly = 0x01,
        #[doc = "All read accesses are decrypted (instruction or data)."]
        Standard = 0x02,
        #[doc = "Only instruction accesses are decrypted, and enhanced encryption mode is activated."]
        Enhanced = 0x03,
    }
    impl Mode {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Mode {
            unsafe { core::mem::transmute(val & 0x03) }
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
