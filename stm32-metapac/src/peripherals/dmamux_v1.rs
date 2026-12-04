#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "DMAMUX"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Dmamux {
    ptr: *mut u8,
}
unsafe impl Send for Dmamux {}
unsafe impl Sync for Dmamux {}
impl Dmamux {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "DMAMux - DMA request line multiplexer channel x control register (STM32WB0 has only CCR\\[0..7\\]
with DMAREQ_ID\\[4:0\\])"]
    #[inline(always)]
    pub const fn ccr(self, n: usize) -> crate::common::Reg<regs::Ccr, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize + n * 4usize) as _) }
    }
    #[doc = "DMAMUX request line multiplexer interrupt channel status register (not on STM32WB0)"]
    #[inline(always)]
    pub const fn csr(self) -> crate::common::Reg<regs::Csr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x80usize) as _) }
    }
    #[doc = "DMAMUX request line multiplexer interrupt clear flag register (not on STM32WB0)"]
    #[inline(always)]
    pub const fn cfr(self) -> crate::common::Reg<regs::Cfr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x84usize) as _) }
    }
    #[doc = "DMAMux - DMA request generator channel x control register (not on STM32WB0)"]
    #[inline(always)]
    pub const fn rgcr(self, n: usize) -> crate::common::Reg<regs::Rgcr, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize + n * 4usize) as _) }
    }
    #[doc = "DMAMux - DMA request generator status register (not on STM32WB0)"]
    #[inline(always)]
    pub const fn rgsr(self) -> crate::common::Reg<regs::Rgsr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0140usize) as _) }
    }
    #[doc = "DMAMux - DMA request generator clear flag register (not on STM32WB0)"]
    #[inline(always)]
    pub const fn rgcfr(self) -> crate::common::Reg<regs::Rgcfr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0144usize) as _) }
    }
}
pub mod regs {
    #[doc = "DMAMux - DMA request line multiplexer channel x control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Ccr(pub u32);
    impl Ccr {
        #[doc = "Input DMA request line selected"]
        #[must_use]
        #[inline(always)]
        pub const fn dmareq_id(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Input DMA request line selected"]
        #[inline(always)]
        pub const fn set_dmareq_id(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Interrupt enable at synchronization event overrun (not on STM32WB0)"]
        #[must_use]
        #[inline(always)]
        pub const fn soie(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Interrupt enable at synchronization event overrun (not on STM32WB0)"]
        #[inline(always)]
        pub const fn set_soie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Event generation enable/disable (not on STM32WB0)"]
        #[must_use]
        #[inline(always)]
        pub const fn ege(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Event generation enable/disable (not on STM32WB0)"]
        #[inline(always)]
        pub const fn set_ege(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Synchronous operating mode enable/disable (not on STM32WB0)"]
        #[must_use]
        #[inline(always)]
        pub const fn se(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Synchronous operating mode enable/disable (not on STM32WB0)"]
        #[inline(always)]
        pub const fn set_se(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Synchronization event type selector. Defines the synchronization event on the selected synchronization input (not on STM32WB0)."]
        #[must_use]
        #[inline(always)]
        pub const fn spol(&self) -> super::vals::Pol {
            let val = (self.0 >> 17usize) & 0x03;
            super::vals::Pol::from_bits(val as u8)
        }
        #[doc = "Synchronization event type selector. Defines the synchronization event on the selected synchronization input (not on STM32WB0)."]
        #[inline(always)]
        pub const fn set_spol(&mut self, val: super::vals::Pol) {
            self.0 = (self.0 & !(0x03 << 17usize)) | (((val.to_bits() as u32) & 0x03) << 17usize);
        }
        #[doc = "Number of DMA requests to forward Defines the number of DMA requests forwarded before output event is generated. In synchronous mode, it also defines the number of DMA requests to forward after a synchronization event, then stop forwarding. The actual number of DMA requests forwarded is NBREQ+1. Note: This field can only be written when both SE and EGE bits are reset. Not on STM32WB0."]
        #[must_use]
        #[inline(always)]
        pub const fn nbreq(&self) -> u8 {
            let val = (self.0 >> 19usize) & 0x1f;
            val as u8
        }
        #[doc = "Number of DMA requests to forward Defines the number of DMA requests forwarded before output event is generated. In synchronous mode, it also defines the number of DMA requests to forward after a synchronization event, then stop forwarding. The actual number of DMA requests forwarded is NBREQ+1. Note: This field can only be written when both SE and EGE bits are reset. Not on STM32WB0."]
        #[inline(always)]
        pub const fn set_nbreq(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 19usize)) | (((val as u32) & 0x1f) << 19usize);
        }
        #[doc = "Synchronization input selected (not on STM32WB0)"]
        #[must_use]
        #[inline(always)]
        pub const fn sync_id(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x1f;
            val as u8
        }
        #[doc = "Synchronization input selected (not on STM32WB0)"]
        #[inline(always)]
        pub const fn set_sync_id(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 24usize)) | (((val as u32) & 0x1f) << 24usize);
        }
    }
    impl Default for Ccr {
        #[inline(always)]
        fn default() -> Ccr {
            Ccr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Ccr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Ccr")
                .field("dmareq_id", &self.dmareq_id())
                .field("soie", &self.soie())
                .field("ege", &self.ege())
                .field("se", &self.se())
                .field("spol", &self.spol())
                .field("nbreq", &self.nbreq())
                .field("sync_id", &self.sync_id())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Ccr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Ccr {{ dmareq_id: {=u8:?}, soie: {=bool:?}, ege: {=bool:?}, se: {=bool:?}, spol: {:?}, nbreq: {=u8:?}, sync_id: {=u8:?} }}",
                self.dmareq_id(),
                self.soie(),
                self.ege(),
                self.se(),
                self.spol(),
                self.nbreq(),
                self.sync_id()
            )
        }
    }
    #[doc = "DMAMUX request line multiplexer interrupt clear flag register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cfr(pub u32);
    impl Cfr {
        #[doc = "Clear synchronization overrun event flag. Writing 1 clears the corresponding overrun flag SOFx in the DMAMUX_CSR register."]
        #[must_use]
        #[inline(always)]
        pub const fn csof(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear synchronization overrun event flag. Writing 1 clears the corresponding overrun flag SOFx in the DMAMUX_CSR register."]
        #[inline(always)]
        pub const fn set_csof(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Cfr {
        #[inline(always)]
        fn default() -> Cfr {
            Cfr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cfr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cfr")
                .field("csof[0]", &self.csof(0usize))
                .field("csof[1]", &self.csof(1usize))
                .field("csof[2]", &self.csof(2usize))
                .field("csof[3]", &self.csof(3usize))
                .field("csof[4]", &self.csof(4usize))
                .field("csof[5]", &self.csof(5usize))
                .field("csof[6]", &self.csof(6usize))
                .field("csof[7]", &self.csof(7usize))
                .field("csof[8]", &self.csof(8usize))
                .field("csof[9]", &self.csof(9usize))
                .field("csof[10]", &self.csof(10usize))
                .field("csof[11]", &self.csof(11usize))
                .field("csof[12]", &self.csof(12usize))
                .field("csof[13]", &self.csof(13usize))
                .field("csof[14]", &self.csof(14usize))
                .field("csof[15]", &self.csof(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cfr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Cfr {{ csof[0]: {=bool:?}, csof[1]: {=bool:?}, csof[2]: {=bool:?}, csof[3]: {=bool:?}, csof[4]: {=bool:?}, csof[5]: {=bool:?}, csof[6]: {=bool:?}, csof[7]: {=bool:?}, csof[8]: {=bool:?}, csof[9]: {=bool:?}, csof[10]: {=bool:?}, csof[11]: {=bool:?}, csof[12]: {=bool:?}, csof[13]: {=bool:?}, csof[14]: {=bool:?}, csof[15]: {=bool:?} }}",
                self.csof(0usize),
                self.csof(1usize),
                self.csof(2usize),
                self.csof(3usize),
                self.csof(4usize),
                self.csof(5usize),
                self.csof(6usize),
                self.csof(7usize),
                self.csof(8usize),
                self.csof(9usize),
                self.csof(10usize),
                self.csof(11usize),
                self.csof(12usize),
                self.csof(13usize),
                self.csof(14usize),
                self.csof(15usize)
            )
        }
    }
    #[doc = "DMAMUX request line multiplexer interrupt channel status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Csr(pub u32);
    impl Csr {
        #[doc = "Synchronization overrun event flag"]
        #[must_use]
        #[inline(always)]
        pub const fn sof(&self, n: usize) -> bool {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Synchronization overrun event flag"]
        #[inline(always)]
        pub const fn set_sof(&mut self, n: usize, val: bool) {
            assert!(n < 16usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Csr {
        #[inline(always)]
        fn default() -> Csr {
            Csr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Csr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Csr")
                .field("sof[0]", &self.sof(0usize))
                .field("sof[1]", &self.sof(1usize))
                .field("sof[2]", &self.sof(2usize))
                .field("sof[3]", &self.sof(3usize))
                .field("sof[4]", &self.sof(4usize))
                .field("sof[5]", &self.sof(5usize))
                .field("sof[6]", &self.sof(6usize))
                .field("sof[7]", &self.sof(7usize))
                .field("sof[8]", &self.sof(8usize))
                .field("sof[9]", &self.sof(9usize))
                .field("sof[10]", &self.sof(10usize))
                .field("sof[11]", &self.sof(11usize))
                .field("sof[12]", &self.sof(12usize))
                .field("sof[13]", &self.sof(13usize))
                .field("sof[14]", &self.sof(14usize))
                .field("sof[15]", &self.sof(15usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Csr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Csr {{ sof[0]: {=bool:?}, sof[1]: {=bool:?}, sof[2]: {=bool:?}, sof[3]: {=bool:?}, sof[4]: {=bool:?}, sof[5]: {=bool:?}, sof[6]: {=bool:?}, sof[7]: {=bool:?}, sof[8]: {=bool:?}, sof[9]: {=bool:?}, sof[10]: {=bool:?}, sof[11]: {=bool:?}, sof[12]: {=bool:?}, sof[13]: {=bool:?}, sof[14]: {=bool:?}, sof[15]: {=bool:?} }}",
                self.sof(0usize),
                self.sof(1usize),
                self.sof(2usize),
                self.sof(3usize),
                self.sof(4usize),
                self.sof(5usize),
                self.sof(6usize),
                self.sof(7usize),
                self.sof(8usize),
                self.sof(9usize),
                self.sof(10usize),
                self.sof(11usize),
                self.sof(12usize),
                self.sof(13usize),
                self.sof(14usize),
                self.sof(15usize)
            )
        }
    }
    #[doc = "DMAMux - DMA request generator clear flag register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rgcfr(pub u32);
    impl Rgcfr {
        #[doc = "Clear trigger event overrun flag. Writing 1 clears the corresponding overrun flag OFx in the DMAMUX_RGSR register."]
        #[must_use]
        #[inline(always)]
        pub const fn cof(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Clear trigger event overrun flag. Writing 1 clears the corresponding overrun flag OFx in the DMAMUX_RGSR register."]
        #[inline(always)]
        pub const fn set_cof(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Rgcfr {
        #[inline(always)]
        fn default() -> Rgcfr {
            Rgcfr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rgcfr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rgcfr")
                .field("cof[0]", &self.cof(0usize))
                .field("cof[1]", &self.cof(1usize))
                .field("cof[2]", &self.cof(2usize))
                .field("cof[3]", &self.cof(3usize))
                .field("cof[4]", &self.cof(4usize))
                .field("cof[5]", &self.cof(5usize))
                .field("cof[6]", &self.cof(6usize))
                .field("cof[7]", &self.cof(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rgcfr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rgcfr {{ cof[0]: {=bool:?}, cof[1]: {=bool:?}, cof[2]: {=bool:?}, cof[3]: {=bool:?}, cof[4]: {=bool:?}, cof[5]: {=bool:?}, cof[6]: {=bool:?}, cof[7]: {=bool:?} }}",
                self.cof(0usize),
                self.cof(1usize),
                self.cof(2usize),
                self.cof(3usize),
                self.cof(4usize),
                self.cof(5usize),
                self.cof(6usize),
                self.cof(7usize)
            )
        }
    }
    #[doc = "DMAMux - DMA request generator channel x control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rgcr(pub u32);
    impl Rgcr {
        #[doc = "DMA request trigger input selected"]
        #[must_use]
        #[inline(always)]
        pub const fn sig_id(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x1f;
            val as u8
        }
        #[doc = "DMA request trigger input selected"]
        #[inline(always)]
        pub const fn set_sig_id(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 0usize)) | (((val as u32) & 0x1f) << 0usize);
        }
        #[doc = "Interrupt enable at trigger event overrun"]
        #[must_use]
        #[inline(always)]
        pub const fn oie(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Interrupt enable at trigger event overrun"]
        #[inline(always)]
        pub const fn set_oie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "DMA request generator channel enable/disable"]
        #[must_use]
        #[inline(always)]
        pub const fn ge(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "DMA request generator channel enable/disable"]
        #[inline(always)]
        pub const fn set_ge(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "DMA request generator trigger event type selection Defines the trigger event on the selected DMA request trigger input"]
        #[must_use]
        #[inline(always)]
        pub const fn gpol(&self) -> super::vals::Pol {
            let val = (self.0 >> 17usize) & 0x03;
            super::vals::Pol::from_bits(val as u8)
        }
        #[doc = "DMA request generator trigger event type selection Defines the trigger event on the selected DMA request trigger input"]
        #[inline(always)]
        pub const fn set_gpol(&mut self, val: super::vals::Pol) {
            self.0 = (self.0 & !(0x03 << 17usize)) | (((val.to_bits() as u32) & 0x03) << 17usize);
        }
        #[doc = "Number of DMA requests to generate Defines the number of DMA requests generated after a trigger event, then stop generating. The actual number of generated DMA requests is GNBREQ+1. Note: This field can only be written when GE bit is reset."]
        #[must_use]
        #[inline(always)]
        pub const fn gnbreq(&self) -> u8 {
            let val = (self.0 >> 19usize) & 0x1f;
            val as u8
        }
        #[doc = "Number of DMA requests to generate Defines the number of DMA requests generated after a trigger event, then stop generating. The actual number of generated DMA requests is GNBREQ+1. Note: This field can only be written when GE bit is reset."]
        #[inline(always)]
        pub const fn set_gnbreq(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 19usize)) | (((val as u32) & 0x1f) << 19usize);
        }
    }
    impl Default for Rgcr {
        #[inline(always)]
        fn default() -> Rgcr {
            Rgcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rgcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rgcr")
                .field("sig_id", &self.sig_id())
                .field("oie", &self.oie())
                .field("ge", &self.ge())
                .field("gpol", &self.gpol())
                .field("gnbreq", &self.gnbreq())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rgcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rgcr {{ sig_id: {=u8:?}, oie: {=bool:?}, ge: {=bool:?}, gpol: {:?}, gnbreq: {=u8:?} }}",
                self.sig_id(),
                self.oie(),
                self.ge(),
                self.gpol(),
                self.gnbreq()
            )
        }
    }
    #[doc = "DMAMux - DMA request generator status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rgsr(pub u32);
    impl Rgsr {
        #[doc = "Trigger event overrun flag The flag is set when a trigger event occurs on DMA request generator channel x, while the DMA request generator counter value is lower than GNBREQ. The flag is cleared by writing 1 to the corresponding COFx bit in DMAMUX_RGCFR register."]
        #[must_use]
        #[inline(always)]
        pub const fn of(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "Trigger event overrun flag The flag is set when a trigger event occurs on DMA request generator channel x, while the DMA request generator counter value is lower than GNBREQ. The flag is cleared by writing 1 to the corresponding COFx bit in DMAMUX_RGCFR register."]
        #[inline(always)]
        pub const fn set_of(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Rgsr {
        #[inline(always)]
        fn default() -> Rgsr {
            Rgsr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rgsr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rgsr")
                .field("of[0]", &self.of(0usize))
                .field("of[1]", &self.of(1usize))
                .field("of[2]", &self.of(2usize))
                .field("of[3]", &self.of(3usize))
                .field("of[4]", &self.of(4usize))
                .field("of[5]", &self.of(5usize))
                .field("of[6]", &self.of(6usize))
                .field("of[7]", &self.of(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rgsr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rgsr {{ of[0]: {=bool:?}, of[1]: {=bool:?}, of[2]: {=bool:?}, of[3]: {=bool:?}, of[4]: {=bool:?}, of[5]: {=bool:?}, of[6]: {=bool:?}, of[7]: {=bool:?} }}",
                self.of(0usize),
                self.of(1usize),
                self.of(2usize),
                self.of(3usize),
                self.of(4usize),
                self.of(5usize),
                self.of(6usize),
                self.of(7usize)
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pol {
        #[doc = "No event, i.e. no synchronization nor detection"]
        NoEdge = 0x0,
        #[doc = "Rising edge"]
        RisingEdge = 0x01,
        #[doc = "Falling edge"]
        FallingEdge = 0x02,
        #[doc = "Rising and falling edges"]
        BothEdges = 0x03,
    }
    impl Pol {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pol {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pol {
        #[inline(always)]
        fn from(val: u8) -> Pol {
            Pol::from_bits(val)
        }
    }
    impl From<Pol> for u8 {
        #[inline(always)]
        fn from(val: Pol) -> u8 {
            Pol::to_bits(val)
        }
    }
}
