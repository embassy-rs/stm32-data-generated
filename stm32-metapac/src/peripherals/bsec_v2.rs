#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Boot and security control."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Bsec {
    ptr: *mut u8,
}
unsafe impl Send for Bsec {}
unsafe impl Sync for Bsec {}
impl Bsec {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "BSEC fuse value register."]
    #[inline(always)]
    pub const fn fvr(self, n: usize) -> crate::common::Reg<regs::Fvr, crate::common::RW> {
        assert!(n < 376usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
    #[doc = "BSEC sticky program lock register."]
    #[inline(always)]
    pub const fn splock(self, n: usize) -> crate::common::Reg<regs::Wordlock, crate::common::RW> {
        assert!(n < 12usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0800usize + n * 4usize) as _) }
    }
    #[doc = "BSEC sticky write lock register."]
    #[inline(always)]
    pub const fn swlock(self, n: usize) -> crate::common::Reg<regs::Wordlock, crate::common::RW> {
        assert!(n < 12usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0840usize + n * 4usize) as _) }
    }
    #[doc = "BSEC sticky read lock register."]
    #[inline(always)]
    pub const fn srlock(self, n: usize) -> crate::common::Reg<regs::Wordlock, crate::common::RW> {
        assert!(n < 12usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0880usize + n * 4usize) as _) }
    }
    #[doc = "BSEC OTP valid status register."]
    #[inline(always)]
    pub const fn otpvldr(self, n: usize) -> crate::common::Reg<regs::Otpvldr, crate::common::R> {
        assert!(n < 12usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08c0usize + n * 4usize) as _) }
    }
    #[doc = "BSEC shadow fuse status register."]
    #[inline(always)]
    pub const fn sfsr(self, n: usize) -> crate::common::Reg<regs::Sfsr, crate::common::R> {
        assert!(n < 12usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0940usize + n * 4usize) as _) }
    }
    #[doc = "BSEC OTP control register."]
    #[inline(always)]
    pub const fn otpcr(self) -> crate::common::Reg<regs::Otpcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c04usize) as _) }
    }
    #[doc = "BSEC OTP write data register."]
    #[inline(always)]
    pub const fn wdr(self) -> crate::common::Reg<regs::Wdr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0c08usize) as _) }
    }
    #[doc = "BSEC scratch register."]
    #[inline(always)]
    pub const fn scratchr(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e00usize + n * 4usize) as _) }
    }
    #[doc = "BSEC global lock register."]
    #[inline(always)]
    pub const fn lockr(self) -> crate::common::Reg<regs::Lockr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e10usize) as _) }
    }
    #[doc = "BSEC JTAG input register."]
    #[inline(always)]
    pub const fn jtaginr(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e14usize) as _) }
    }
    #[doc = "BSEC JTAG output register."]
    #[inline(always)]
    pub const fn jtagoutr(self) -> crate::common::Reg<u32, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e18usize) as _) }
    }
    #[doc = "BSEC unmap register."]
    #[inline(always)]
    pub const fn unmapr(self) -> crate::common::Reg<regs::Unmapr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e24usize) as _) }
    }
    #[doc = "BSEC status register."]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e40usize) as _) }
    }
    #[doc = "BSEC OTP status register."]
    #[inline(always)]
    pub const fn otpsr(self) -> crate::common::Reg<regs::Otpsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e44usize) as _) }
    }
    #[doc = "BSEC epoch register."]
    #[inline(always)]
    pub const fn epochr(self, n: usize) -> crate::common::Reg<u32, crate::common::R> {
        assert!(n < 2usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e80usize + n * 4usize) as _) }
    }
    #[doc = "BSEC epoch selection control register."]
    #[inline(always)]
    pub const fn epochselcr(self) -> crate::common::Reg<regs::Epochselcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e88usize) as _) }
    }
    #[doc = "BSEC debug control register."]
    #[inline(always)]
    pub const fn dbgcr(self) -> crate::common::Reg<regs::Dbgcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e8cusize) as _) }
    }
    #[doc = "BSEC AP unlock register."]
    #[inline(always)]
    pub const fn ap_unlock(self) -> crate::common::Reg<regs::ApUnlock, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e90usize) as _) }
    }
    #[doc = "BSEC HDPL status register."]
    #[inline(always)]
    pub const fn hdplsr(self) -> crate::common::Reg<regs::Hdplsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e94usize) as _) }
    }
    #[doc = "BSEC HDPL control register."]
    #[inline(always)]
    pub const fn hdplcr(self) -> crate::common::Reg<regs::Hdplcr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e98usize) as _) }
    }
    #[doc = "BSEC next HDPL control register."]
    #[inline(always)]
    pub const fn nexthdplcr(self) -> crate::common::Reg<regs::Nexthdplcr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e9cusize) as _) }
    }
    #[doc = "BSEC write-once scratch register."]
    #[inline(always)]
    pub const fn woscr(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0f40usize + n * 4usize) as _) }
    }
    #[doc = "BSEC hot reset count register."]
    #[inline(always)]
    pub const fn hrcr(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fe8usize) as _) }
    }
    #[doc = "BSEC warm reset count register."]
    #[inline(always)]
    pub const fn wrcr(self) -> crate::common::Reg<u32, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0fecusize) as _) }
    }
}
pub mod regs {
    #[doc = "BSEC AP unlock register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ApUnlock(pub u32);
    impl ApUnlock {
        #[doc = "Unlock debug access port when 0xB4."]
        #[must_use]
        #[inline(always)]
        pub const fn unlock(&self) -> super::vals::Unlock {
            let val = (self.0 >> 0usize) & 0xff;
            super::vals::Unlock::from_bits(val as u8)
        }
        #[doc = "Unlock debug access port when 0xB4."]
        #[inline(always)]
        pub const fn set_unlock(&mut self, val: super::vals::Unlock) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u32) & 0xff) << 0usize);
        }
    }
    impl Default for ApUnlock {
        #[inline(always)]
        fn default() -> ApUnlock {
            ApUnlock(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for ApUnlock {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("ApUnlock").field("unlock", &self.unlock()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ApUnlock {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "ApUnlock {{ unlock: {:?} }}", self.unlock())
        }
    }
    #[doc = "BSEC debug control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dbgcr(pub u32);
    impl Dbgcr {
        #[doc = "Nonsecure debug authorized when 0xB4 and the level in BSEC_HDPLSR is greater than or equal to AUTH_HDPL."]
        #[must_use]
        #[inline(always)]
        pub const fn unlock(&self) -> super::vals::Unlock {
            let val = (self.0 >> 8usize) & 0xff;
            super::vals::Unlock::from_bits(val as u8)
        }
        #[doc = "Nonsecure debug authorized when 0xB4 and the level in BSEC_HDPLSR is greater than or equal to AUTH_HDPL."]
        #[inline(always)]
        pub const fn set_unlock(&mut self, val: super::vals::Unlock) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val.to_bits() as u32) & 0xff) << 8usize);
        }
        #[doc = "Level at which debug may be opened."]
        #[must_use]
        #[inline(always)]
        pub const fn auth_hdpl(&self) -> super::vals::Hdpl {
            let val = (self.0 >> 16usize) & 0xff;
            super::vals::Hdpl::from_bits(val as u8)
        }
        #[doc = "Level at which debug may be opened."]
        #[inline(always)]
        pub const fn set_auth_hdpl(&mut self, val: super::vals::Hdpl) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val.to_bits() as u32) & 0xff) << 16usize);
        }
        #[doc = "Secure debug authorized when 0xB4, UNLOCK is 0xB4 and the level in BSEC_HDPLSR is greater than or equal to AUTH_HDPL."]
        #[must_use]
        #[inline(always)]
        pub const fn auth_sec(&self) -> super::vals::Unlock {
            let val = (self.0 >> 24usize) & 0xff;
            super::vals::Unlock::from_bits(val as u8)
        }
        #[doc = "Secure debug authorized when 0xB4, UNLOCK is 0xB4 and the level in BSEC_HDPLSR is greater than or equal to AUTH_HDPL."]
        #[inline(always)]
        pub const fn set_auth_sec(&mut self, val: super::vals::Unlock) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val.to_bits() as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Dbgcr {
        #[inline(always)]
        fn default() -> Dbgcr {
            Dbgcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dbgcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dbgcr")
                .field("unlock", &self.unlock())
                .field("auth_hdpl", &self.auth_hdpl())
                .field("auth_sec", &self.auth_sec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dbgcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dbgcr {{ unlock: {:?}, auth_hdpl: {:?}, auth_sec: {:?} }}",
                self.unlock(),
                self.auth_hdpl(),
                self.auth_sec()
            )
        }
    }
    #[doc = "BSEC epoch selection control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Epochselcr(pub u32);
    impl Epochselcr {
        #[doc = "Selection of the epoch value sent to SAES. 0 = BSEC_EPOCHR0, 1 = BSEC_EPOCHR1."]
        #[must_use]
        #[inline(always)]
        pub const fn epoch_sel(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Selection of the epoch value sent to SAES. 0 = BSEC_EPOCHR0, 1 = BSEC_EPOCHR1."]
        #[inline(always)]
        pub const fn set_epoch_sel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
    }
    impl Default for Epochselcr {
        #[inline(always)]
        fn default() -> Epochselcr {
            Epochselcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Epochselcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Epochselcr")
                .field("epoch_sel", &self.epoch_sel())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Epochselcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Epochselcr {{ epoch_sel: {=bool:?} }}", self.epoch_sel())
        }
    }
    #[doc = "BSEC fuse value register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fvr(pub u32);
    impl Fvr {
        #[doc = "Fuse value."]
        #[must_use]
        #[inline(always)]
        pub const fn fv(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Fuse value."]
        #[inline(always)]
        pub const fn set_fv(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Fvr {
        #[inline(always)]
        fn default() -> Fvr {
            Fvr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fvr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fvr").field("fv", &self.fv()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fvr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Fvr {{ fv: {=u32:?} }}", self.fv())
        }
    }
    #[doc = "BSEC HDPL control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hdplcr(pub u32);
    impl Hdplcr {
        #[doc = "Increment HDPL. When HDPL is less than 3, writing 0x60B166E7 increments HDPL by one. Other writes are ignored."]
        #[must_use]
        #[inline(always)]
        pub const fn incr_hdpl(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Increment HDPL. When HDPL is less than 3, writing 0x60B166E7 increments HDPL by one. Other writes are ignored."]
        #[inline(always)]
        pub const fn set_incr_hdpl(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Hdplcr {
        #[inline(always)]
        fn default() -> Hdplcr {
            Hdplcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hdplcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hdplcr").field("incr_hdpl", &self.incr_hdpl()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hdplcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hdplcr {{ incr_hdpl: {=u32:?} }}", self.incr_hdpl())
        }
    }
    #[doc = "BSEC HDPL status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hdplsr(pub u32);
    impl Hdplsr {
        #[doc = "Current hardware device protection level."]
        #[must_use]
        #[inline(always)]
        pub const fn hdpl(&self) -> super::vals::Hdpl {
            let val = (self.0 >> 0usize) & 0xff;
            super::vals::Hdpl::from_bits(val as u8)
        }
        #[doc = "Current hardware device protection level."]
        #[inline(always)]
        pub const fn set_hdpl(&mut self, val: super::vals::Hdpl) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val.to_bits() as u32) & 0xff) << 0usize);
        }
    }
    impl Default for Hdplsr {
        #[inline(always)]
        fn default() -> Hdplsr {
            Hdplsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hdplsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hdplsr").field("hdpl", &self.hdpl()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hdplsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Hdplsr {{ hdpl: {:?} }}", self.hdpl())
        }
    }
    #[doc = "BSEC lock register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Lockr(pub u32);
    impl Lockr {
        #[doc = "Global write lock. When set, writes to BSEC registers are ignored (fuse programming and fuse reload disabled)."]
        #[must_use]
        #[inline(always)]
        pub const fn gwlock(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Global write lock. When set, writes to BSEC registers are ignored (fuse programming and fuse reload disabled)."]
        #[inline(always)]
        pub const fn set_gwlock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Hardware key lock. When set, the derived hardware unique key (DHUK) in SAES is not usable."]
        #[must_use]
        #[inline(always)]
        pub const fn hklock(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Hardware key lock. When set, the derived hardware unique key (DHUK) in SAES is not usable."]
        #[inline(always)]
        pub const fn set_hklock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
    }
    impl Default for Lockr {
        #[inline(always)]
        fn default() -> Lockr {
            Lockr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Lockr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Lockr")
                .field("gwlock", &self.gwlock())
                .field("hklock", &self.hklock())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Lockr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Lockr {{ gwlock: {=bool:?}, hklock: {=bool:?} }}",
                self.gwlock(),
                self.hklock()
            )
        }
    }
    #[doc = "BSEC next HDPL control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Nexthdplcr(pub u32);
    impl Nexthdplcr {
        #[doc = "Amount to add to BSEC_HDPLSR to generate the obk_hdpl output to SAES (clamped at 3)."]
        #[must_use]
        #[inline(always)]
        pub const fn incr(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Amount to add to BSEC_HDPLSR to generate the obk_hdpl output to SAES (clamped at 3)."]
        #[inline(always)]
        pub const fn set_incr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
    }
    impl Default for Nexthdplcr {
        #[inline(always)]
        fn default() -> Nexthdplcr {
            Nexthdplcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Nexthdplcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Nexthdplcr").field("incr", &self.incr()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Nexthdplcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Nexthdplcr {{ incr: {=u8:?} }}", self.incr())
        }
    }
    #[doc = "BSEC OTP control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Otpcr(pub u32);
    impl Otpcr {
        #[doc = "Fuse word address."]
        #[must_use]
        #[inline(always)]
        pub const fn addr(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x01ff;
            val as u16
        }
        #[doc = "Fuse word address."]
        #[inline(always)]
        pub const fn set_addr(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 0usize)) | (((val as u32) & 0x01ff) << 0usize);
        }
        #[doc = "Fuse word programming. 0 = read operation, 1 = programming operation."]
        #[must_use]
        #[inline(always)]
        pub const fn prog(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Fuse word programming. 0 = read operation, 1 = programming operation."]
        #[inline(always)]
        pub const fn set_prog(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Permanent programming lock."]
        #[must_use]
        #[inline(always)]
        pub const fn pplock(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Permanent programming lock."]
        #[inline(always)]
        pub const fn set_pplock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Last CID. Always reads 001."]
        #[must_use]
        #[inline(always)]
        pub const fn lastcid(&self) -> u8 {
            let val = (self.0 >> 19usize) & 0x07;
            val as u8
        }
        #[doc = "Last CID. Always reads 001."]
        #[inline(always)]
        pub const fn set_lastcid(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 19usize)) | (((val as u32) & 0x07) << 19usize);
        }
    }
    impl Default for Otpcr {
        #[inline(always)]
        fn default() -> Otpcr {
            Otpcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Otpcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Otpcr")
                .field("addr", &self.addr())
                .field("prog", &self.prog())
                .field("pplock", &self.pplock())
                .field("lastcid", &self.lastcid())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Otpcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Otpcr {{ addr: {=u16:?}, prog: {=bool:?}, pplock: {=bool:?}, lastcid: {=u8:?} }}",
                self.addr(),
                self.prog(),
                self.pplock(),
                self.lastcid()
            )
        }
    }
    #[doc = "BSEC OTP status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Otpsr(pub u32);
    impl Otpsr {
        #[doc = "Busy flag."]
        #[must_use]
        #[inline(always)]
        pub const fn busy(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Busy flag."]
        #[inline(always)]
        pub const fn set_busy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Initialization done. Set when BSEC reset operations are completed."]
        #[must_use]
        #[inline(always)]
        pub const fn init_done(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Initialization done. Set when BSEC reset operations are completed."]
        #[inline(always)]
        pub const fn set_init_done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Hide upper fuse words. Set when fuse words 256 to 383 are hidden."]
        #[must_use]
        #[inline(always)]
        pub const fn hideup(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Hide upper fuse words. Set when fuse words 256 to 383 are hidden."]
        #[inline(always)]
        pub const fn set_hideup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "OTP not virgin. Set when fuse word 0 is non-zero after BSEC reset operations."]
        #[must_use]
        #[inline(always)]
        pub const fn otpnvir(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "OTP not virgin. Set when fuse word 0 is non-zero after BSEC reset operations."]
        #[inline(always)]
        pub const fn set_otpnvir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "OTP with error. Set when at least one error is detected during BSEC reset operations."]
        #[must_use]
        #[inline(always)]
        pub const fn otperr(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "OTP with error. Set when at least one error is detected during BSEC reset operations."]
        #[inline(always)]
        pub const fn set_otperr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "OTP with single error correction during BSEC reset operations."]
        #[must_use]
        #[inline(always)]
        pub const fn otpsec(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "OTP with single error correction during BSEC reset operations."]
        #[inline(always)]
        pub const fn set_otpsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Programming failed. Set when the last OTP programming by BSEC failed."]
        #[must_use]
        #[inline(always)]
        pub const fn progfail(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Programming failed. Set when the last OTP programming by BSEC failed."]
        #[inline(always)]
        pub const fn set_progfail(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Disturb flag."]
        #[must_use]
        #[inline(always)]
        pub const fn disturbf(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Disturb flag."]
        #[inline(always)]
        pub const fn set_disturbf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Double error detection flag."]
        #[must_use]
        #[inline(always)]
        pub const fn dedf(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Double error detection flag."]
        #[inline(always)]
        pub const fn set_dedf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Single error correction flag."]
        #[must_use]
        #[inline(always)]
        pub const fn secf(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Single error correction flag."]
        #[inline(always)]
        pub const fn set_secf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Permanent programming lock flag. Set when the most recently read word is permanently locked."]
        #[must_use]
        #[inline(always)]
        pub const fn pplf(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Permanent programming lock flag. Set when the most recently read word is permanently locked."]
        #[inline(always)]
        pub const fn set_pplf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Permanent programming lock mismatch flag."]
        #[must_use]
        #[inline(always)]
        pub const fn pplmf(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Permanent programming lock mismatch flag."]
        #[inline(always)]
        pub const fn set_pplmf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Addresses mismatch error flag."]
        #[must_use]
        #[inline(always)]
        pub const fn amef(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Addresses mismatch error flag."]
        #[inline(always)]
        pub const fn set_amef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
    }
    impl Default for Otpsr {
        #[inline(always)]
        fn default() -> Otpsr {
            Otpsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Otpsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Otpsr")
                .field("busy", &self.busy())
                .field("init_done", &self.init_done())
                .field("hideup", &self.hideup())
                .field("otpnvir", &self.otpnvir())
                .field("otperr", &self.otperr())
                .field("otpsec", &self.otpsec())
                .field("progfail", &self.progfail())
                .field("disturbf", &self.disturbf())
                .field("dedf", &self.dedf())
                .field("secf", &self.secf())
                .field("pplf", &self.pplf())
                .field("pplmf", &self.pplmf())
                .field("amef", &self.amef())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Otpsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Otpsr {{ busy: {=bool:?}, init_done: {=bool:?}, hideup: {=bool:?}, otpnvir: {=bool:?}, otperr: {=bool:?}, otpsec: {=bool:?}, progfail: {=bool:?}, disturbf: {=bool:?}, dedf: {=bool:?}, secf: {=bool:?}, pplf: {=bool:?}, pplmf: {=bool:?}, amef: {=bool:?} }}",
                self.busy(),
                self.init_done(),
                self.hideup(),
                self.otpnvir(),
                self.otperr(),
                self.otpsec(),
                self.progfail(),
                self.disturbf(),
                self.dedf(),
                self.secf(),
                self.pplf(),
                self.pplmf(),
                self.amef()
            )
        }
    }
    #[doc = "BSEC OTP valid register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Otpvldr(pub u32);
    impl Otpvldr {
        #[doc = "Valid flag for shadow register i + 32 * x. 0 = an error occurred while the fuse word was last reloaded, 1 = last reload done without error."]
        #[must_use]
        #[inline(always)]
        pub const fn vldf(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Valid flag for shadow register i + 32 * x. 0 = an error occurred while the fuse word was last reloaded, 1 = last reload done without error."]
        #[inline(always)]
        pub const fn set_vldf(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Otpvldr {
        #[inline(always)]
        fn default() -> Otpvldr {
            Otpvldr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Otpvldr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Otpvldr")
                .field("vldf[0]", &self.vldf(0usize))
                .field("vldf[1]", &self.vldf(1usize))
                .field("vldf[2]", &self.vldf(2usize))
                .field("vldf[3]", &self.vldf(3usize))
                .field("vldf[4]", &self.vldf(4usize))
                .field("vldf[5]", &self.vldf(5usize))
                .field("vldf[6]", &self.vldf(6usize))
                .field("vldf[7]", &self.vldf(7usize))
                .field("vldf[8]", &self.vldf(8usize))
                .field("vldf[9]", &self.vldf(9usize))
                .field("vldf[10]", &self.vldf(10usize))
                .field("vldf[11]", &self.vldf(11usize))
                .field("vldf[12]", &self.vldf(12usize))
                .field("vldf[13]", &self.vldf(13usize))
                .field("vldf[14]", &self.vldf(14usize))
                .field("vldf[15]", &self.vldf(15usize))
                .field("vldf[16]", &self.vldf(16usize))
                .field("vldf[17]", &self.vldf(17usize))
                .field("vldf[18]", &self.vldf(18usize))
                .field("vldf[19]", &self.vldf(19usize))
                .field("vldf[20]", &self.vldf(20usize))
                .field("vldf[21]", &self.vldf(21usize))
                .field("vldf[22]", &self.vldf(22usize))
                .field("vldf[23]", &self.vldf(23usize))
                .field("vldf[24]", &self.vldf(24usize))
                .field("vldf[25]", &self.vldf(25usize))
                .field("vldf[26]", &self.vldf(26usize))
                .field("vldf[27]", &self.vldf(27usize))
                .field("vldf[28]", &self.vldf(28usize))
                .field("vldf[29]", &self.vldf(29usize))
                .field("vldf[30]", &self.vldf(30usize))
                .field("vldf[31]", &self.vldf(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Otpvldr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Otpvldr {{ vldf[0]: {=bool:?}, vldf[1]: {=bool:?}, vldf[2]: {=bool:?}, vldf[3]: {=bool:?}, vldf[4]: {=bool:?}, vldf[5]: {=bool:?}, vldf[6]: {=bool:?}, vldf[7]: {=bool:?}, vldf[8]: {=bool:?}, vldf[9]: {=bool:?}, vldf[10]: {=bool:?}, vldf[11]: {=bool:?}, vldf[12]: {=bool:?}, vldf[13]: {=bool:?}, vldf[14]: {=bool:?}, vldf[15]: {=bool:?}, vldf[16]: {=bool:?}, vldf[17]: {=bool:?}, vldf[18]: {=bool:?}, vldf[19]: {=bool:?}, vldf[20]: {=bool:?}, vldf[21]: {=bool:?}, vldf[22]: {=bool:?}, vldf[23]: {=bool:?}, vldf[24]: {=bool:?}, vldf[25]: {=bool:?}, vldf[26]: {=bool:?}, vldf[27]: {=bool:?}, vldf[28]: {=bool:?}, vldf[29]: {=bool:?}, vldf[30]: {=bool:?}, vldf[31]: {=bool:?} }}",
                self.vldf(0usize),
                self.vldf(1usize),
                self.vldf(2usize),
                self.vldf(3usize),
                self.vldf(4usize),
                self.vldf(5usize),
                self.vldf(6usize),
                self.vldf(7usize),
                self.vldf(8usize),
                self.vldf(9usize),
                self.vldf(10usize),
                self.vldf(11usize),
                self.vldf(12usize),
                self.vldf(13usize),
                self.vldf(14usize),
                self.vldf(15usize),
                self.vldf(16usize),
                self.vldf(17usize),
                self.vldf(18usize),
                self.vldf(19usize),
                self.vldf(20usize),
                self.vldf(21usize),
                self.vldf(22usize),
                self.vldf(23usize),
                self.vldf(24usize),
                self.vldf(25usize),
                self.vldf(26usize),
                self.vldf(27usize),
                self.vldf(28usize),
                self.vldf(29usize),
                self.vldf(30usize),
                self.vldf(31usize)
            )
        }
    }
    #[doc = "BSEC shadowed fuses status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sfsr(pub u32);
    impl Sfsr {
        #[doc = "Shadowed fuse word i + 32 * x. 1 = the fuse word is shadowed in BSEC_FVR."]
        #[must_use]
        #[inline(always)]
        pub const fn sfw(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Shadowed fuse word i + 32 * x. 1 = the fuse word is shadowed in BSEC_FVR."]
        #[inline(always)]
        pub const fn set_sfw(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Sfsr {
        #[inline(always)]
        fn default() -> Sfsr {
            Sfsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Sfsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Sfsr")
                .field("sfw[0]", &self.sfw(0usize))
                .field("sfw[1]", &self.sfw(1usize))
                .field("sfw[2]", &self.sfw(2usize))
                .field("sfw[3]", &self.sfw(3usize))
                .field("sfw[4]", &self.sfw(4usize))
                .field("sfw[5]", &self.sfw(5usize))
                .field("sfw[6]", &self.sfw(6usize))
                .field("sfw[7]", &self.sfw(7usize))
                .field("sfw[8]", &self.sfw(8usize))
                .field("sfw[9]", &self.sfw(9usize))
                .field("sfw[10]", &self.sfw(10usize))
                .field("sfw[11]", &self.sfw(11usize))
                .field("sfw[12]", &self.sfw(12usize))
                .field("sfw[13]", &self.sfw(13usize))
                .field("sfw[14]", &self.sfw(14usize))
                .field("sfw[15]", &self.sfw(15usize))
                .field("sfw[16]", &self.sfw(16usize))
                .field("sfw[17]", &self.sfw(17usize))
                .field("sfw[18]", &self.sfw(18usize))
                .field("sfw[19]", &self.sfw(19usize))
                .field("sfw[20]", &self.sfw(20usize))
                .field("sfw[21]", &self.sfw(21usize))
                .field("sfw[22]", &self.sfw(22usize))
                .field("sfw[23]", &self.sfw(23usize))
                .field("sfw[24]", &self.sfw(24usize))
                .field("sfw[25]", &self.sfw(25usize))
                .field("sfw[26]", &self.sfw(26usize))
                .field("sfw[27]", &self.sfw(27usize))
                .field("sfw[28]", &self.sfw(28usize))
                .field("sfw[29]", &self.sfw(29usize))
                .field("sfw[30]", &self.sfw(30usize))
                .field("sfw[31]", &self.sfw(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sfsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sfsr {{ sfw[0]: {=bool:?}, sfw[1]: {=bool:?}, sfw[2]: {=bool:?}, sfw[3]: {=bool:?}, sfw[4]: {=bool:?}, sfw[5]: {=bool:?}, sfw[6]: {=bool:?}, sfw[7]: {=bool:?}, sfw[8]: {=bool:?}, sfw[9]: {=bool:?}, sfw[10]: {=bool:?}, sfw[11]: {=bool:?}, sfw[12]: {=bool:?}, sfw[13]: {=bool:?}, sfw[14]: {=bool:?}, sfw[15]: {=bool:?}, sfw[16]: {=bool:?}, sfw[17]: {=bool:?}, sfw[18]: {=bool:?}, sfw[19]: {=bool:?}, sfw[20]: {=bool:?}, sfw[21]: {=bool:?}, sfw[22]: {=bool:?}, sfw[23]: {=bool:?}, sfw[24]: {=bool:?}, sfw[25]: {=bool:?}, sfw[26]: {=bool:?}, sfw[27]: {=bool:?}, sfw[28]: {=bool:?}, sfw[29]: {=bool:?}, sfw[30]: {=bool:?}, sfw[31]: {=bool:?} }}",
                self.sfw(0usize),
                self.sfw(1usize),
                self.sfw(2usize),
                self.sfw(3usize),
                self.sfw(4usize),
                self.sfw(5usize),
                self.sfw(6usize),
                self.sfw(7usize),
                self.sfw(8usize),
                self.sfw(9usize),
                self.sfw(10usize),
                self.sfw(11usize),
                self.sfw(12usize),
                self.sfw(13usize),
                self.sfw(14usize),
                self.sfw(15usize),
                self.sfw(16usize),
                self.sfw(17usize),
                self.sfw(18usize),
                self.sfw(19usize),
                self.sfw(20usize),
                self.sfw(21usize),
                self.sfw(22usize),
                self.sfw(23usize),
                self.sfw(24usize),
                self.sfw(25usize),
                self.sfw(26usize),
                self.sfw(27usize),
                self.sfw(28usize),
                self.sfw(29usize),
                self.sfw(30usize),
                self.sfw(31usize)
            )
        }
    }
    #[doc = "BSEC status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "Hardware key valid. When set, DHUK can be used in SAES."]
        #[must_use]
        #[inline(always)]
        pub const fn hvalid(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Hardware key valid. When set, DHUK can be used in SAES."]
        #[inline(always)]
        pub const fn set_hvalid(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Debug request. Host debugger is requesting debug."]
        #[must_use]
        #[inline(always)]
        pub const fn dbgreq(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Debug request. Host debugger is requesting debug."]
        #[inline(always)]
        pub const fn set_dbgreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Non-volatile state."]
        #[must_use]
        #[inline(always)]
        pub const fn nvstate(&self) -> super::vals::Nvstate {
            let val = (self.0 >> 26usize) & 0x3f;
            super::vals::Nvstate::from_bits(val as u8)
        }
        #[doc = "Non-volatile state."]
        #[inline(always)]
        pub const fn set_nvstate(&mut self, val: super::vals::Nvstate) {
            self.0 = (self.0 & !(0x3f << 26usize)) | (((val.to_bits() as u32) & 0x3f) << 26usize);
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
                .field("hvalid", &self.hvalid())
                .field("dbgreq", &self.dbgreq())
                .field("nvstate", &self.nvstate())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ hvalid: {=bool:?}, dbgreq: {=bool:?}, nvstate: {:?} }}",
                self.hvalid(),
                self.dbgreq(),
                self.nvstate()
            )
        }
    }
    #[doc = "BSEC unmap register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Unmapr(pub u32);
    impl Unmapr {
        #[doc = "Unmap key. If equal to 0xA1C0DE0D the whole ROM is visible, else ROM is partially hidden."]
        #[must_use]
        #[inline(always)]
        pub const fn unmap(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Unmap key. If equal to 0xA1C0DE0D the whole ROM is visible, else ROM is partially hidden."]
        #[inline(always)]
        pub const fn set_unmap(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Unmapr {
        #[inline(always)]
        fn default() -> Unmapr {
            Unmapr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Unmapr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Unmapr").field("unmap", &self.unmap()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Unmapr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Unmapr {{ unmap: {=u32:?} }}", self.unmap())
        }
    }
    #[doc = "BSEC write data register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wdr(pub u32);
    impl Wdr {
        #[doc = "OTP write data."]
        #[must_use]
        #[inline(always)]
        pub const fn wrdata(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "OTP write data."]
        #[inline(always)]
        pub const fn set_wrdata(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Wdr {
        #[inline(always)]
        fn default() -> Wdr {
            Wdr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wdr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wdr").field("wrdata", &self.wrdata()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wdr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Wdr {{ wrdata: {=u32:?} }}", self.wrdata())
        }
    }
    #[doc = "BSEC sticky lock register (SPLOCK, SWLOCK, SRLOCK)."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Wordlock(pub u32);
    impl Wordlock {
        #[doc = "Sticky lock bit for fuse word i + 32 * x (programming lock in SPLOCK, shadow write lock in SWLOCK, reload lock in SRLOCK)."]
        #[must_use]
        #[inline(always)]
        pub const fn lock(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Sticky lock bit for fuse word i + 32 * x (programming lock in SPLOCK, shadow write lock in SWLOCK, reload lock in SRLOCK)."]
        #[inline(always)]
        pub const fn set_lock(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Wordlock {
        #[inline(always)]
        fn default() -> Wordlock {
            Wordlock(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Wordlock {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Wordlock")
                .field("lock[0]", &self.lock(0usize))
                .field("lock[1]", &self.lock(1usize))
                .field("lock[2]", &self.lock(2usize))
                .field("lock[3]", &self.lock(3usize))
                .field("lock[4]", &self.lock(4usize))
                .field("lock[5]", &self.lock(5usize))
                .field("lock[6]", &self.lock(6usize))
                .field("lock[7]", &self.lock(7usize))
                .field("lock[8]", &self.lock(8usize))
                .field("lock[9]", &self.lock(9usize))
                .field("lock[10]", &self.lock(10usize))
                .field("lock[11]", &self.lock(11usize))
                .field("lock[12]", &self.lock(12usize))
                .field("lock[13]", &self.lock(13usize))
                .field("lock[14]", &self.lock(14usize))
                .field("lock[15]", &self.lock(15usize))
                .field("lock[16]", &self.lock(16usize))
                .field("lock[17]", &self.lock(17usize))
                .field("lock[18]", &self.lock(18usize))
                .field("lock[19]", &self.lock(19usize))
                .field("lock[20]", &self.lock(20usize))
                .field("lock[21]", &self.lock(21usize))
                .field("lock[22]", &self.lock(22usize))
                .field("lock[23]", &self.lock(23usize))
                .field("lock[24]", &self.lock(24usize))
                .field("lock[25]", &self.lock(25usize))
                .field("lock[26]", &self.lock(26usize))
                .field("lock[27]", &self.lock(27usize))
                .field("lock[28]", &self.lock(28usize))
                .field("lock[29]", &self.lock(29usize))
                .field("lock[30]", &self.lock(30usize))
                .field("lock[31]", &self.lock(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Wordlock {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Wordlock {{ lock[0]: {=bool:?}, lock[1]: {=bool:?}, lock[2]: {=bool:?}, lock[3]: {=bool:?}, lock[4]: {=bool:?}, lock[5]: {=bool:?}, lock[6]: {=bool:?}, lock[7]: {=bool:?}, lock[8]: {=bool:?}, lock[9]: {=bool:?}, lock[10]: {=bool:?}, lock[11]: {=bool:?}, lock[12]: {=bool:?}, lock[13]: {=bool:?}, lock[14]: {=bool:?}, lock[15]: {=bool:?}, lock[16]: {=bool:?}, lock[17]: {=bool:?}, lock[18]: {=bool:?}, lock[19]: {=bool:?}, lock[20]: {=bool:?}, lock[21]: {=bool:?}, lock[22]: {=bool:?}, lock[23]: {=bool:?}, lock[24]: {=bool:?}, lock[25]: {=bool:?}, lock[26]: {=bool:?}, lock[27]: {=bool:?}, lock[28]: {=bool:?}, lock[29]: {=bool:?}, lock[30]: {=bool:?}, lock[31]: {=bool:?} }}",
                self.lock(0usize),
                self.lock(1usize),
                self.lock(2usize),
                self.lock(3usize),
                self.lock(4usize),
                self.lock(5usize),
                self.lock(6usize),
                self.lock(7usize),
                self.lock(8usize),
                self.lock(9usize),
                self.lock(10usize),
                self.lock(11usize),
                self.lock(12usize),
                self.lock(13usize),
                self.lock(14usize),
                self.lock(15usize),
                self.lock(16usize),
                self.lock(17usize),
                self.lock(18usize),
                self.lock(19usize),
                self.lock(20usize),
                self.lock(21usize),
                self.lock(22usize),
                self.lock(23usize),
                self.lock(24usize),
                self.lock(25usize),
                self.lock(26usize),
                self.lock(27usize),
                self.lock(28usize),
                self.lock(29usize),
                self.lock(30usize),
                self.lock(31usize)
            )
        }
    }
}
pub mod vals {
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Hdpl(u8);
    impl Hdpl {
        #[doc = "Level 1."]
        pub const Level1: Self = Self(0x51);
        #[doc = "Level 3."]
        pub const Level3: Self = Self(0x6f);
        #[doc = "Level 2."]
        pub const Level2: Self = Self(0x8a);
        #[doc = "Level 0."]
        pub const Level0: Self = Self(0xb4);
    }
    impl Hdpl {
        pub const fn from_bits(val: u8) -> Hdpl {
            Self(val & 0xff)
        }
        pub const fn to_bits(self) -> u8 {
            self.0
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hdpl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x51 => f.write_str("Level1"),
                0x6f => f.write_str("Level3"),
                0x8a => f.write_str("Level2"),
                0xb4 => f.write_str("Level0"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hdpl {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x51 => defmt::write!(f, "Level1"),
                0x6f => defmt::write!(f, "Level3"),
                0x8a => defmt::write!(f, "Level2"),
                0xb4 => defmt::write!(f, "Level0"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u8> for Hdpl {
        #[inline(always)]
        fn from(val: u8) -> Hdpl {
            Hdpl::from_bits(val)
        }
    }
    impl From<Hdpl> for u8 {
        #[inline(always)]
        fn from(val: Hdpl) -> u8 {
            Hdpl::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Nvstate {
        _RESERVED_0 = 0x0,
        _RESERVED_1 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
        _RESERVED_4 = 0x04,
        _RESERVED_5 = 0x05,
        _RESERVED_6 = 0x06,
        #[doc = "BSEC-invalid state."]
        Invalid = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        #[doc = "BSEC-closed state."]
        Closed = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
        _RESERVED_10 = 0x10,
        _RESERVED_11 = 0x11,
        _RESERVED_12 = 0x12,
        _RESERVED_13 = 0x13,
        _RESERVED_14 = 0x14,
        _RESERVED_15 = 0x15,
        #[doc = "BSEC-open state."]
        Open = 0x16,
        _RESERVED_17 = 0x17,
        _RESERVED_18 = 0x18,
        _RESERVED_19 = 0x19,
        _RESERVED_1a = 0x1a,
        _RESERVED_1b = 0x1b,
        _RESERVED_1c = 0x1c,
        _RESERVED_1d = 0x1d,
        _RESERVED_1e = 0x1e,
        _RESERVED_1f = 0x1f,
        _RESERVED_20 = 0x20,
        _RESERVED_21 = 0x21,
        _RESERVED_22 = 0x22,
        #[doc = "BSEC-invalid state, with an active confirmed tamper."]
        InvalidTamper = 0x23,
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
    impl Nvstate {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Nvstate {
            unsafe { core::mem::transmute(val & 0x3f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Nvstate {
        #[inline(always)]
        fn from(val: u8) -> Nvstate {
            Nvstate::from_bits(val)
        }
    }
    impl From<Nvstate> for u8 {
        #[inline(always)]
        fn from(val: Nvstate) -> u8 {
            Nvstate::to_bits(val)
        }
    }
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    pub struct Unlock(u8);
    impl Unlock {
        #[doc = "Not authorized / not unlocked (any value other than 0xB4)."]
        pub const Locked: Self = Self(0x0);
        #[doc = "Authorized / unlocked."]
        pub const Unlocked: Self = Self(0xb4);
    }
    impl Unlock {
        pub const fn from_bits(val: u8) -> Unlock {
            Self(val & 0xff)
        }
        pub const fn to_bits(self) -> u8 {
            self.0
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Unlock {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            match self.0 {
                0x0 => f.write_str("Locked"),
                0xb4 => f.write_str("Unlocked"),
                other => core::write!(f, "0x{:02X}", other),
            }
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Unlock {
        fn format(&self, f: defmt::Formatter) {
            match self.0 {
                0x0 => defmt::write!(f, "Locked"),
                0xb4 => defmt::write!(f, "Unlocked"),
                other => defmt::write!(f, "0x{:02X}", other),
            }
        }
    }
    impl From<u8> for Unlock {
        #[inline(always)]
        fn from(val: u8) -> Unlock {
            Unlock::from_bits(val)
        }
    }
    impl From<Unlock> for u8 {
        #[inline(always)]
        fn from(val: Unlock) -> u8 {
            Unlock::to_bits(val)
        }
    }
}
