#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "Block-based memory protection controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Mpcbb {
    ptr: *mut u8,
}
unsafe impl Send for Mpcbb {}
unsafe impl Sync for Mpcbb {}
impl Mpcbb {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "MPCBB control register."]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::MpcbbCr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "MPCBB configuration lock register."]
    #[inline(always)]
    pub const fn cfglock(self) -> crate::common::Reg<regs::Cfglock, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "MPCBB security configuration for super-block register."]
    #[inline(always)]
    pub const fn seccfgr(self, n: usize) -> crate::common::Reg<regs::Seccfgr, crate::common::RW> {
        assert!(n < 24usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize + n * 4usize) as _) }
    }
}
#[doc = "TrustZone illegal access controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tzic {
    ptr: *mut u8,
}
unsafe impl Send for Tzic {}
unsafe impl Sync for Tzic {}
impl Tzic {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "TZIC interrupt enable register."]
    #[inline(always)]
    pub const fn ier(self, n: usize) -> crate::common::Reg<regs::Ier, crate::common::RW> {
        assert!(n < 3usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
    #[doc = "TZIC status register."]
    #[inline(always)]
    pub const fn sr(self, n: usize) -> crate::common::Reg<regs::Sr, crate::common::RW> {
        assert!(n < 3usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize + n * 4usize) as _) }
    }
    #[doc = "TZIC flag clear register."]
    #[inline(always)]
    pub const fn fcr(self, n: usize) -> crate::common::Reg<regs::Fcr, crate::common::RW> {
        assert!(n < 3usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize + n * 4usize) as _) }
    }
}
#[doc = "TrustZone security controller."]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Tzsc {
    ptr: *mut u8,
}
unsafe impl Send for Tzsc {}
unsafe impl Sync for Tzsc {}
impl Tzsc {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "TZSC control register."]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "TZSC secure configuration register 1."]
    #[inline(always)]
    pub const fn seccfgr1(self) -> crate::common::Reg<regs::Seccfgr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "TZSC secure configuration register 2."]
    #[inline(always)]
    pub const fn seccfgr2(self) -> crate::common::Reg<regs::Seccfgr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "TZSC privilege configuration register 1."]
    #[inline(always)]
    pub const fn privcfgr1(self) -> crate::common::Reg<regs::Privcfgr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "TZSC privilege configuration register 2."]
    #[inline(always)]
    pub const fn privcfgr2(self) -> crate::common::Reg<regs::Privcfgr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "TZSC external memory 1 non-secure watermark register 1."]
    #[inline(always)]
    pub const fn mpcwm1ansr(self) -> crate::common::Reg<regs::Mpcwmansr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "TZSC external memory 1 non-secure watermark register 2."]
    #[inline(always)]
    pub const fn mpcwm1bnsr(self) -> crate::common::Reg<regs::Mpcwmbnsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "TZSC external memory 2 non-secure watermark register 1."]
    #[inline(always)]
    pub const fn mpcwm2ansr(self) -> crate::common::Reg<regs::Mpcwmansr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "TZSC external memory 2 non-secure watermark register 2."]
    #[inline(always)]
    pub const fn mpcwm2bnsr(self) -> crate::common::Reg<regs::Mpcwmbnsr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "TZSC external memory 3 non-secure watermark register 1."]
    #[inline(always)]
    pub const fn mpcwm3ansr(self) -> crate::common::Reg<regs::Mpcwmansr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
}
pub mod regs {
    #[doc = "MPCBB configuration lock register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfglock(pub u32);
    impl Cfglock {
        #[doc = "Security/privilege configuration lock for super-block n."]
        #[must_use]
        #[inline(always)]
        pub const fn splck(&self, n: usize) -> bool {
            assert!(n < 24usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Security/privilege configuration lock for super-block n."]
        #[inline(always)]
        pub const fn set_splck(&mut self, n: usize, val: bool) {
            assert!(n < 24usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Cfglock {
        #[inline(always)]
        fn default() -> Cfglock {
            Cfglock(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cfglock {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfglock")
                .field("splck[0]", &self.splck(0usize))
                .field("splck[1]", &self.splck(1usize))
                .field("splck[2]", &self.splck(2usize))
                .field("splck[3]", &self.splck(3usize))
                .field("splck[4]", &self.splck(4usize))
                .field("splck[5]", &self.splck(5usize))
                .field("splck[6]", &self.splck(6usize))
                .field("splck[7]", &self.splck(7usize))
                .field("splck[8]", &self.splck(8usize))
                .field("splck[9]", &self.splck(9usize))
                .field("splck[10]", &self.splck(10usize))
                .field("splck[11]", &self.splck(11usize))
                .field("splck[12]", &self.splck(12usize))
                .field("splck[13]", &self.splck(13usize))
                .field("splck[14]", &self.splck(14usize))
                .field("splck[15]", &self.splck(15usize))
                .field("splck[16]", &self.splck(16usize))
                .field("splck[17]", &self.splck(17usize))
                .field("splck[18]", &self.splck(18usize))
                .field("splck[19]", &self.splck(19usize))
                .field("splck[20]", &self.splck(20usize))
                .field("splck[21]", &self.splck(21usize))
                .field("splck[22]", &self.splck(22usize))
                .field("splck[23]", &self.splck(23usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfglock {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfglock {{ splck[0]: {=bool:?}, splck[1]: {=bool:?}, splck[2]: {=bool:?}, splck[3]: {=bool:?}, splck[4]: {=bool:?}, splck[5]: {=bool:?}, splck[6]: {=bool:?}, splck[7]: {=bool:?}, splck[8]: {=bool:?}, splck[9]: {=bool:?}, splck[10]: {=bool:?}, splck[11]: {=bool:?}, splck[12]: {=bool:?}, splck[13]: {=bool:?}, splck[14]: {=bool:?}, splck[15]: {=bool:?}, splck[16]: {=bool:?}, splck[17]: {=bool:?}, splck[18]: {=bool:?}, splck[19]: {=bool:?}, splck[20]: {=bool:?}, splck[21]: {=bool:?}, splck[22]: {=bool:?}, splck[23]: {=bool:?} }}",
                self.splck(0usize),
                self.splck(1usize),
                self.splck(2usize),
                self.splck(3usize),
                self.splck(4usize),
                self.splck(5usize),
                self.splck(6usize),
                self.splck(7usize),
                self.splck(8usize),
                self.splck(9usize),
                self.splck(10usize),
                self.splck(11usize),
                self.splck(12usize),
                self.splck(13usize),
                self.splck(14usize),
                self.splck(15usize),
                self.splck(16usize),
                self.splck(17usize),
                self.splck(18usize),
                self.splck(19usize),
                self.splck(20usize),
                self.splck(21usize),
                self.splck(22usize),
                self.splck(23usize)
            )
        }
    }
    #[doc = "TZSC control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Lock the configuration of the TZSC SECCFGRn and PRIVCFGRn registers until next reset."]
        #[must_use]
        #[inline(always)]
        pub const fn lck(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Lock the configuration of the TZSC SECCFGRn and PRIVCFGRn registers until next reset."]
        #[inline(always)]
        pub const fn set_lck(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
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
            f.debug_struct("Cr").field("lck", &self.lck()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cr {{ lck: {=bool:?} }}", self.lck())
        }
    }
    #[doc = "TZIC flag clear register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fcr(pub u32);
    impl Fcr {
        #[doc = "Clear the illegal access flag, one bit per source."]
        #[must_use]
        #[inline(always)]
        pub const fn cf(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Clear the illegal access flag, one bit per source."]
        #[inline(always)]
        pub const fn set_cf(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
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
            f.debug_struct("Fcr").field("cf", &self.cf()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Fcr {{ cf: {=u32:?} }}", self.cf())
        }
    }
    #[doc = "TZIC interrupt enable register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ier(pub u32);
    impl Ier {
        #[doc = "Illegal access interrupt enable, one bit per source."]
        #[must_use]
        #[inline(always)]
        pub const fn ie(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Illegal access interrupt enable, one bit per source."]
        #[inline(always)]
        pub const fn set_ie(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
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
            f.debug_struct("Ier").field("ie", &self.ie()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ier {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Ier {{ ie: {=u32:?} }}", self.ie())
        }
    }
    #[doc = "MPCBB control register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct MpcbbCr(pub u32);
    impl MpcbbCr {
        #[doc = "Lock the control register of the MPCBB until next reset."]
        #[must_use]
        #[inline(always)]
        pub const fn glock(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Lock the control register of the MPCBB until next reset."]
        #[inline(always)]
        pub const fn set_glock(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "SRAM clocks security state. Inverts the MPCBB security state reported to the RCC."]
        #[must_use]
        #[inline(always)]
        pub const fn invsecstate(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "SRAM clocks security state. Inverts the MPCBB security state reported to the RCC."]
        #[inline(always)]
        pub const fn set_invsecstate(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Secure read/write illegal access disable."]
        #[must_use]
        #[inline(always)]
        pub const fn srwiladis(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Secure read/write illegal access disable."]
        #[inline(always)]
        pub const fn set_srwiladis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for MpcbbCr {
        #[inline(always)]
        fn default() -> MpcbbCr {
            MpcbbCr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for MpcbbCr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("MpcbbCr")
                .field("glock", &self.glock())
                .field("invsecstate", &self.invsecstate())
                .field("srwiladis", &self.srwiladis())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for MpcbbCr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "MpcbbCr {{ glock: {=bool:?}, invsecstate: {=bool:?}, srwiladis: {=bool:?} }}",
                self.glock(),
                self.invsecstate(),
                self.srwiladis()
            )
        }
    }
    #[doc = "TZSC external memory non-secure watermark register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mpcwmansr(pub u32);
    impl Mpcwmansr {
        #[doc = "Offset of the first non-secure area, in multiples of 128 Kbytes."]
        #[must_use]
        #[inline(always)]
        pub const fn nswm1strt(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Offset of the first non-secure area, in multiples of 128 Kbytes."]
        #[inline(always)]
        pub const fn set_nswm1strt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Length of the first non-secure area, in multiples of 128 Kbytes."]
        #[must_use]
        #[inline(always)]
        pub const fn nswm1lgth(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Length of the first non-secure area, in multiples of 128 Kbytes."]
        #[inline(always)]
        pub const fn set_nswm1lgth(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Mpcwmansr {
        #[inline(always)]
        fn default() -> Mpcwmansr {
            Mpcwmansr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mpcwmansr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mpcwmansr")
                .field("nswm1strt", &self.nswm1strt())
                .field("nswm1lgth", &self.nswm1lgth())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mpcwmansr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Mpcwmansr {{ nswm1strt: {=u16:?}, nswm1lgth: {=u16:?} }}",
                self.nswm1strt(),
                self.nswm1lgth()
            )
        }
    }
    #[doc = "TZSC external memory non-secure watermark register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Mpcwmbnsr(pub u32);
    impl Mpcwmbnsr {
        #[doc = "Offset of the second non-secure area, in multiples of 128 Kbytes."]
        #[must_use]
        #[inline(always)]
        pub const fn nswm2strt(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Offset of the second non-secure area, in multiples of 128 Kbytes."]
        #[inline(always)]
        pub const fn set_nswm2strt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Length of the second non-secure area, in multiples of 128 Kbytes."]
        #[must_use]
        #[inline(always)]
        pub const fn nswm2lgth(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x0fff;
            val as u16
        }
        #[doc = "Length of the second non-secure area, in multiples of 128 Kbytes."]
        #[inline(always)]
        pub const fn set_nswm2lgth(&mut self, val: u16) {
            self.0 = (self.0 & !(0x0fff << 16usize)) | (((val as u32) & 0x0fff) << 16usize);
        }
    }
    impl Default for Mpcwmbnsr {
        #[inline(always)]
        fn default() -> Mpcwmbnsr {
            Mpcwmbnsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Mpcwmbnsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Mpcwmbnsr")
                .field("nswm2strt", &self.nswm2strt())
                .field("nswm2lgth", &self.nswm2lgth())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Mpcwmbnsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Mpcwmbnsr {{ nswm2strt: {=u16:?}, nswm2lgth: {=u16:?} }}",
                self.nswm2strt(),
                self.nswm2lgth()
            )
        }
    }
    #[doc = "TZSC privilege configuration register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Privcfgr1(pub u32);
    impl Privcfgr1 {
        #[doc = "Privileged access mode for TIM2."]
        #[must_use]
        #[inline(always)]
        pub const fn tim2priv(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM2."]
        #[inline(always)]
        pub const fn set_tim2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Privileged access mode for TIM3."]
        #[must_use]
        #[inline(always)]
        pub const fn tim3priv(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM3."]
        #[inline(always)]
        pub const fn set_tim3priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Privileged access mode for TIM4."]
        #[must_use]
        #[inline(always)]
        pub const fn tim4priv(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM4."]
        #[inline(always)]
        pub const fn set_tim4priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Privileged access mode for TIM5."]
        #[must_use]
        #[inline(always)]
        pub const fn tim5priv(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM5."]
        #[inline(always)]
        pub const fn set_tim5priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Privileged access mode for TIM6."]
        #[must_use]
        #[inline(always)]
        pub const fn tim6priv(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM6."]
        #[inline(always)]
        pub const fn set_tim6priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Privileged access mode for TIM7."]
        #[must_use]
        #[inline(always)]
        pub const fn tim7priv(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM7."]
        #[inline(always)]
        pub const fn set_tim7priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Privileged access mode for WWDG."]
        #[must_use]
        #[inline(always)]
        pub const fn wwdgpriv(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for WWDG."]
        #[inline(always)]
        pub const fn set_wwdgpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Privileged access mode for IWDG."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdgpriv(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for IWDG."]
        #[inline(always)]
        pub const fn set_iwdgpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Privileged access mode for SPI2."]
        #[must_use]
        #[inline(always)]
        pub const fn spi2priv(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SPI2."]
        #[inline(always)]
        pub const fn set_spi2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Privileged access mode for SPI3."]
        #[must_use]
        #[inline(always)]
        pub const fn spi3priv(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SPI3."]
        #[inline(always)]
        pub const fn set_spi3priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Privileged access mode for USART2."]
        #[must_use]
        #[inline(always)]
        pub const fn usart2priv(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USART2."]
        #[inline(always)]
        pub const fn set_usart2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Privileged access mode for USART3."]
        #[must_use]
        #[inline(always)]
        pub const fn usart3priv(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USART3."]
        #[inline(always)]
        pub const fn set_usart3priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Privileged access mode for UART4."]
        #[must_use]
        #[inline(always)]
        pub const fn uart4priv(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for UART4."]
        #[inline(always)]
        pub const fn set_uart4priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Privileged access mode for UART5."]
        #[must_use]
        #[inline(always)]
        pub const fn uart5priv(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for UART5."]
        #[inline(always)]
        pub const fn set_uart5priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Privileged access mode for I2C1."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1priv(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I2C1."]
        #[inline(always)]
        pub const fn set_i2c1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Privileged access mode for I2C2."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c2priv(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I2C2."]
        #[inline(always)]
        pub const fn set_i2c2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Privileged access mode for I2C3."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c3priv(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I2C3."]
        #[inline(always)]
        pub const fn set_i2c3priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Privileged access mode for CRS."]
        #[must_use]
        #[inline(always)]
        pub const fn crspriv(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for CRS."]
        #[inline(always)]
        pub const fn set_crspriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Privileged access mode for DAC1."]
        #[must_use]
        #[inline(always)]
        pub const fn dac1priv(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for DAC1."]
        #[inline(always)]
        pub const fn set_dac1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Privileged access mode for OPAMP."]
        #[must_use]
        #[inline(always)]
        pub const fn opamppriv(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for OPAMP."]
        #[inline(always)]
        pub const fn set_opamppriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Privileged access mode for LPTIM1."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim1priv(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for LPTIM1."]
        #[inline(always)]
        pub const fn set_lptim1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Privileged access mode for LPUART1."]
        #[must_use]
        #[inline(always)]
        pub const fn lpuart1priv(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for LPUART1."]
        #[inline(always)]
        pub const fn set_lpuart1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Privileged access mode for I2C4."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c4priv(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for I2C4."]
        #[inline(always)]
        pub const fn set_i2c4priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Privileged access mode for LPTIM2."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim2priv(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for LPTIM2."]
        #[inline(always)]
        pub const fn set_lptim2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Privileged access mode for LPTIM3."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim3priv(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for LPTIM3."]
        #[inline(always)]
        pub const fn set_lptim3priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Privileged access mode for FDCAN1."]
        #[must_use]
        #[inline(always)]
        pub const fn fdcan1priv(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for FDCAN1."]
        #[inline(always)]
        pub const fn set_fdcan1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Privileged access mode for USB."]
        #[must_use]
        #[inline(always)]
        pub const fn usbpriv(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USB."]
        #[inline(always)]
        pub const fn set_usbpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Privileged access mode for UCPD1."]
        #[must_use]
        #[inline(always)]
        pub const fn ucpd1priv(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for UCPD1."]
        #[inline(always)]
        pub const fn set_ucpd1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Privileged access mode for VREFBUF."]
        #[must_use]
        #[inline(always)]
        pub const fn vrefbufpriv(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for VREFBUF."]
        #[inline(always)]
        pub const fn set_vrefbufpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Privileged access mode for COMP."]
        #[must_use]
        #[inline(always)]
        pub const fn comppriv(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for COMP."]
        #[inline(always)]
        pub const fn set_comppriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Privileged access mode for TIM1."]
        #[must_use]
        #[inline(always)]
        pub const fn tim1priv(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM1."]
        #[inline(always)]
        pub const fn set_tim1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Privileged access mode for SPI1."]
        #[must_use]
        #[inline(always)]
        pub const fn spi1priv(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SPI1."]
        #[inline(always)]
        pub const fn set_spi1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Privcfgr1 {
        #[inline(always)]
        fn default() -> Privcfgr1 {
            Privcfgr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Privcfgr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Privcfgr1")
                .field("tim2priv", &self.tim2priv())
                .field("tim3priv", &self.tim3priv())
                .field("tim4priv", &self.tim4priv())
                .field("tim5priv", &self.tim5priv())
                .field("tim6priv", &self.tim6priv())
                .field("tim7priv", &self.tim7priv())
                .field("wwdgpriv", &self.wwdgpriv())
                .field("iwdgpriv", &self.iwdgpriv())
                .field("spi2priv", &self.spi2priv())
                .field("spi3priv", &self.spi3priv())
                .field("usart2priv", &self.usart2priv())
                .field("usart3priv", &self.usart3priv())
                .field("uart4priv", &self.uart4priv())
                .field("uart5priv", &self.uart5priv())
                .field("i2c1priv", &self.i2c1priv())
                .field("i2c2priv", &self.i2c2priv())
                .field("i2c3priv", &self.i2c3priv())
                .field("crspriv", &self.crspriv())
                .field("dac1priv", &self.dac1priv())
                .field("opamppriv", &self.opamppriv())
                .field("lptim1priv", &self.lptim1priv())
                .field("lpuart1priv", &self.lpuart1priv())
                .field("i2c4priv", &self.i2c4priv())
                .field("lptim2priv", &self.lptim2priv())
                .field("lptim3priv", &self.lptim3priv())
                .field("fdcan1priv", &self.fdcan1priv())
                .field("usbpriv", &self.usbpriv())
                .field("ucpd1priv", &self.ucpd1priv())
                .field("vrefbufpriv", &self.vrefbufpriv())
                .field("comppriv", &self.comppriv())
                .field("tim1priv", &self.tim1priv())
                .field("spi1priv", &self.spi1priv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr1 {{ tim2priv: {=bool:?}, tim3priv: {=bool:?}, tim4priv: {=bool:?}, tim5priv: {=bool:?}, tim6priv: {=bool:?}, tim7priv: {=bool:?}, wwdgpriv: {=bool:?}, iwdgpriv: {=bool:?}, spi2priv: {=bool:?}, spi3priv: {=bool:?}, usart2priv: {=bool:?}, usart3priv: {=bool:?}, uart4priv: {=bool:?}, uart5priv: {=bool:?}, i2c1priv: {=bool:?}, i2c2priv: {=bool:?}, i2c3priv: {=bool:?}, crspriv: {=bool:?}, dac1priv: {=bool:?}, opamppriv: {=bool:?}, lptim1priv: {=bool:?}, lpuart1priv: {=bool:?}, i2c4priv: {=bool:?}, lptim2priv: {=bool:?}, lptim3priv: {=bool:?}, fdcan1priv: {=bool:?}, usbpriv: {=bool:?}, ucpd1priv: {=bool:?}, vrefbufpriv: {=bool:?}, comppriv: {=bool:?}, tim1priv: {=bool:?}, spi1priv: {=bool:?} }}",
                self.tim2priv(),
                self.tim3priv(),
                self.tim4priv(),
                self.tim5priv(),
                self.tim6priv(),
                self.tim7priv(),
                self.wwdgpriv(),
                self.iwdgpriv(),
                self.spi2priv(),
                self.spi3priv(),
                self.usart2priv(),
                self.usart3priv(),
                self.uart4priv(),
                self.uart5priv(),
                self.i2c1priv(),
                self.i2c2priv(),
                self.i2c3priv(),
                self.crspriv(),
                self.dac1priv(),
                self.opamppriv(),
                self.lptim1priv(),
                self.lpuart1priv(),
                self.i2c4priv(),
                self.lptim2priv(),
                self.lptim3priv(),
                self.fdcan1priv(),
                self.usbpriv(),
                self.ucpd1priv(),
                self.vrefbufpriv(),
                self.comppriv(),
                self.tim1priv(),
                self.spi1priv()
            )
        }
    }
    #[doc = "TZSC privilege configuration register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Privcfgr2(pub u32);
    impl Privcfgr2 {
        #[doc = "Privileged access mode for TIM8."]
        #[must_use]
        #[inline(always)]
        pub const fn tim8priv(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM8."]
        #[inline(always)]
        pub const fn set_tim8priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Privileged access mode for USART1."]
        #[must_use]
        #[inline(always)]
        pub const fn usart1priv(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for USART1."]
        #[inline(always)]
        pub const fn set_usart1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Privileged access mode for TIM15."]
        #[must_use]
        #[inline(always)]
        pub const fn tim15priv(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM15."]
        #[inline(always)]
        pub const fn set_tim15priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Privileged access mode for TIM16."]
        #[must_use]
        #[inline(always)]
        pub const fn tim16priv(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM16."]
        #[inline(always)]
        pub const fn set_tim16priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Privileged access mode for TIM17."]
        #[must_use]
        #[inline(always)]
        pub const fn tim17priv(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TIM17."]
        #[inline(always)]
        pub const fn set_tim17priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Privileged access mode for SAI1."]
        #[must_use]
        #[inline(always)]
        pub const fn sai1priv(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SAI1."]
        #[inline(always)]
        pub const fn set_sai1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Privileged access mode for SAI2."]
        #[must_use]
        #[inline(always)]
        pub const fn sai2priv(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SAI2."]
        #[inline(always)]
        pub const fn set_sai2priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Privileged access mode for DFSDM1."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm1priv(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for DFSDM1."]
        #[inline(always)]
        pub const fn set_dfsdm1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Privileged access mode for CRC."]
        #[must_use]
        #[inline(always)]
        pub const fn crcpriv(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for CRC."]
        #[inline(always)]
        pub const fn set_crcpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Privileged access mode for TSC."]
        #[must_use]
        #[inline(always)]
        pub const fn tscpriv(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for TSC."]
        #[inline(always)]
        pub const fn set_tscpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Privileged access mode for ICACHE registers."]
        #[must_use]
        #[inline(always)]
        pub const fn icachepriv(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for ICACHE registers."]
        #[inline(always)]
        pub const fn set_icachepriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Privileged access mode for ADC."]
        #[must_use]
        #[inline(always)]
        pub const fn adc12priv(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for ADC."]
        #[inline(always)]
        pub const fn set_adc12priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Privileged access mode for AES."]
        #[must_use]
        #[inline(always)]
        pub const fn aespriv(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for AES."]
        #[inline(always)]
        pub const fn set_aespriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Privileged access mode for HASH."]
        #[must_use]
        #[inline(always)]
        pub const fn hashpriv(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for HASH."]
        #[inline(always)]
        pub const fn set_hashpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Privileged access mode for RNG."]
        #[must_use]
        #[inline(always)]
        pub const fn rngpriv(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for RNG."]
        #[inline(always)]
        pub const fn set_rngpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Privileged access mode for PKA."]
        #[must_use]
        #[inline(always)]
        pub const fn pkapriv(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for PKA."]
        #[inline(always)]
        pub const fn set_pkapriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Privileged access mode for SDMMC1."]
        #[must_use]
        #[inline(always)]
        pub const fn sdmmc1priv(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for SDMMC1."]
        #[inline(always)]
        pub const fn set_sdmmc1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Privileged access mode for FMC registers."]
        #[must_use]
        #[inline(always)]
        pub const fn fmcpriv(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for FMC registers."]
        #[inline(always)]
        pub const fn set_fmcpriv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Privileged access mode for OCTOSPI1 registers."]
        #[must_use]
        #[inline(always)]
        pub const fn octospi1priv(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Privileged access mode for OCTOSPI1 registers."]
        #[inline(always)]
        pub const fn set_octospi1priv(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for Privcfgr2 {
        #[inline(always)]
        fn default() -> Privcfgr2 {
            Privcfgr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Privcfgr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Privcfgr2")
                .field("tim8priv", &self.tim8priv())
                .field("usart1priv", &self.usart1priv())
                .field("tim15priv", &self.tim15priv())
                .field("tim16priv", &self.tim16priv())
                .field("tim17priv", &self.tim17priv())
                .field("sai1priv", &self.sai1priv())
                .field("sai2priv", &self.sai2priv())
                .field("dfsdm1priv", &self.dfsdm1priv())
                .field("crcpriv", &self.crcpriv())
                .field("tscpriv", &self.tscpriv())
                .field("icachepriv", &self.icachepriv())
                .field("adc12priv", &self.adc12priv())
                .field("aespriv", &self.aespriv())
                .field("hashpriv", &self.hashpriv())
                .field("rngpriv", &self.rngpriv())
                .field("pkapriv", &self.pkapriv())
                .field("sdmmc1priv", &self.sdmmc1priv())
                .field("fmcpriv", &self.fmcpriv())
                .field("octospi1priv", &self.octospi1priv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr2 {{ tim8priv: {=bool:?}, usart1priv: {=bool:?}, tim15priv: {=bool:?}, tim16priv: {=bool:?}, tim17priv: {=bool:?}, sai1priv: {=bool:?}, sai2priv: {=bool:?}, dfsdm1priv: {=bool:?}, crcpriv: {=bool:?}, tscpriv: {=bool:?}, icachepriv: {=bool:?}, adc12priv: {=bool:?}, aespriv: {=bool:?}, hashpriv: {=bool:?}, rngpriv: {=bool:?}, pkapriv: {=bool:?}, sdmmc1priv: {=bool:?}, fmcpriv: {=bool:?}, octospi1priv: {=bool:?} }}",
                self.tim8priv(),
                self.usart1priv(),
                self.tim15priv(),
                self.tim16priv(),
                self.tim17priv(),
                self.sai1priv(),
                self.sai2priv(),
                self.dfsdm1priv(),
                self.crcpriv(),
                self.tscpriv(),
                self.icachepriv(),
                self.adc12priv(),
                self.aespriv(),
                self.hashpriv(),
                self.rngpriv(),
                self.pkapriv(),
                self.sdmmc1priv(),
                self.fmcpriv(),
                self.octospi1priv()
            )
        }
    }
    #[doc = "MPCBB security configuration for super-block register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Seccfgr(pub u32);
    impl Seccfgr {
        #[doc = "Security configuration for block n of the super-block."]
        #[must_use]
        #[inline(always)]
        pub const fn sec(&self, n: usize) -> bool {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Security configuration for block n of the super-block."]
        #[inline(always)]
        pub const fn set_sec(&mut self, n: usize, val: bool) {
            assert!(n < 32usize);
            let offs = 0usize + n * 1usize;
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
                .field("sec[8]", &self.sec(8usize))
                .field("sec[9]", &self.sec(9usize))
                .field("sec[10]", &self.sec(10usize))
                .field("sec[11]", &self.sec(11usize))
                .field("sec[12]", &self.sec(12usize))
                .field("sec[13]", &self.sec(13usize))
                .field("sec[14]", &self.sec(14usize))
                .field("sec[15]", &self.sec(15usize))
                .field("sec[16]", &self.sec(16usize))
                .field("sec[17]", &self.sec(17usize))
                .field("sec[18]", &self.sec(18usize))
                .field("sec[19]", &self.sec(19usize))
                .field("sec[20]", &self.sec(20usize))
                .field("sec[21]", &self.sec(21usize))
                .field("sec[22]", &self.sec(22usize))
                .field("sec[23]", &self.sec(23usize))
                .field("sec[24]", &self.sec(24usize))
                .field("sec[25]", &self.sec(25usize))
                .field("sec[26]", &self.sec(26usize))
                .field("sec[27]", &self.sec(27usize))
                .field("sec[28]", &self.sec(28usize))
                .field("sec[29]", &self.sec(29usize))
                .field("sec[30]", &self.sec(30usize))
                .field("sec[31]", &self.sec(31usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seccfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seccfgr {{ sec[0]: {=bool:?}, sec[1]: {=bool:?}, sec[2]: {=bool:?}, sec[3]: {=bool:?}, sec[4]: {=bool:?}, sec[5]: {=bool:?}, sec[6]: {=bool:?}, sec[7]: {=bool:?}, sec[8]: {=bool:?}, sec[9]: {=bool:?}, sec[10]: {=bool:?}, sec[11]: {=bool:?}, sec[12]: {=bool:?}, sec[13]: {=bool:?}, sec[14]: {=bool:?}, sec[15]: {=bool:?}, sec[16]: {=bool:?}, sec[17]: {=bool:?}, sec[18]: {=bool:?}, sec[19]: {=bool:?}, sec[20]: {=bool:?}, sec[21]: {=bool:?}, sec[22]: {=bool:?}, sec[23]: {=bool:?}, sec[24]: {=bool:?}, sec[25]: {=bool:?}, sec[26]: {=bool:?}, sec[27]: {=bool:?}, sec[28]: {=bool:?}, sec[29]: {=bool:?}, sec[30]: {=bool:?}, sec[31]: {=bool:?} }}",
                self.sec(0usize),
                self.sec(1usize),
                self.sec(2usize),
                self.sec(3usize),
                self.sec(4usize),
                self.sec(5usize),
                self.sec(6usize),
                self.sec(7usize),
                self.sec(8usize),
                self.sec(9usize),
                self.sec(10usize),
                self.sec(11usize),
                self.sec(12usize),
                self.sec(13usize),
                self.sec(14usize),
                self.sec(15usize),
                self.sec(16usize),
                self.sec(17usize),
                self.sec(18usize),
                self.sec(19usize),
                self.sec(20usize),
                self.sec(21usize),
                self.sec(22usize),
                self.sec(23usize),
                self.sec(24usize),
                self.sec(25usize),
                self.sec(26usize),
                self.sec(27usize),
                self.sec(28usize),
                self.sec(29usize),
                self.sec(30usize),
                self.sec(31usize)
            )
        }
    }
    #[doc = "TZSC secure configuration register 1."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Seccfgr1(pub u32);
    impl Seccfgr1 {
        #[doc = "Secure access mode for TIM2."]
        #[must_use]
        #[inline(always)]
        pub const fn tim2sec(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM2."]
        #[inline(always)]
        pub const fn set_tim2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Secure access mode for TIM3."]
        #[must_use]
        #[inline(always)]
        pub const fn tim3sec(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM3."]
        #[inline(always)]
        pub const fn set_tim3sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Secure access mode for TIM4."]
        #[must_use]
        #[inline(always)]
        pub const fn tim4sec(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM4."]
        #[inline(always)]
        pub const fn set_tim4sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Secure access mode for TIM5."]
        #[must_use]
        #[inline(always)]
        pub const fn tim5sec(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM5."]
        #[inline(always)]
        pub const fn set_tim5sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Secure access mode for TIM6."]
        #[must_use]
        #[inline(always)]
        pub const fn tim6sec(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM6."]
        #[inline(always)]
        pub const fn set_tim6sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Secure access mode for TIM7."]
        #[must_use]
        #[inline(always)]
        pub const fn tim7sec(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM7."]
        #[inline(always)]
        pub const fn set_tim7sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Secure access mode for WWDG."]
        #[must_use]
        #[inline(always)]
        pub const fn wwdgsec(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for WWDG."]
        #[inline(always)]
        pub const fn set_wwdgsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Secure access mode for IWDG."]
        #[must_use]
        #[inline(always)]
        pub const fn iwdgsec(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for IWDG."]
        #[inline(always)]
        pub const fn set_iwdgsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Secure access mode for SPI2."]
        #[must_use]
        #[inline(always)]
        pub const fn spi2sec(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SPI2."]
        #[inline(always)]
        pub const fn set_spi2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Secure access mode for SPI3."]
        #[must_use]
        #[inline(always)]
        pub const fn spi3sec(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SPI3."]
        #[inline(always)]
        pub const fn set_spi3sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Secure access mode for USART2."]
        #[must_use]
        #[inline(always)]
        pub const fn usart2sec(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for USART2."]
        #[inline(always)]
        pub const fn set_usart2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Secure access mode for USART3."]
        #[must_use]
        #[inline(always)]
        pub const fn usart3sec(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for USART3."]
        #[inline(always)]
        pub const fn set_usart3sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Secure access mode for UART4."]
        #[must_use]
        #[inline(always)]
        pub const fn uart4sec(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for UART4."]
        #[inline(always)]
        pub const fn set_uart4sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Secure access mode for UART5."]
        #[must_use]
        #[inline(always)]
        pub const fn uart5sec(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for UART5."]
        #[inline(always)]
        pub const fn set_uart5sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Secure access mode for I2C1."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c1sec(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I2C1."]
        #[inline(always)]
        pub const fn set_i2c1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Secure access mode for I2C2."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c2sec(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I2C2."]
        #[inline(always)]
        pub const fn set_i2c2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Secure access mode for I2C3."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c3sec(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I2C3."]
        #[inline(always)]
        pub const fn set_i2c3sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Secure access mode for CRS."]
        #[must_use]
        #[inline(always)]
        pub const fn crssec(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for CRS."]
        #[inline(always)]
        pub const fn set_crssec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Secure access mode for DAC1."]
        #[must_use]
        #[inline(always)]
        pub const fn dac1sec(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for DAC1."]
        #[inline(always)]
        pub const fn set_dac1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Secure access mode for OPAMP."]
        #[must_use]
        #[inline(always)]
        pub const fn opampsec(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for OPAMP."]
        #[inline(always)]
        pub const fn set_opampsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Secure access mode for LPTIM1."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim1sec(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for LPTIM1."]
        #[inline(always)]
        pub const fn set_lptim1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Secure access mode for LPUART1."]
        #[must_use]
        #[inline(always)]
        pub const fn lpuart1sec(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for LPUART1."]
        #[inline(always)]
        pub const fn set_lpuart1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Secure access mode for I2C4."]
        #[must_use]
        #[inline(always)]
        pub const fn i2c4sec(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for I2C4."]
        #[inline(always)]
        pub const fn set_i2c4sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Secure access mode for LPTIM2."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim2sec(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for LPTIM2."]
        #[inline(always)]
        pub const fn set_lptim2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Secure access mode for LPTIM3."]
        #[must_use]
        #[inline(always)]
        pub const fn lptim3sec(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for LPTIM3."]
        #[inline(always)]
        pub const fn set_lptim3sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Secure access mode for FDCAN1."]
        #[must_use]
        #[inline(always)]
        pub const fn fdcan1sec(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for FDCAN1."]
        #[inline(always)]
        pub const fn set_fdcan1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Secure access mode for USB."]
        #[must_use]
        #[inline(always)]
        pub const fn usbsec(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for USB."]
        #[inline(always)]
        pub const fn set_usbsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Secure access mode for UCPD1."]
        #[must_use]
        #[inline(always)]
        pub const fn ucpd1sec(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for UCPD1."]
        #[inline(always)]
        pub const fn set_ucpd1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Secure access mode for VREFBUF."]
        #[must_use]
        #[inline(always)]
        pub const fn vrefbufsec(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for VREFBUF."]
        #[inline(always)]
        pub const fn set_vrefbufsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Secure access mode for COMP."]
        #[must_use]
        #[inline(always)]
        pub const fn compsec(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for COMP."]
        #[inline(always)]
        pub const fn set_compsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Secure access mode for TIM1."]
        #[must_use]
        #[inline(always)]
        pub const fn tim1sec(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM1."]
        #[inline(always)]
        pub const fn set_tim1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Secure access mode for SPI1."]
        #[must_use]
        #[inline(always)]
        pub const fn spi1sec(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SPI1."]
        #[inline(always)]
        pub const fn set_spi1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Seccfgr1 {
        #[inline(always)]
        fn default() -> Seccfgr1 {
            Seccfgr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Seccfgr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Seccfgr1")
                .field("tim2sec", &self.tim2sec())
                .field("tim3sec", &self.tim3sec())
                .field("tim4sec", &self.tim4sec())
                .field("tim5sec", &self.tim5sec())
                .field("tim6sec", &self.tim6sec())
                .field("tim7sec", &self.tim7sec())
                .field("wwdgsec", &self.wwdgsec())
                .field("iwdgsec", &self.iwdgsec())
                .field("spi2sec", &self.spi2sec())
                .field("spi3sec", &self.spi3sec())
                .field("usart2sec", &self.usart2sec())
                .field("usart3sec", &self.usart3sec())
                .field("uart4sec", &self.uart4sec())
                .field("uart5sec", &self.uart5sec())
                .field("i2c1sec", &self.i2c1sec())
                .field("i2c2sec", &self.i2c2sec())
                .field("i2c3sec", &self.i2c3sec())
                .field("crssec", &self.crssec())
                .field("dac1sec", &self.dac1sec())
                .field("opampsec", &self.opampsec())
                .field("lptim1sec", &self.lptim1sec())
                .field("lpuart1sec", &self.lpuart1sec())
                .field("i2c4sec", &self.i2c4sec())
                .field("lptim2sec", &self.lptim2sec())
                .field("lptim3sec", &self.lptim3sec())
                .field("fdcan1sec", &self.fdcan1sec())
                .field("usbsec", &self.usbsec())
                .field("ucpd1sec", &self.ucpd1sec())
                .field("vrefbufsec", &self.vrefbufsec())
                .field("compsec", &self.compsec())
                .field("tim1sec", &self.tim1sec())
                .field("spi1sec", &self.spi1sec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seccfgr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seccfgr1 {{ tim2sec: {=bool:?}, tim3sec: {=bool:?}, tim4sec: {=bool:?}, tim5sec: {=bool:?}, tim6sec: {=bool:?}, tim7sec: {=bool:?}, wwdgsec: {=bool:?}, iwdgsec: {=bool:?}, spi2sec: {=bool:?}, spi3sec: {=bool:?}, usart2sec: {=bool:?}, usart3sec: {=bool:?}, uart4sec: {=bool:?}, uart5sec: {=bool:?}, i2c1sec: {=bool:?}, i2c2sec: {=bool:?}, i2c3sec: {=bool:?}, crssec: {=bool:?}, dac1sec: {=bool:?}, opampsec: {=bool:?}, lptim1sec: {=bool:?}, lpuart1sec: {=bool:?}, i2c4sec: {=bool:?}, lptim2sec: {=bool:?}, lptim3sec: {=bool:?}, fdcan1sec: {=bool:?}, usbsec: {=bool:?}, ucpd1sec: {=bool:?}, vrefbufsec: {=bool:?}, compsec: {=bool:?}, tim1sec: {=bool:?}, spi1sec: {=bool:?} }}",
                self.tim2sec(),
                self.tim3sec(),
                self.tim4sec(),
                self.tim5sec(),
                self.tim6sec(),
                self.tim7sec(),
                self.wwdgsec(),
                self.iwdgsec(),
                self.spi2sec(),
                self.spi3sec(),
                self.usart2sec(),
                self.usart3sec(),
                self.uart4sec(),
                self.uart5sec(),
                self.i2c1sec(),
                self.i2c2sec(),
                self.i2c3sec(),
                self.crssec(),
                self.dac1sec(),
                self.opampsec(),
                self.lptim1sec(),
                self.lpuart1sec(),
                self.i2c4sec(),
                self.lptim2sec(),
                self.lptim3sec(),
                self.fdcan1sec(),
                self.usbsec(),
                self.ucpd1sec(),
                self.vrefbufsec(),
                self.compsec(),
                self.tim1sec(),
                self.spi1sec()
            )
        }
    }
    #[doc = "TZSC secure configuration register 2."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Seccfgr2(pub u32);
    impl Seccfgr2 {
        #[doc = "Secure access mode for TIM8."]
        #[must_use]
        #[inline(always)]
        pub const fn tim8sec(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM8."]
        #[inline(always)]
        pub const fn set_tim8sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Secure access mode for USART1."]
        #[must_use]
        #[inline(always)]
        pub const fn usart1sec(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for USART1."]
        #[inline(always)]
        pub const fn set_usart1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Secure access mode for TIM15."]
        #[must_use]
        #[inline(always)]
        pub const fn tim15sec(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM15."]
        #[inline(always)]
        pub const fn set_tim15sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Secure access mode for TIM16."]
        #[must_use]
        #[inline(always)]
        pub const fn tim16sec(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM16."]
        #[inline(always)]
        pub const fn set_tim16sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Secure access mode for TIM17."]
        #[must_use]
        #[inline(always)]
        pub const fn tim17sec(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TIM17."]
        #[inline(always)]
        pub const fn set_tim17sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Secure access mode for SAI1."]
        #[must_use]
        #[inline(always)]
        pub const fn sai1sec(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SAI1."]
        #[inline(always)]
        pub const fn set_sai1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Secure access mode for SAI2."]
        #[must_use]
        #[inline(always)]
        pub const fn sai2sec(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SAI2."]
        #[inline(always)]
        pub const fn set_sai2sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Secure access mode for DFSDM1."]
        #[must_use]
        #[inline(always)]
        pub const fn dfsdm1sec(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for DFSDM1."]
        #[inline(always)]
        pub const fn set_dfsdm1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Secure access mode for CRC."]
        #[must_use]
        #[inline(always)]
        pub const fn crcsec(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for CRC."]
        #[inline(always)]
        pub const fn set_crcsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Secure access mode for TSC."]
        #[must_use]
        #[inline(always)]
        pub const fn tscsec(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for TSC."]
        #[inline(always)]
        pub const fn set_tscsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Secure access mode for ICACHE registers."]
        #[must_use]
        #[inline(always)]
        pub const fn icachesec(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for ICACHE registers."]
        #[inline(always)]
        pub const fn set_icachesec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Secure access mode for ADC."]
        #[must_use]
        #[inline(always)]
        pub const fn adc12sec(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for ADC."]
        #[inline(always)]
        pub const fn set_adc12sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Secure access mode for AES."]
        #[must_use]
        #[inline(always)]
        pub const fn aessec(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for AES."]
        #[inline(always)]
        pub const fn set_aessec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Secure access mode for HASH."]
        #[must_use]
        #[inline(always)]
        pub const fn hashsec(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for HASH."]
        #[inline(always)]
        pub const fn set_hashsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Secure access mode for RNG."]
        #[must_use]
        #[inline(always)]
        pub const fn rngsec(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for RNG."]
        #[inline(always)]
        pub const fn set_rngsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Secure access mode for PKA."]
        #[must_use]
        #[inline(always)]
        pub const fn pkasec(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for PKA."]
        #[inline(always)]
        pub const fn set_pkasec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Secure access mode for SDMMC1."]
        #[must_use]
        #[inline(always)]
        pub const fn sdmmc1sec(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for SDMMC1."]
        #[inline(always)]
        pub const fn set_sdmmc1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Secure access mode for FMC registers."]
        #[must_use]
        #[inline(always)]
        pub const fn fmcsec(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for FMC registers."]
        #[inline(always)]
        pub const fn set_fmcsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Secure access mode for OCTOSPI1 registers."]
        #[must_use]
        #[inline(always)]
        pub const fn octospi1sec(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Secure access mode for OCTOSPI1 registers."]
        #[inline(always)]
        pub const fn set_octospi1sec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for Seccfgr2 {
        #[inline(always)]
        fn default() -> Seccfgr2 {
            Seccfgr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Seccfgr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Seccfgr2")
                .field("tim8sec", &self.tim8sec())
                .field("usart1sec", &self.usart1sec())
                .field("tim15sec", &self.tim15sec())
                .field("tim16sec", &self.tim16sec())
                .field("tim17sec", &self.tim17sec())
                .field("sai1sec", &self.sai1sec())
                .field("sai2sec", &self.sai2sec())
                .field("dfsdm1sec", &self.dfsdm1sec())
                .field("crcsec", &self.crcsec())
                .field("tscsec", &self.tscsec())
                .field("icachesec", &self.icachesec())
                .field("adc12sec", &self.adc12sec())
                .field("aessec", &self.aessec())
                .field("hashsec", &self.hashsec())
                .field("rngsec", &self.rngsec())
                .field("pkasec", &self.pkasec())
                .field("sdmmc1sec", &self.sdmmc1sec())
                .field("fmcsec", &self.fmcsec())
                .field("octospi1sec", &self.octospi1sec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seccfgr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seccfgr2 {{ tim8sec: {=bool:?}, usart1sec: {=bool:?}, tim15sec: {=bool:?}, tim16sec: {=bool:?}, tim17sec: {=bool:?}, sai1sec: {=bool:?}, sai2sec: {=bool:?}, dfsdm1sec: {=bool:?}, crcsec: {=bool:?}, tscsec: {=bool:?}, icachesec: {=bool:?}, adc12sec: {=bool:?}, aessec: {=bool:?}, hashsec: {=bool:?}, rngsec: {=bool:?}, pkasec: {=bool:?}, sdmmc1sec: {=bool:?}, fmcsec: {=bool:?}, octospi1sec: {=bool:?} }}",
                self.tim8sec(),
                self.usart1sec(),
                self.tim15sec(),
                self.tim16sec(),
                self.tim17sec(),
                self.sai1sec(),
                self.sai2sec(),
                self.dfsdm1sec(),
                self.crcsec(),
                self.tscsec(),
                self.icachesec(),
                self.adc12sec(),
                self.aessec(),
                self.hashsec(),
                self.rngsec(),
                self.pkasec(),
                self.sdmmc1sec(),
                self.fmcsec(),
                self.octospi1sec()
            )
        }
    }
    #[doc = "TZIC status register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "Illegal access flag, one bit per source."]
        #[must_use]
        #[inline(always)]
        pub const fn f(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Illegal access flag, one bit per source."]
        #[inline(always)]
        pub const fn set_f(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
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
            f.debug_struct("Sr").field("f", &self.f()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Sr {{ f: {=u32:?} }}", self.f())
        }
    }
}
