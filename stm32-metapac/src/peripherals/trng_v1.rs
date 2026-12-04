#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "True random number generator"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Trng {
    ptr: *mut u8,
}
unsafe impl Send for Trng {}
unsafe impl Sync for Trng {}
impl Trng {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Core control register"]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::Cr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Core status register"]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::Sr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "32-bit random value"]
    #[inline(always)]
    pub const fn val(self) -> crate::common::Reg<regs::Val, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "Oscillator control register"]
    #[inline(always)]
    pub const fn oscs_cr(self) -> crate::common::Reg<regs::OscsCr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "Post processing control register"]
    #[inline(always)]
    pub const fn postp_cr(self) -> crate::common::Reg<regs::PostpCr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x34usize) as _) }
    }
    #[doc = "Post processing status register"]
    #[inline(always)]
    pub const fn postp_sr(self) -> crate::common::Reg<regs::PostpSr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "AES 128-bit default key (index 0 = bits 31:0, index 3 = bits 127:96)"]
    #[inline(always)]
    pub const fn defkey(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 4usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize + n * 4usize) as _) }
    }
    #[doc = "Health test control register"]
    #[inline(always)]
    pub const fn health_cr(self) -> crate::common::Reg<regs::HealthCr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "Health tests control register for oscillator n (n = 1..3) of the triple-oscillator cells"]
    #[inline(always)]
    pub const fn health_osc_cr(self, n: usize) -> crate::common::Reg<regs::HealthOscCr, crate::common::RW> {
        assert!(n < 3usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x68usize + n * 4usize) as _) }
    }
    #[doc = "Health tests status register for oscillator n (n = 1..3) of the triple-oscillator cells"]
    #[inline(always)]
    pub const fn health_osc_sr(self, n: usize) -> crate::common::Reg<regs::HealthOscSr, crate::common::R> {
        assert!(n < 3usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x74usize + n * 4usize) as _) }
    }
    #[doc = "Interrupt control register"]
    #[inline(always)]
    pub const fn irq_cr(self) -> crate::common::Reg<regs::IrqCr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "Interrupt status register"]
    #[inline(always)]
    pub const fn irq_sr(self) -> crate::common::Reg<regs::IrqSr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
}
pub mod regs {
    #[doc = "Core control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cr(pub u32);
    impl Cr {
        #[doc = "Disable Bit DISABLE can be used for reading or setting the state of the TRNG core. The value read is always the one available at the rng core clock domain. When changing the value, the change is effective when the value read is the same as the one written."]
        #[must_use]
        #[inline(always)]
        pub const fn disable(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Disable Bit DISABLE can be used for reading or setting the state of the TRNG core. The value read is always the one available at the rng core clock domain. When changing the value, the change is effective when the value read is the same as the one written."]
        #[inline(always)]
        pub const fn set_disable(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Clear reveal clock error flags when writing a '1' without resetting the whole TRNG. When writing a 1, the value remains until it is seen by RNG core clock domain after resynchronization. Then it is automatically reset."]
        #[must_use]
        #[inline(always)]
        pub const fn clr_revclk_flag(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Clear reveal clock error flags when writing a '1' without resetting the whole TRNG. When writing a 1, the value remains until it is seen by RNG core clock domain after resynchronization. Then it is automatically reset."]
        #[inline(always)]
        pub const fn set_clr_revclk_flag(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Reset Health error flags when writing a '1' without resetting the whole TRNG. When writing a 1, the value remains until it is seen by RNG core clock domain after resynchronization. Then it is automatically reset."]
        #[must_use]
        #[inline(always)]
        pub const fn rst_health_flags(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Reset Health error flags when writing a '1' without resetting the whole TRNG. When writing a 1, the value remains until it is seen by RNG core clock domain after resynchronization. Then it is automatically reset."]
        #[inline(always)]
        pub const fn set_rst_health_flags(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Sampling Clock Enable Divider. CLKDIV\\[15:0\\]
control the sampling clock enable divider, dividing by a factor equal to CLKDIV\\[15:0\\]
+ 1, values being in the range of 1 to 65536."]
        #[must_use]
        #[inline(always)]
        pub const fn clkdiv(&self) -> u16 {
            let val = (self.0 >> 8usize) & 0xffff;
            val as u16
        }
        #[doc = "Sampling Clock Enable Divider. CLKDIV\\[15:0\\]
control the sampling clock enable divider, dividing by a factor equal to CLKDIV\\[15:0\\]
+ 1, values being in the range of 1 to 65536."]
        #[inline(always)]
        pub const fn set_clkdiv(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 8usize)) | (((val as u32) & 0xffff) << 8usize);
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
                .field("disable", &self.disable())
                .field("clr_revclk_flag", &self.clr_revclk_flag())
                .field("rst_health_flags", &self.rst_health_flags())
                .field("clkdiv", &self.clkdiv())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cr {{ disable: {=bool:?}, clr_revclk_flag: {=bool:?}, rst_health_flags: {=bool:?}, clkdiv: {=u16:?} }}",
                self.disable(),
                self.clr_revclk_flag(),
                self.rst_health_flags(),
                self.clkdiv()
            )
        }
    }
    #[doc = "Health test control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HealthCr(pub u32);
    impl HealthCr {
        #[doc = "Cutoff value of Repetition Test. The default value is set to 51. Caution: To be handled with care as any change can lead to misbehavior of TRNG."]
        #[must_use]
        #[inline(always)]
        pub const fn repet_cutoff(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Cutoff value of Repetition Test. The default value is set to 51. Caution: To be handled with care as any change can lead to misbehavior of TRNG."]
        #[inline(always)]
        pub const fn set_repet_cutoff(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Cutoff value of Adaptive Test. The default value is set to 699. Caution: To be handled with care as any change can lead to misbehavior of TRNG."]
        #[must_use]
        #[inline(always)]
        pub const fn adap_cutoff(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "Cutoff value of Adaptive Test. The default value is set to 699. Caution: To be handled with care as any change can lead to misbehavior of TRNG."]
        #[inline(always)]
        pub const fn set_adap_cutoff(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
        #[doc = "Number of iterations minus 1 of Adaptive test during initialization phase. Default value is set to 0 i.e. 1 iteration."]
        #[must_use]
        #[inline(always)]
        pub const fn iter_adap(&self) -> u8 {
            let val = (self.0 >> 28usize) & 0x03;
            val as u8
        }
        #[doc = "Number of iterations minus 1 of Adaptive test during initialization phase. Default value is set to 0 i.e. 1 iteration."]
        #[inline(always)]
        pub const fn set_iter_adap(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 28usize)) | (((val as u32) & 0x03) << 28usize);
        }
    }
    impl Default for HealthCr {
        #[inline(always)]
        fn default() -> HealthCr {
            HealthCr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HealthCr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HealthCr")
                .field("repet_cutoff", &self.repet_cutoff())
                .field("adap_cutoff", &self.adap_cutoff())
                .field("iter_adap", &self.iter_adap())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HealthCr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HealthCr {{ repet_cutoff: {=u8:?}, adap_cutoff: {=u16:?}, iter_adap: {=u8:?} }}",
                self.repet_cutoff(),
                self.adap_cutoff(),
                self.iter_adap()
            )
        }
    }
    #[doc = "Health tests control register for one oscillator of the triple-oscillator cells"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HealthOscCr(pub u32);
    impl HealthOscCr {
        #[doc = "Cutoff value of Repetition Test. The default value is set to 251. Caution: To be handled with care as any change can lead to misbehavior of TRNG."]
        #[must_use]
        #[inline(always)]
        pub const fn repet_cutoff(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Cutoff value of Repetition Test. The default value is set to 251. Caution: To be handled with care as any change can lead to misbehavior of TRNG."]
        #[inline(always)]
        pub const fn set_repet_cutoff(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Cutoff value of Adaptive Test. The default value is set to 995. Caution: To be handled with care as any change can lead to misbehavior of TRNG."]
        #[must_use]
        #[inline(always)]
        pub const fn adap_cutoff(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0x03ff;
            val as u16
        }
        #[doc = "Cutoff value of Adaptive Test. The default value is set to 995. Caution: To be handled with care as any change can lead to misbehavior of TRNG."]
        #[inline(always)]
        pub const fn set_adap_cutoff(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 16usize)) | (((val as u32) & 0x03ff) << 16usize);
        }
    }
    impl Default for HealthOscCr {
        #[inline(always)]
        fn default() -> HealthOscCr {
            HealthOscCr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HealthOscCr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HealthOscCr")
                .field("repet_cutoff", &self.repet_cutoff())
                .field("adap_cutoff", &self.adap_cutoff())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HealthOscCr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HealthOscCr {{ repet_cutoff: {=u8:?}, adap_cutoff: {=u16:?} }}",
                self.repet_cutoff(),
                self.adap_cutoff()
            )
        }
    }
    #[doc = "Health tests status register for one oscillator of the triple-oscillator cells"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct HealthOscSr(pub u32);
    impl HealthOscSr {
        #[doc = "Repetition error flag of this oscillator in triple-oscillator cell n (n = 1..3)"]
        #[must_use]
        #[inline(always)]
        pub const fn repet_error(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 0usize + n * 2usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Repetition error flag of this oscillator in triple-oscillator cell n (n = 1..3)"]
        #[inline(always)]
        pub const fn set_repet_error(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 0usize + n * 2usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
        #[doc = "Adaptive error flag of this oscillator in triple-oscillator cell n (n = 1..3)"]
        #[must_use]
        #[inline(always)]
        pub const fn adapt_error(&self, n: usize) -> bool {
            assert!(n < 3usize);
            let offs = 1usize + n * 2usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Adaptive error flag of this oscillator in triple-oscillator cell n (n = 1..3)"]
        #[inline(always)]
        pub const fn set_adapt_error(&mut self, n: usize, val: bool) {
            assert!(n < 3usize);
            let offs = 1usize + n * 2usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for HealthOscSr {
        #[inline(always)]
        fn default() -> HealthOscSr {
            HealthOscSr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for HealthOscSr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("HealthOscSr")
                .field("repet_error[0]", &self.repet_error(0usize))
                .field("repet_error[1]", &self.repet_error(1usize))
                .field("repet_error[2]", &self.repet_error(2usize))
                .field("adapt_error[0]", &self.adapt_error(0usize))
                .field("adapt_error[1]", &self.adapt_error(1usize))
                .field("adapt_error[2]", &self.adapt_error(2usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for HealthOscSr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "HealthOscSr {{ repet_error[0]: {=bool:?}, repet_error[1]: {=bool:?}, repet_error[2]: {=bool:?}, adapt_error[0]: {=bool:?}, adapt_error[1]: {=bool:?}, adapt_error[2]: {=bool:?} }}",
                self.repet_error(0usize),
                self.repet_error(1usize),
                self.repet_error(2usize),
                self.adapt_error(0usize),
                self.adapt_error(1usize),
                self.adapt_error(2usize)
            )
        }
    }
    #[doc = "Interrupt control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IrqCr(pub u32);
    impl IrqCr {
        #[doc = "Enable the interrupt when the output fifo is full of new random."]
        #[must_use]
        #[inline(always)]
        pub const fn en_ff_full_irq(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable the interrupt when the output fifo is full of new random."]
        #[inline(always)]
        pub const fn set_en_ff_full_irq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Enable the interrupt when an error is reported by the health tests."]
        #[must_use]
        #[inline(always)]
        pub const fn en_error_irq(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Enable the interrupt when an error is reported by the health tests."]
        #[inline(always)]
        pub const fn set_en_error_irq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for IrqCr {
        #[inline(always)]
        fn default() -> IrqCr {
            IrqCr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for IrqCr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("IrqCr")
                .field("en_ff_full_irq", &self.en_ff_full_irq())
                .field("en_error_irq", &self.en_error_irq())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for IrqCr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "IrqCr {{ en_ff_full_irq: {=bool:?}, en_error_irq: {=bool:?} }}",
                self.en_ff_full_irq(),
                self.en_error_irq()
            )
        }
    }
    #[doc = "Interrupt status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct IrqSr(pub u32);
    impl IrqSr {
        #[doc = "Set to 1 when the output fifo is full of new random. Flag is cleared by writing a 1."]
        #[must_use]
        #[inline(always)]
        pub const fn ff_full_irq(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Set to 1 when the output fifo is full of new random. Flag is cleared by writing a 1."]
        #[inline(always)]
        pub const fn set_ff_full_irq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Set to 1 when an error is reported by the health tests. Flag is cleared by writing a 1."]
        #[must_use]
        #[inline(always)]
        pub const fn error_irq(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Set to 1 when an error is reported by the health tests. Flag is cleared by writing a 1."]
        #[inline(always)]
        pub const fn set_error_irq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for IrqSr {
        #[inline(always)]
        fn default() -> IrqSr {
            IrqSr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for IrqSr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("IrqSr")
                .field("ff_full_irq", &self.ff_full_irq())
                .field("error_irq", &self.error_irq())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for IrqSr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "IrqSr {{ ff_full_irq: {=bool:?}, error_irq: {=bool:?} }}",
                self.ff_full_irq(),
                self.error_irq()
            )
        }
    }
    #[doc = "Oscillator control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct OscsCr(pub u32);
    impl OscsCr {
        #[doc = "Power down of individual oscillators in triple-oscillator block n (n = 1..3)"]
        #[must_use]
        #[inline(always)]
        pub const fn pwrd(&self, n: usize) -> u8 {
            assert!(n < 3usize);
            let offs = 1usize + n * 3usize;
            let val = (self.0 >> offs) & 0x07;
            val as u8
        }
        #[doc = "Power down of individual oscillators in triple-oscillator block n (n = 1..3)"]
        #[inline(always)]
        pub const fn set_pwrd(&mut self, n: usize, val: u8) {
            assert!(n < 3usize);
            let offs = 1usize + n * 3usize;
            self.0 = (self.0 & !(0x07 << offs)) | (((val as u32) & 0x07) << offs);
        }
        #[doc = "When set, selection of resynchronized output of oscillators."]
        #[must_use]
        #[inline(always)]
        pub const fn sync_oscs(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "When set, selection of resynchronized output of oscillators."]
        #[inline(always)]
        pub const fn set_sync_oscs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for OscsCr {
        #[inline(always)]
        fn default() -> OscsCr {
            OscsCr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for OscsCr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("OscsCr")
                .field("pwrd[0]", &self.pwrd(0usize))
                .field("pwrd[1]", &self.pwrd(1usize))
                .field("pwrd[2]", &self.pwrd(2usize))
                .field("sync_oscs", &self.sync_oscs())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for OscsCr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "OscsCr {{ pwrd[0]: {=u8:?}, pwrd[1]: {=u8:?}, pwrd[2]: {=u8:?}, sync_oscs: {=bool:?} }}",
                self.pwrd(0usize),
                self.pwrd(1usize),
                self.pwrd(2usize),
                self.sync_oscs()
            )
        }
    }
    #[doc = "Post processing control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PostpCr(pub u32);
    impl PostpCr {
        #[doc = "Reset AES post processing. When writing a 1, the AES post processing is reinitialized, resulting in a new key and new state generation before 128-bit random words generation. The '1' written is frozen until it is seen by RNG core clock domain after resynchronization. Then it is automatically reset. It also reruns analog source health tests."]
        #[must_use]
        #[inline(always)]
        pub const fn aes_reset(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Reset AES post processing. When writing a 1, the AES post processing is reinitialized, resulting in a new key and new state generation before 128-bit random words generation. The '1' written is frozen until it is seen by RNG core clock domain after resynchronization. Then it is automatically reset. It also reruns analog source health tests."]
        #[inline(always)]
        pub const fn set_aes_reset(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "NB_LOOP_AES is the number of 128-bit words got from the noise source that have to be processed by AES for generating a single 128-bit random word. By default, this value is set to 2 (128 bits generated before an AES processing). 0 value means 16 loops. A new AES processing is started only when the previous one is completed."]
        #[must_use]
        #[inline(always)]
        pub const fn nb_loop_aes(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "NB_LOOP_AES is the number of 128-bit words got from the noise source that have to be processed by AES for generating a single 128-bit random word. By default, this value is set to 2 (128 bits generated before an AES processing). 0 value means 16 loops. A new AES processing is started only when the previous one is completed."]
        #[inline(always)]
        pub const fn set_nb_loop_aes(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "Number of 128-bit random words generated before AES automatically resets. This number is in the range of 1 to 65535 words. Value 0x0000 means that AES is never reinitialized."]
        #[must_use]
        #[inline(always)]
        pub const fn nb_rnd_reinit(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Number of 128-bit random words generated before AES automatically resets. This number is in the range of 1 to 65535 words. Value 0x0000 means that AES is never reinitialized."]
        #[inline(always)]
        pub const fn set_nb_rnd_reinit(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for PostpCr {
        #[inline(always)]
        fn default() -> PostpCr {
            PostpCr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for PostpCr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("PostpCr")
                .field("aes_reset", &self.aes_reset())
                .field("nb_loop_aes", &self.nb_loop_aes())
                .field("nb_rnd_reinit", &self.nb_rnd_reinit())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for PostpCr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "PostpCr {{ aes_reset: {=bool:?}, nb_loop_aes: {=u8:?}, nb_rnd_reinit: {=u16:?} }}",
                self.aes_reset(),
                self.nb_loop_aes(),
                self.nb_rnd_reinit()
            )
        }
    }
    #[doc = "Post processing status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct PostpSr(pub u32);
    impl PostpSr {
        #[doc = "AES Post processing has been fully initialized (key and state) and is ready for generating 128-bit random words."]
        #[must_use]
        #[inline(always)]
        pub const fn aes_init(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "AES Post processing has been fully initialized (key and state) and is ready for generating 128-bit random words."]
        #[inline(always)]
        pub const fn set_aes_init(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AES random key has been generated and loaded in AES key register."]
        #[must_use]
        #[inline(always)]
        pub const fn aes_key_ld(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AES random key has been generated and loaded in AES key register."]
        #[inline(always)]
        pub const fn set_aes_key_ld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "AES core is busy, generating a random value."]
        #[must_use]
        #[inline(always)]
        pub const fn aes_busy(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "AES core is busy, generating a random value."]
        #[inline(always)]
        pub const fn set_aes_busy(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "AES-CMAC health test is completed."]
        #[must_use]
        #[inline(always)]
        pub const fn aes_health_done(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "AES-CMAC health test is completed."]
        #[inline(always)]
        pub const fn set_aes_health_done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Health test error on AES-CMAC sub-keys generation."]
        #[must_use]
        #[inline(always)]
        pub const fn aes_k12_error(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Health test error on AES-CMAC sub-keys generation."]
        #[inline(always)]
        pub const fn set_aes_k12_error(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Health test error on AES-CMAC output generation."]
        #[must_use]
        #[inline(always)]
        pub const fn aes_dout_error(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Health test error on AES-CMAC output generation."]
        #[inline(always)]
        pub const fn set_aes_dout_error(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
    }
    impl Default for PostpSr {
        #[inline(always)]
        fn default() -> PostpSr {
            PostpSr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for PostpSr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("PostpSr")
                .field("aes_init", &self.aes_init())
                .field("aes_key_ld", &self.aes_key_ld())
                .field("aes_busy", &self.aes_busy())
                .field("aes_health_done", &self.aes_health_done())
                .field("aes_k12_error", &self.aes_k12_error())
                .field("aes_dout_error", &self.aes_dout_error())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for PostpSr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "PostpSr {{ aes_init: {=bool:?}, aes_key_ld: {=bool:?}, aes_busy: {=bool:?}, aes_health_done: {=bool:?}, aes_k12_error: {=bool:?}, aes_dout_error: {=bool:?} }}",
                self.aes_init(),
                self.aes_key_ld(),
                self.aes_busy(),
                self.aes_health_done(),
                self.aes_k12_error(),
                self.aes_dout_error()
            )
        }
    }
    #[doc = "Core status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Sr(pub u32);
    impl Sr {
        #[doc = "TRNG is disabled."]
        #[must_use]
        #[inline(always)]
        pub const fn disabled(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "TRNG is disabled."]
        #[inline(always)]
        pub const fn set_disabled(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "All oscillators of the random source noise have been powered down. This can cause the rising of OEC3 flag."]
        #[must_use]
        #[inline(always)]
        pub const fn all_oscs_down(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "All oscillators of the random source noise have been powered down. This can cause the rising of OEC3 flag."]
        #[inline(always)]
        pub const fn set_all_oscs_down(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "The internal clock for the RNG core is not revealed."]
        #[must_use]
        #[inline(always)]
        pub const fn reveal_clk_err(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "The internal clock for the RNG core is not revealed."]
        #[inline(always)]
        pub const fn set_reveal_clk_err(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "The error refers to a fault in the bit sequence detected by the Entropy Monitor. Failed test is given by REPET_ERROR, and ADAPT_ERROR, OSCS_REPET_ERROR and OSCS_ADAPT_ERROR status flags."]
        #[must_use]
        #[inline(always)]
        pub const fn entropy_err(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "The error refers to a fault in the bit sequence detected by the Entropy Monitor. Failed test is given by REPET_ERROR, and ADAPT_ERROR, OSCS_REPET_ERROR and OSCS_ADAPT_ERROR status flags."]
        #[inline(always)]
        pub const fn set_entropy_err(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "TRNG Value ready At least one 32-bit random value is available in the data FIFO. Note that application must ensure that a random is available in internal FIFO before starting a read, otherwise a null value is returned."]
        #[must_use]
        #[inline(always)]
        pub const fn val_ready(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "TRNG Value ready At least one 32-bit random value is available in the data FIFO. Note that application must ensure that a random is available in internal FIFO before starting a read, otherwise a null value is returned."]
        #[inline(always)]
        pub const fn set_val_ready(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Indicates whether random data FIFO is full."]
        #[must_use]
        #[inline(always)]
        pub const fn fifo_full(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Indicates whether random data FIFO is full."]
        #[inline(always)]
        pub const fn set_fifo_full(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "First run of noise source health test is completed."]
        #[must_use]
        #[inline(always)]
        pub const fn src_health_done(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "First run of noise source health test is completed."]
        #[inline(always)]
        pub const fn set_src_health_done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Noise source Repetition health test error."]
        #[must_use]
        #[inline(always)]
        pub const fn repet_error(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Noise source Repetition health test error."]
        #[inline(always)]
        pub const fn set_repet_error(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Noise source Adaptive 1024 health test error."]
        #[must_use]
        #[inline(always)]
        pub const fn adapt_error(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Noise source Adaptive 1024 health test error."]
        #[inline(always)]
        pub const fn set_adapt_error(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "First run of source health tests of individual oscillators composing the noise source are completed."]
        #[must_use]
        #[inline(always)]
        pub const fn oscs_health_done(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "First run of source health tests of individual oscillators composing the noise source are completed."]
        #[inline(always)]
        pub const fn set_oscs_health_done(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Logical OR of repetition health test errors of individual oscillators composing the noise source."]
        #[must_use]
        #[inline(always)]
        pub const fn oscs_repet_error(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Logical OR of repetition health test errors of individual oscillators composing the noise source."]
        #[inline(always)]
        pub const fn set_oscs_repet_error(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Logical OR of adaptive health test errors of individual oscillators composing the noise source."]
        #[must_use]
        #[inline(always)]
        pub const fn oscs_adapt_error(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Logical OR of adaptive health test errors of individual oscillators composing the noise source."]
        #[inline(always)]
        pub const fn set_oscs_adapt_error(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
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
                .field("disabled", &self.disabled())
                .field("all_oscs_down", &self.all_oscs_down())
                .field("reveal_clk_err", &self.reveal_clk_err())
                .field("entropy_err", &self.entropy_err())
                .field("val_ready", &self.val_ready())
                .field("fifo_full", &self.fifo_full())
                .field("src_health_done", &self.src_health_done())
                .field("repet_error", &self.repet_error())
                .field("adapt_error", &self.adapt_error())
                .field("oscs_health_done", &self.oscs_health_done())
                .field("oscs_repet_error", &self.oscs_repet_error())
                .field("oscs_adapt_error", &self.oscs_adapt_error())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Sr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Sr {{ disabled: {=bool:?}, all_oscs_down: {=bool:?}, reveal_clk_err: {=bool:?}, entropy_err: {=bool:?}, val_ready: {=bool:?}, fifo_full: {=bool:?}, src_health_done: {=bool:?}, repet_error: {=bool:?}, adapt_error: {=bool:?}, oscs_health_done: {=bool:?}, oscs_repet_error: {=bool:?}, oscs_adapt_error: {=bool:?} }}",
                self.disabled(),
                self.all_oscs_down(),
                self.reveal_clk_err(),
                self.entropy_err(),
                self.val_ready(),
                self.fifo_full(),
                self.src_health_done(),
                self.repet_error(),
                self.adapt_error(),
                self.oscs_health_done(),
                self.oscs_repet_error(),
                self.oscs_adapt_error()
            )
        }
    }
    #[doc = "32-bit random value"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Val(pub u32);
    impl Val {
        #[doc = "RND_VAL is a 32-bit Random Value. This is the output of the internal four-word FIFO. Note that application must ensure that a random is available in FIFO by ready VAL_READY flag before starting a read otherwise a null value will be returned."]
        #[must_use]
        #[inline(always)]
        pub const fn rnd_val(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "RND_VAL is a 32-bit Random Value. This is the output of the internal four-word FIFO. Note that application must ensure that a random is available in FIFO by ready VAL_READY flag before starting a read otherwise a null value will be returned."]
        #[inline(always)]
        pub const fn set_rnd_val(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Val {
        #[inline(always)]
        fn default() -> Val {
            Val(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Val {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Val").field("rnd_val", &self.rnd_val()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Val {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Val {{ rnd_val: {=u32:?} }}", self.rnd_val())
        }
    }
}
