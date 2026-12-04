#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Cc {
    ptr: *mut u8,
}
unsafe impl Send for Cc {}
unsafe impl Sync for Cc {}
impl Cc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "MCE cipher context z configuration register."]
    #[inline(always)]
    pub const fn cfgr(self) -> crate::common::Reg<regs::Cccfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "MCE cipher context z nonce registers (NR0 = stream cipher nonce bits 31:0, NR1 = bits 63:32)."]
    #[inline(always)]
    pub const fn nr(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize + n * 4usize) as _) }
    }
    #[doc = "MCE cipher context z key registers (KEYR0 = key bits 31:0 ... KEYR3 = bits 127:96). Write-only, reads return zero."]
    #[inline(always)]
    pub const fn keyr(self, n: usize) -> crate::common::Reg<u32, crate::common::W> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize + n * 4usize) as _) }
    }
}
#[doc = "Memory cipher engine."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mce {
    ptr: *mut u8,
}
unsafe impl Send for Mce {}
unsafe impl Sync for Mce {}
impl Mce {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "MCE configuration register."]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "MCE status register."]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "MCE illegal access status register."]
    #[inline(always)]
    pub const fn iasr(self) -> crate::common::Reg<regs::Iasr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "MCE illegal access clear register."]
    #[inline(always)]
    pub const fn iacr(self) -> crate::common::Reg<regs::Iacr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "MCE illegal access interrupt enable register."]
    #[inline(always)]
    pub const fn iaier(self) -> crate::common::Reg<regs::Iaier, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "MCE illegal address register."]
    #[inline(always)]
    pub const fn iaddr(self) -> crate::common::Reg<regs::Iaddr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "MCE region x configuration register."]
    #[inline(always)]
    pub const fn regcr(self, n: usize) -> crate::common::Reg<regs::Regcr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize + n * 16usize) as _) }
    }
    #[doc = "MCE start address for region x register."]
    #[inline(always)]
    pub const fn saddr(self, n: usize) -> crate::common::Reg<regs::Saddr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize + n * 16usize) as _) }
    }
    #[doc = "MCE end address for region x register."]
    #[inline(always)]
    pub const fn eaddr(self, n: usize) -> crate::common::Reg<regs::Eaddr, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize + n * 16usize) as _) }
    }
    #[doc = "MCE master key registers (MKEYR0 = key bits 31:0 ... MKEYR7 = bits 255:224; MKEYR4..7 only used with AES-256). Write-only, reads return zero."]
    #[inline(always)]
    pub const fn mkeyr(self, n: usize) -> crate::common::Reg<u32, crate::common::W> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0200usize + n * 4usize) as _) }
    }
    #[doc = "MCE fast master key registers (FMKEYR0 = key bits 31:0 ... FMKEYR7 = bits 255:224; FMKEYR4..7 only used with AES-256). Write-only, reads return zero."]
    #[inline(always)]
    pub const fn fmkeyr(self, n: usize) -> crate::common::Reg<u32, crate::common::W> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0220usize + n * 4usize) as _) }
    }
    #[doc = "MCE cipher contexts (index 0 = cipher context 1, index 1 = cipher context 2)."]
    #[inline(always)]
    pub const fn cc(self, n: usize) -> Cc {
        assert!(n < 2usize);
        unsafe { Cc::from_ptr(self.ptr.wrapping_add(0x0240usize + n * 48usize) as _) }
    }
}
pub mod regs {
    #[doc = "MCE cipher context z configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cccfgr(pub u32);
    impl Cccfgr {
        #[doc = "Cipher context enable."]
        #[must_use]
        #[inline(always)]
        pub const fn ccen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Cipher context enable."]
        #[inline(always)]
        pub const fn set_ccen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Cipher context lock."]
        #[must_use]
        #[inline(always)]
        pub const fn cclock(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Cipher context lock."]
        #[inline(always)]
        pub const fn set_cclock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Key lock."]
        #[must_use]
        #[inline(always)]
        pub const fn keylock(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Key lock."]
        #[inline(always)]
        pub const fn set_keylock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Authorized cipher mode. Must match REGCR.ENC of the regions using this context."]
        #[must_use]
        #[inline(always)]
        pub const fn mode(&self) -> super::vals::Mode {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Mode::from_bits(val as u8)
        }
        #[doc = "Authorized cipher mode. Must match REGCR.ENC of the regions using this context."]
        #[inline(always)]
        pub const fn set_mode(&mut self, val: super::vals::Mode) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
        }
        #[doc = "Key CRC."]
        #[must_use]
        #[inline(always)]
        pub const fn keycrc(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "Key CRC."]
        #[inline(always)]
        pub const fn set_keycrc(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Version."]
        #[must_use]
        #[inline(always)]
        pub const fn version(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Version."]
        #[inline(always)]
        pub const fn set_version(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Cccfgr {
        #[inline(always)]
        fn default() -> Cccfgr {
            Cccfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cccfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cccfgr")
                .field("ccen", &self.ccen())
                .field("cclock", &self.cclock())
                .field("keylock", &self.keylock())
                .field("mode", &self.mode())
                .field("keycrc", &self.keycrc())
                .field("version", &self.version())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cccfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cccfgr {{ ccen: {=bool:?}, cclock: {=bool:?}, keylock: {=bool:?}, mode: {:?}, keycrc: {=u8:?}, version: {=u16:?} }}",
                self.ccen(),
                self.cclock(),
                self.keylock(),
                self.mode(),
                self.keycrc(),
                self.version()
            )
        }
    }
    #[doc = "MCE configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Global lock."]
        #[must_use]
        #[inline(always)]
        pub const fn glock(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Global lock."]
        #[inline(always)]
        pub const fn set_glock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Master keys lock."]
        #[must_use]
        #[inline(always)]
        pub const fn mklock(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Master keys lock."]
        #[inline(always)]
        pub const fn set_mklock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Cipher selection."]
        #[must_use]
        #[inline(always)]
        pub const fn ciphersel(&self) -> super::vals::Ciphersel {
            let val = (self.0 >> 4usize) & 0x03;
            super::vals::Ciphersel::from_bits(val as u8)
        }
        #[doc = "Cipher selection."]
        #[inline(always)]
        pub const fn set_ciphersel(&mut self, val: super::vals::Ciphersel) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val.to_bits() as u32) & 0x03) << 4usize);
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
                .field("glock", &self.glock())
                .field("mklock", &self.mklock())
                .field("ciphersel", &self.ciphersel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ glock: {=bool:?}, mklock: {=bool:?}, ciphersel: {:?} }}",
                self.glock(),
                self.mklock(),
                self.ciphersel()
            )
        }
    }
    #[doc = "MCE end address for region x register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Eaddr(pub u32);
    impl Eaddr {
        #[doc = "Region address end."]
        #[must_use]
        #[inline(always)]
        pub const fn baddend(&self) -> u32 {
            let val = (self.0 >> 12usize) & 0x000f_ffff;
            val as u32
        }
        #[doc = "Region address end."]
        #[inline(always)]
        pub const fn set_baddend(&mut self, val: u32) {
            self.0 = (self.0 & !(0x000f_ffff << 12usize)) | (((val as u32) & 0x000f_ffff) << 12usize);
        }
    }
    impl Default for Eaddr {
        #[inline(always)]
        fn default() -> Eaddr {
            Eaddr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Eaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Eaddr").field("baddend", &self.baddend()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Eaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Eaddr {{ baddend: {=u32:?} }}", self.baddend())
        }
    }
    #[doc = "MCE illegal access clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Iacr(pub u32);
    impl Iacr {
        #[doc = "Illegal access error flag clear."]
        #[must_use]
        #[inline(always)]
        pub const fn iaef(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Illegal access error flag clear."]
        #[inline(always)]
        pub const fn set_iaef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Iacr {
        #[inline(always)]
        fn default() -> Iacr {
            Iacr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Iacr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Iacr").field("iaef", &self.iaef()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Iacr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Iacr {{ iaef: {=bool:?} }}", self.iaef())
        }
    }
    #[doc = "MCE illegal address register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Iaddr(pub u32);
    impl Iaddr {
        #[doc = "Illegal address."]
        #[must_use]
        #[inline(always)]
        pub const fn iadd(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Illegal address."]
        #[inline(always)]
        pub const fn set_iadd(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Iaddr {
        #[inline(always)]
        fn default() -> Iaddr {
            Iaddr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Iaddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Iaddr").field("iadd", &self.iadd()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Iaddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Iaddr {{ iadd: {=u32:?} }}", self.iadd())
        }
    }
    #[doc = "MCE illegal access interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Iaier(pub u32);
    impl Iaier {
        #[doc = "Illegal access error interrupt enable."]
        #[must_use]
        #[inline(always)]
        pub const fn iaeie(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Illegal access error interrupt enable."]
        #[inline(always)]
        pub const fn set_iaeie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Iaier {
        #[inline(always)]
        fn default() -> Iaier {
            Iaier(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Iaier {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Iaier").field("iaeie", &self.iaeie()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Iaier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Iaier {{ iaeie: {=bool:?} }}", self.iaeie())
        }
    }
    #[doc = "MCE illegal access status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Iasr(pub u32);
    impl Iasr {
        #[doc = "Illegal access error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn iaef(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Illegal access error flag."]
        #[inline(always)]
        pub const fn set_iaef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
    }
    impl Default for Iasr {
        #[inline(always)]
        fn default() -> Iasr {
            Iasr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Iasr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Iasr").field("iaef", &self.iaef()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Iasr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Iasr {{ iaef: {=bool:?} }}", self.iaef())
        }
    }
    #[doc = "MCE region x configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Regcr(pub u32);
    impl Regcr {
        #[doc = "Base region enable."]
        #[must_use]
        #[inline(always)]
        pub const fn bren(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Base region enable."]
        #[inline(always)]
        pub const fn set_bren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Context ID (0 = master keys MKEYR/FMKEYR, 1 = cipher context 1, 2 = cipher context 2, 3 reserved)."]
        #[must_use]
        #[inline(always)]
        pub const fn ctxid(&self) -> u8 {
            let val = (self.0 >> 9usize) & 0x03;
            val as u8
        }
        #[doc = "Context ID (0 = master keys MKEYR/FMKEYR, 1 = cipher context 1, 2 = cipher context 2, 3 reserved)."]
        #[inline(always)]
        pub const fn set_ctxid(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 9usize)) | (((val as u32) & 0x03) << 9usize);
        }
        #[doc = "Encrypted region."]
        #[must_use]
        #[inline(always)]
        pub const fn enc(&self) -> super::vals::Enc {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Enc::from_bits(val as u8)
        }
        #[doc = "Encrypted region."]
        #[inline(always)]
        pub const fn set_enc(&mut self, val: super::vals::Enc) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
        }
    }
    impl Default for Regcr {
        #[inline(always)]
        fn default() -> Regcr {
            Regcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Regcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Regcr")
                .field("bren", &self.bren())
                .field("ctxid", &self.ctxid())
                .field("enc", &self.enc())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Regcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Regcr {{ bren: {=bool:?}, ctxid: {=u8:?}, enc: {:?} }}",
                self.bren(),
                self.ctxid(),
                self.enc()
            )
        }
    }
    #[doc = "MCE start address for region x register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Saddr(pub u32);
    impl Saddr {
        #[doc = "Region address start."]
        #[must_use]
        #[inline(always)]
        pub const fn baddstart(&self) -> u32 {
            let val = (self.0 >> 12usize) & 0x000f_ffff;
            val as u32
        }
        #[doc = "Region address start."]
        #[inline(always)]
        pub const fn set_baddstart(&mut self, val: u32) {
            self.0 = (self.0 & !(0x000f_ffff << 12usize)) | (((val as u32) & 0x000f_ffff) << 12usize);
        }
    }
    impl Default for Saddr {
        #[inline(always)]
        fn default() -> Saddr {
            Saddr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Saddr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Saddr").field("baddstart", &self.baddstart()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Saddr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Saddr {{ baddstart: {=u32:?} }}", self.baddstart())
        }
    }
    #[doc = "MCE status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "Master key valid."]
        #[must_use]
        #[inline(always)]
        pub const fn mkvalid(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Master key valid."]
        #[inline(always)]
        pub const fn set_mkvalid(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Fast master key valid."]
        #[must_use]
        #[inline(always)]
        pub const fn fmkvalid(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Fast master key valid."]
        #[inline(always)]
        pub const fn set_fmkvalid(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "encryption disabled."]
        #[must_use]
        #[inline(always)]
        pub const fn encdis(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "encryption disabled."]
        #[inline(always)]
        pub const fn set_encdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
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
                .field("mkvalid", &self.mkvalid())
                .field("fmkvalid", &self.fmkvalid())
                .field("encdis", &self.encdis())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ mkvalid: {=bool:?}, fmkvalid: {=bool:?}, encdis: {=bool:?} }}",
                self.mkvalid(),
                self.fmkvalid(),
                self.encdis()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ciphersel {
        #[doc = "No cipher selected. Accesses to encrypted regions with BREN = 1 return zero / are ignored and set IAEF."]
        Disable = 0x0,
        #[doc = "AES-128 cipher selected for all encrypted regions"]
        Aes128 = 0x01,
        #[doc = "Noekeon cipher selected for all encrypted regions"]
        Noekeon = 0x02,
        #[doc = "AES-256 cipher selected for all encrypted regions"]
        Aes256 = 0x03,
    }
    impl Ciphersel {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ciphersel {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ciphersel {
        #[inline(always)]
        fn from(val: u8) -> Ciphersel {
            Ciphersel::from_bits(val)
        }
    }
    impl From<Ciphersel> for u8 {
        #[inline(always)]
        fn from(val: Ciphersel) -> u8 {
            Ciphersel::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Enc {
        #[doc = "No effect (region not encrypted)"]
        Disable = 0x0,
        #[doc = "Stream cipher"]
        Stream = 0x01,
        #[doc = "SCA resistant block cipher"]
        Block = 0x02,
        #[doc = "Fast block cipher"]
        FastBlock = 0x03,
    }
    impl Enc {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Enc {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Enc {
        #[inline(always)]
        fn from(val: u8) -> Enc {
            Enc::from_bits(val)
        }
    }
    impl From<Enc> for u8 {
        #[inline(always)]
        fn from(val: Enc) -> u8 {
            Enc::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Mode {
        #[doc = "Stream cipher is allowed with this cipher context (MODE = 0X)"]
        Stream = 0x0,
        _RESERVED_1 = 0x01,
        #[doc = "Block cipher is allowed with this cipher context"]
        Block = 0x02,
        #[doc = "Fast block cipher is allowed with this cipher context"]
        FastBlock = 0x03,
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
