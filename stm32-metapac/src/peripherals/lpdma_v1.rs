#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Channel {
    ptr: *mut u8,
}
unsafe impl Send for Channel {}
unsafe impl Sync for Channel {}
impl Channel {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "LPDMA channel x linked-list base address register"]
    #[inline(always)]
    pub const fn lbar(self) -> crate::common::Reg<regs::ChLbar, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "LPDMA channel x flag clear register"]
    #[inline(always)]
    pub const fn fcr(self) -> crate::common::Reg<regs::ChFcr, crate::common::W> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "LPDMA channel x status register"]
    #[inline(always)]
    pub const fn sr(self) -> crate::common::Reg<regs::ChSr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "LPDMA channel x control register"]
    #[inline(always)]
    pub const fn cr(self) -> crate::common::Reg<regs::ChCr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "LPDMA channel x transfer register 1"]
    #[inline(always)]
    pub const fn tr1(self) -> crate::common::Reg<regs::ChTr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "LPDMA channel x transfer register 2"]
    #[inline(always)]
    pub const fn tr2(self) -> crate::common::Reg<regs::ChTr2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "LPDMA channel x block register 1"]
    #[inline(always)]
    pub const fn br1(self) -> crate::common::Reg<regs::ChBr1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "LPDMA channel x source address register"]
    #[inline(always)]
    pub const fn sar(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "LPDMA channel x destination address register"]
    #[inline(always)]
    pub const fn dar(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "LPDMA channel x linked-list address register"]
    #[inline(always)]
    pub const fn llr(self) -> crate::common::Reg<regs::ChLlr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x7cusize) as _) }
    }
}
#[doc = "LPDMA"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Lpdma {
    ptr: *mut u8,
}
unsafe impl Send for Lpdma {}
unsafe impl Sync for Lpdma {}
impl Lpdma {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "LPDMA secure configuration register (not on STM32C5)"]
    #[inline(always)]
    pub const fn seccfgr(self) -> crate::common::Reg<regs::Seccfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "LPDMA privileged configuration register"]
    #[inline(always)]
    pub const fn privcfgr(self) -> crate::common::Reg<regs::Privcfgr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "LPDMA configuration lock register"]
    #[inline(always)]
    pub const fn rcfglockr(self) -> crate::common::Reg<regs::Rcfglockr, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "LPDMA nonsecure masked interrupt status register (masked interrupt status register on STM32C5)"]
    #[inline(always)]
    pub const fn misr(self) -> crate::common::Reg<regs::Misr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "LPDMA secure masked interrupt status register (not on STM32C5)"]
    #[inline(always)]
    pub const fn smisr(self) -> crate::common::Reg<regs::Misr, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "LPDMA channels (4 on STM32U5, up to 8 on STM32WBA2 and STM32C5)"]
    #[inline(always)]
    pub const fn ch(self, n: usize) -> Channel {
        assert!(n < 8usize);
        unsafe { Channel::from_ptr(self.ptr.wrapping_add(0x50usize + n * 128usize) as _) }
    }
}
pub mod regs {
    #[doc = "LPDMA channel x block register 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ChBr1(pub u32);
    impl ChBr1 {
        #[doc = "block number of data bytes to transfer from the source. Block size transferred from the source. When the channel is enabled, this field becomes read-only and is decremented, indicating the remaining number of data items in the current source block to be transferred. BNDT\\[15:0\\]
is programmed in number of bytes, maximum source block size is 64 Kbytes -1. Once the last data transfer is completed (BNDT\\[15:0\\]
= 0): - if CH\\[x\\].LLR.UB1 = 1, this field is updated by the LLI in the memory. - if CH\\[x\\].LLR.UB1 = 0 and if there is at least one not null Uxx update bit, this field is internally restored to the programmed value. - if all CH\\[x\\].LLR.Uxx = 0 and if CH\\[x\\].LLR.LA\\[15:0\\]
≠ 0, this field is internally restored to the programmed value (infinite/continuous last LLI). - if CH\\[x\\].LLR = 0, this field is kept as zero following the last LLI data transfer. Note: A non-null source block size must be a multiple of the source data width (BNDT\\[2:0\\]
versus CH\\[x\\].TR1.SDW_LOG2\\[1:0\\]). Else a user setting error is reported and no transfer is issued."]
        #[must_use]
        #[inline(always)]
        pub const fn bndt(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "block number of data bytes to transfer from the source. Block size transferred from the source. When the channel is enabled, this field becomes read-only and is decremented, indicating the remaining number of data items in the current source block to be transferred. BNDT\\[15:0\\]
is programmed in number of bytes, maximum source block size is 64 Kbytes -1. Once the last data transfer is completed (BNDT\\[15:0\\]
= 0): - if CH\\[x\\].LLR.UB1 = 1, this field is updated by the LLI in the memory. - if CH\\[x\\].LLR.UB1 = 0 and if there is at least one not null Uxx update bit, this field is internally restored to the programmed value. - if all CH\\[x\\].LLR.Uxx = 0 and if CH\\[x\\].LLR.LA\\[15:0\\]
≠ 0, this field is internally restored to the programmed value (infinite/continuous last LLI). - if CH\\[x\\].LLR = 0, this field is kept as zero following the last LLI data transfer. Note: A non-null source block size must be a multiple of the source data width (BNDT\\[2:0\\]
versus CH\\[x\\].TR1.SDW_LOG2\\[1:0\\]). Else a user setting error is reported and no transfer is issued."]
        #[inline(always)]
        pub const fn set_bndt(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for ChBr1 {
        #[inline(always)]
        fn default() -> ChBr1 {
            ChBr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for ChBr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("ChBr1").field("bndt", &self.bndt()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ChBr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "ChBr1 {{ bndt: {=u16:?} }}", self.bndt())
        }
    }
    #[doc = "LPDMA channel x control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ChCr(pub u32);
    impl ChCr {
        #[doc = "enable. Writing 1 into the field RESET (bit 1) causes the hardware to de-assert this bit, whatever is written into this bit 0. Else: this bit is de-asserted by hardware when there is a transfer error (master bus error or user setting error) or when there is a channel transfer complete (channel ready to be configured, e.g. if LSM=1 at the end of a single execution of the LLI). Else, this bit can be asserted by software. Writing 0 into this EN bit is ignored."]
        #[must_use]
        #[inline(always)]
        pub const fn en(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "enable. Writing 1 into the field RESET (bit 1) causes the hardware to de-assert this bit, whatever is written into this bit 0. Else: this bit is de-asserted by hardware when there is a transfer error (master bus error or user setting error) or when there is a channel transfer complete (channel ready to be configured, e.g. if LSM=1 at the end of a single execution of the LLI). Else, this bit can be asserted by software. Writing 0 into this EN bit is ignored."]
        #[inline(always)]
        pub const fn set_en(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "reset. This bit is write only. Writing 0 has no impact. Writing 1 implies the reset of the following: the channel internal state, SUSP and EN bits (whatever is written receptively in bit 2 and bit 0). The reset is effective when the channel is in steady state, meaning one of the following: - active channel in suspended state (CH\\[x\\].SR.SUSPF = 1 and CH\\[x\\].SR.IDLEF = CH\\[x\\].CR.EN = 1). - channel in disabled state (CH\\[x\\].SR.IDLEF = 1 and CH\\[x\\].CR.EN = 0). After writing a RESET, to continue using this channel, the user must explicitly reconfigure the channel including the hardware-modified configuration registers (CH\\[x\\].BR1, CH\\[x\\].SAR and CH\\[x\\].DAR) before enabling again the channel."]
        #[must_use]
        #[inline(always)]
        pub const fn reset(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "reset. This bit is write only. Writing 0 has no impact. Writing 1 implies the reset of the following: the channel internal state, SUSP and EN bits (whatever is written receptively in bit 2 and bit 0). The reset is effective when the channel is in steady state, meaning one of the following: - active channel in suspended state (CH\\[x\\].SR.SUSPF = 1 and CH\\[x\\].SR.IDLEF = CH\\[x\\].CR.EN = 1). - channel in disabled state (CH\\[x\\].SR.IDLEF = 1 and CH\\[x\\].CR.EN = 0). After writing a RESET, to continue using this channel, the user must explicitly reconfigure the channel including the hardware-modified configuration registers (CH\\[x\\].BR1, CH\\[x\\].SAR and CH\\[x\\].DAR) before enabling again the channel."]
        #[inline(always)]
        pub const fn set_reset(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "suspend. Writing 1 into the field RESET (bit 1) causes the hardware to de-assert this bit, whatever is written into this bit 2. Else: Software must write 1 in order to suspend an active channel i.e. a channel with an on-going LPDMA transfer over its master ports. The software must write 0 in order to resume a suspended channel."]
        #[must_use]
        #[inline(always)]
        pub const fn susp(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "suspend. Writing 1 into the field RESET (bit 1) causes the hardware to de-assert this bit, whatever is written into this bit 2. Else: Software must write 1 in order to suspend an active channel i.e. a channel with an on-going LPDMA transfer over its master ports. The software must write 0 in order to resume a suspended channel."]
        #[inline(always)]
        pub const fn set_susp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "transfer complete interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn tcie(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "transfer complete interrupt enable"]
        #[inline(always)]
        pub const fn set_tcie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "half transfer complete interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn htie(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "half transfer complete interrupt enable"]
        #[inline(always)]
        pub const fn set_htie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "data transfer error interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn dteie(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "data transfer error interrupt enable"]
        #[inline(always)]
        pub const fn set_dteie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "update link transfer error interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn uleie(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "update link transfer error interrupt enable"]
        #[inline(always)]
        pub const fn set_uleie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "user setting error interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn useie(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "user setting error interrupt enable"]
        #[inline(always)]
        pub const fn set_useie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "completed suspension interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn suspie(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "completed suspension interrupt enable"]
        #[inline(always)]
        pub const fn set_suspie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "trigger overrun interrupt enable"]
        #[must_use]
        #[inline(always)]
        pub const fn toie(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "trigger overrun interrupt enable"]
        #[inline(always)]
        pub const fn set_toie(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Link step mode. First the block transfer is executed as defined by the current internal register file until CH\\[x\\].BR1.BNDT\\[15:0\\]
= 0. Secondly the next linked-list data structure is conditionally uploaded from memory as defined by CH\\[x\\].LLR. Then channel execution is completed. Note: This bit must be written when EN=0. This bit is read-only when EN=1."]
        #[must_use]
        #[inline(always)]
        pub const fn lsm(&self) -> super::vals::Lsm {
            let val = (self.0 >> 16usize) & 0x01;
            super::vals::Lsm::from_bits(val as u8)
        }
        #[doc = "Link step mode. First the block transfer is executed as defined by the current internal register file until CH\\[x\\].BR1.BNDT\\[15:0\\]
= 0. Secondly the next linked-list data structure is conditionally uploaded from memory as defined by CH\\[x\\].LLR. Then channel execution is completed. Note: This bit must be written when EN=0. This bit is read-only when EN=1."]
        #[inline(always)]
        pub const fn set_lsm(&mut self, val: super::vals::Lsm) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val.to_bits() as u32) & 0x01) << 16usize);
        }
        #[doc = "priority level of the channel x LPDMA transfer versus others. Note: This bit must be written when EN = 0. This bit is read-only when EN = 1."]
        #[must_use]
        #[inline(always)]
        pub const fn prio(&self) -> super::vals::Prio {
            let val = (self.0 >> 22usize) & 0x03;
            super::vals::Prio::from_bits(val as u8)
        }
        #[doc = "priority level of the channel x LPDMA transfer versus others. Note: This bit must be written when EN = 0. This bit is read-only when EN = 1."]
        #[inline(always)]
        pub const fn set_prio(&mut self, val: super::vals::Prio) {
            self.0 = (self.0 & !(0x03 << 22usize)) | (((val.to_bits() as u32) & 0x03) << 22usize);
        }
    }
    impl Default for ChCr {
        #[inline(always)]
        fn default() -> ChCr {
            ChCr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for ChCr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("ChCr")
                .field("en", &self.en())
                .field("reset", &self.reset())
                .field("susp", &self.susp())
                .field("tcie", &self.tcie())
                .field("htie", &self.htie())
                .field("dteie", &self.dteie())
                .field("uleie", &self.uleie())
                .field("useie", &self.useie())
                .field("suspie", &self.suspie())
                .field("toie", &self.toie())
                .field("lsm", &self.lsm())
                .field("prio", &self.prio())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ChCr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "ChCr {{ en: {=bool:?}, reset: {=bool:?}, susp: {=bool:?}, tcie: {=bool:?}, htie: {=bool:?}, dteie: {=bool:?}, uleie: {=bool:?}, useie: {=bool:?}, suspie: {=bool:?}, toie: {=bool:?}, lsm: {:?}, prio: {:?} }}",
                self.en(),
                self.reset(),
                self.susp(),
                self.tcie(),
                self.htie(),
                self.dteie(),
                self.uleie(),
                self.useie(),
                self.suspie(),
                self.toie(),
                self.lsm(),
                self.prio()
            )
        }
    }
    #[doc = "LPDMA channel x flag clear register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ChFcr(pub u32);
    impl ChFcr {
        #[doc = "transfer complete flag clear"]
        #[must_use]
        #[inline(always)]
        pub const fn tcf(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "transfer complete flag clear"]
        #[inline(always)]
        pub const fn set_tcf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "half transfer flag clear"]
        #[must_use]
        #[inline(always)]
        pub const fn htf(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "half transfer flag clear"]
        #[inline(always)]
        pub const fn set_htf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "data transfer error flag clear"]
        #[must_use]
        #[inline(always)]
        pub const fn dtef(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "data transfer error flag clear"]
        #[inline(always)]
        pub const fn set_dtef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "update link transfer error flag clear"]
        #[must_use]
        #[inline(always)]
        pub const fn ulef(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "update link transfer error flag clear"]
        #[inline(always)]
        pub const fn set_ulef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "user setting error flag clear"]
        #[must_use]
        #[inline(always)]
        pub const fn usef(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "user setting error flag clear"]
        #[inline(always)]
        pub const fn set_usef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "completed suspension flag clear"]
        #[must_use]
        #[inline(always)]
        pub const fn suspf(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "completed suspension flag clear"]
        #[inline(always)]
        pub const fn set_suspf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "trigger overrun flag clear"]
        #[must_use]
        #[inline(always)]
        pub const fn tof(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "trigger overrun flag clear"]
        #[inline(always)]
        pub const fn set_tof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
    }
    impl Default for ChFcr {
        #[inline(always)]
        fn default() -> ChFcr {
            ChFcr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for ChFcr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("ChFcr")
                .field("tcf", &self.tcf())
                .field("htf", &self.htf())
                .field("dtef", &self.dtef())
                .field("ulef", &self.ulef())
                .field("usef", &self.usef())
                .field("suspf", &self.suspf())
                .field("tof", &self.tof())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ChFcr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "ChFcr {{ tcf: {=bool:?}, htf: {=bool:?}, dtef: {=bool:?}, ulef: {=bool:?}, usef: {=bool:?}, suspf: {=bool:?}, tof: {=bool:?} }}",
                self.tcf(),
                self.htf(),
                self.dtef(),
                self.ulef(),
                self.usef(),
                self.suspf(),
                self.tof()
            )
        }
    }
    #[doc = "LPDMA channel x linked-list base address register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ChLbar(pub u32);
    impl ChLbar {
        #[doc = "linked-list base address of LPDMA channel x"]
        #[must_use]
        #[inline(always)]
        pub const fn lba(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "linked-list base address of LPDMA channel x"]
        #[inline(always)]
        pub const fn set_lba(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for ChLbar {
        #[inline(always)]
        fn default() -> ChLbar {
            ChLbar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for ChLbar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("ChLbar").field("lba", &self.lba()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ChLbar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "ChLbar {{ lba: {=u16:?} }}", self.lba())
        }
    }
    #[doc = "LPDMA channel x linked-list address register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ChLlr(pub u32);
    impl ChLlr {
        #[doc = "pointer (16-bit low-significant address) to the next linked-list data structure. If UT1 = UT2 = UB1 = USA = UDA = ULL = 0 and if LA\\[15:2\\]
= 0, the current LLI is the last one. The channel transfer is completed without any update of the linked-list LPDMA register file. Else, this field is the pointer to the memory address offset from which the next linked-list data structure is automatically fetched from, once the data transfer is completed, in order to conditionally update the linked-list LPDMA internal register file (CH\\[x\\].TR1, CH\\[x\\].TR2, CH\\[x\\].BR1, CH\\[x\\].SAR, CH\\[x\\].DAR and CH\\[x\\].LLR). Note: The user must program the pointer to be 32-bit aligned. The two low-significant bits are write ignored."]
        #[must_use]
        #[inline(always)]
        pub const fn la(&self) -> u16 {
            let val = (self.0 >> 2usize) & 0x3fff;
            val as u16
        }
        #[doc = "pointer (16-bit low-significant address) to the next linked-list data structure. If UT1 = UT2 = UB1 = USA = UDA = ULL = 0 and if LA\\[15:2\\]
= 0, the current LLI is the last one. The channel transfer is completed without any update of the linked-list LPDMA register file. Else, this field is the pointer to the memory address offset from which the next linked-list data structure is automatically fetched from, once the data transfer is completed, in order to conditionally update the linked-list LPDMA internal register file (CH\\[x\\].TR1, CH\\[x\\].TR2, CH\\[x\\].BR1, CH\\[x\\].SAR, CH\\[x\\].DAR and CH\\[x\\].LLR). Note: The user must program the pointer to be 32-bit aligned. The two low-significant bits are write ignored."]
        #[inline(always)]
        pub const fn set_la(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 2usize)) | (((val as u32) & 0x3fff) << 2usize);
        }
        #[doc = "Update CH\\[x\\].LLR register from memory. This bit is used to control the update of CH\\[x\\].LLR from the memory during the link transfer."]
        #[must_use]
        #[inline(always)]
        pub const fn ull(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Update CH\\[x\\].LLR register from memory. This bit is used to control the update of CH\\[x\\].LLR from the memory during the link transfer."]
        #[inline(always)]
        pub const fn set_ull(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Update CH\\[x\\].DAR register from memory. This bit is used to control the update of CH\\[x\\].DAR from the memory during the link transfer."]
        #[must_use]
        #[inline(always)]
        pub const fn uda(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Update CH\\[x\\].DAR register from memory. This bit is used to control the update of CH\\[x\\].DAR from the memory during the link transfer."]
        #[inline(always)]
        pub const fn set_uda(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "update CH\\[x\\].SAR from memory. This bit controls the update of CH\\[x\\].SAR from the memory during the link transfer."]
        #[must_use]
        #[inline(always)]
        pub const fn usa(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "update CH\\[x\\].SAR from memory. This bit controls the update of CH\\[x\\].SAR from the memory during the link transfer."]
        #[inline(always)]
        pub const fn set_usa(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Update CH\\[x\\].BR1 from memory. This bit controls the update of CH\\[x\\].BR1 from the memory during the link transfer. If UB1 = 0 and if CH\\[x\\].LLR ≠ 0, the linked-list is not completed. CH\\[x\\].BR1.BNDT\\[15:0\\]
is then restored to the programmed value after data transfer is completed and before the link transfer."]
        #[must_use]
        #[inline(always)]
        pub const fn ub1(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Update CH\\[x\\].BR1 from memory. This bit controls the update of CH\\[x\\].BR1 from the memory during the link transfer. If UB1 = 0 and if CH\\[x\\].LLR ≠ 0, the linked-list is not completed. CH\\[x\\].BR1.BNDT\\[15:0\\]
is then restored to the programmed value after data transfer is completed and before the link transfer."]
        #[inline(always)]
        pub const fn set_ub1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Update CH\\[x\\].TR2 from memory. This bit controls the update of CH\\[x\\].TR2 from the memory during the link transfer."]
        #[must_use]
        #[inline(always)]
        pub const fn ut2(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Update CH\\[x\\].TR2 from memory. This bit controls the update of CH\\[x\\].TR2 from the memory during the link transfer."]
        #[inline(always)]
        pub const fn set_ut2(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Update CH\\[x\\].TR1 from memory. This bit controls the update of CH\\[x\\].TR1 from the memory during the link transfer."]
        #[must_use]
        #[inline(always)]
        pub const fn ut1(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Update CH\\[x\\].TR1 from memory. This bit controls the update of CH\\[x\\].TR1 from the memory during the link transfer."]
        #[inline(always)]
        pub const fn set_ut1(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for ChLlr {
        #[inline(always)]
        fn default() -> ChLlr {
            ChLlr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for ChLlr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("ChLlr")
                .field("la", &self.la())
                .field("ull", &self.ull())
                .field("uda", &self.uda())
                .field("usa", &self.usa())
                .field("ub1", &self.ub1())
                .field("ut2", &self.ut2())
                .field("ut1", &self.ut1())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ChLlr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "ChLlr {{ la: {=u16:?}, ull: {=bool:?}, uda: {=bool:?}, usa: {=bool:?}, ub1: {=bool:?}, ut2: {=bool:?}, ut1: {=bool:?} }}",
                self.la(),
                self.ull(),
                self.uda(),
                self.usa(),
                self.ub1(),
                self.ut2(),
                self.ut1()
            )
        }
    }
    #[doc = "LPDMA channel x status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ChSr(pub u32);
    impl ChSr {
        #[doc = "idle flag. This idle flag is de-asserted by hardware when the channel is enabled (CH\\[x\\].CR.EN = 1) with a valid channel configuration (no USEF to be immediately reported). This idle flag is asserted after hard reset or by hardware when the channel is back in idle state (in suspended or disabled state)."]
        #[must_use]
        #[inline(always)]
        pub const fn idlef(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "idle flag. This idle flag is de-asserted by hardware when the channel is enabled (CH\\[x\\].CR.EN = 1) with a valid channel configuration (no USEF to be immediately reported). This idle flag is asserted after hard reset or by hardware when the channel is back in idle state (in suspended or disabled state)."]
        #[inline(always)]
        pub const fn set_idlef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "transfer complete flag. A transfer complete event is either a block transfer complete, a LLI transfer complete including the upload of the next LLI if any, or the full linked-list completion, depending on the transfer complete event mode (CH\\[x\\].TR2.TCEM\\[1:0\\])."]
        #[must_use]
        #[inline(always)]
        pub const fn tcf(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "transfer complete flag. A transfer complete event is either a block transfer complete, a LLI transfer complete including the upload of the next LLI if any, or the full linked-list completion, depending on the transfer complete event mode (CH\\[x\\].TR2.TCEM\\[1:0\\])."]
        #[inline(always)]
        pub const fn set_tcf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "half transfer flag. A half-transfer event is a half-block transfer that occurs when half of the bytes of the source block size (rounded-up integer of CH\\[x\\].BR1.BNDT\\[15:0\\]/2) has been transferred to the destination."]
        #[must_use]
        #[inline(always)]
        pub const fn htf(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "half transfer flag. A half-transfer event is a half-block transfer that occurs when half of the bytes of the source block size (rounded-up integer of CH\\[x\\].BR1.BNDT\\[15:0\\]/2) has been transferred to the destination."]
        #[inline(always)]
        pub const fn set_htf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "data transfer error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn dtef(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "data transfer error flag"]
        #[inline(always)]
        pub const fn set_dtef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "update link transfer error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn ulef(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "update link transfer error flag"]
        #[inline(always)]
        pub const fn set_ulef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "user setting error flag"]
        #[must_use]
        #[inline(always)]
        pub const fn usef(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "user setting error flag"]
        #[inline(always)]
        pub const fn set_usef(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "completed suspension flag"]
        #[must_use]
        #[inline(always)]
        pub const fn suspf(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "completed suspension flag"]
        #[inline(always)]
        pub const fn set_suspf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "trigger overrun flag"]
        #[must_use]
        #[inline(always)]
        pub const fn tof(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "trigger overrun flag"]
        #[inline(always)]
        pub const fn set_tof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
    }
    impl Default for ChSr {
        #[inline(always)]
        fn default() -> ChSr {
            ChSr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for ChSr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("ChSr")
                .field("idlef", &self.idlef())
                .field("tcf", &self.tcf())
                .field("htf", &self.htf())
                .field("dtef", &self.dtef())
                .field("ulef", &self.ulef())
                .field("usef", &self.usef())
                .field("suspf", &self.suspf())
                .field("tof", &self.tof())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ChSr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "ChSr {{ idlef: {=bool:?}, tcf: {=bool:?}, htf: {=bool:?}, dtef: {=bool:?}, ulef: {=bool:?}, usef: {=bool:?}, suspf: {=bool:?}, tof: {=bool:?} }}",
                self.idlef(),
                self.tcf(),
                self.htf(),
                self.dtef(),
                self.ulef(),
                self.usef(),
                self.suspf(),
                self.tof()
            )
        }
    }
    #[doc = "LPDMA channel x transfer register 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ChTr1(pub u32);
    impl ChTr1 {
        #[doc = "binary logarithm of the source data width of a single in bytes. Note: Setting a 8-byte data width causes a user setting error to be reported and no transfer is issued. A source block size must be a multiple of the source data width (CH\\[x\\].BR1.BNDT\\[2:0\\]
versus SDW_LOG2\\[1:0\\]). Otherwise, a user setting error is reported and no transfer is issued. A source single transfer must have an aligned address with its data width (start address CH\\[x\\].SAR\\[2:0\\]
versus SDW_LOG2\\[1:0\\]). Otherwise, a user setting error is reported and none transfer is issued."]
        #[must_use]
        #[inline(always)]
        pub const fn sdw(&self) -> super::vals::Dw {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Dw::from_bits(val as u8)
        }
        #[doc = "binary logarithm of the source data width of a single in bytes. Note: Setting a 8-byte data width causes a user setting error to be reported and no transfer is issued. A source block size must be a multiple of the source data width (CH\\[x\\].BR1.BNDT\\[2:0\\]
versus SDW_LOG2\\[1:0\\]). Otherwise, a user setting error is reported and no transfer is issued. A source single transfer must have an aligned address with its data width (start address CH\\[x\\].SAR\\[2:0\\]
versus SDW_LOG2\\[1:0\\]). Otherwise, a user setting error is reported and none transfer is issued."]
        #[inline(always)]
        pub const fn set_sdw(&mut self, val: super::vals::Dw) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "source incrementing single. The source address, pointed by CH\\[x\\].SAR, is kept constant after a single transfer or is incremented by the offset value corresponding to a contiguous data after a single transfer."]
        #[must_use]
        #[inline(always)]
        pub const fn sinc(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "source incrementing single. The source address, pointed by CH\\[x\\].SAR, is kept constant after a single transfer or is incremented by the offset value corresponding to a contiguous data after a single transfer."]
        #[inline(always)]
        pub const fn set_sinc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "padding/alignment mode. If DDW_LOG2\\[1:0\\]
= SDW_LOG2\\[1:0\\], this bit is ignored. Else, it selects padding (zero- or sign-extension) when the destination data width is higher than the source data width, or truncation (left or right) when it is lower."]
        #[must_use]
        #[inline(always)]
        pub const fn pam(&self) -> super::vals::Pam {
            let val = (self.0 >> 11usize) & 0x01;
            super::vals::Pam::from_bits(val as u8)
        }
        #[doc = "padding/alignment mode. If DDW_LOG2\\[1:0\\]
= SDW_LOG2\\[1:0\\], this bit is ignored. Else, it selects padding (zero- or sign-extension) when the destination data width is higher than the source data width, or truncation (left or right) when it is lower."]
        #[inline(always)]
        pub const fn set_pam(&mut self, val: super::vals::Pam) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
        }
        #[doc = "security attribute of the LPDMA transfer from the source (not on STM32C5). If SECCFGR.SECx = 1 and the access is secure: This is a secure register bit. This bit can only be read by a secure software. This bit must be written by a secure software when SECCFGR.SECx =1 . A secure write is ignored when SECCFGR.SECx = 0. When SECCFGR.SECx is de-asserted, this SSEC bit is also de-asserted by hardware (on a secure reconfiguration of the channel as non-secure), and the LPDMA transfer from the source is non-secure."]
        #[must_use]
        #[inline(always)]
        pub const fn ssec(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "security attribute of the LPDMA transfer from the source (not on STM32C5). If SECCFGR.SECx = 1 and the access is secure: This is a secure register bit. This bit can only be read by a secure software. This bit must be written by a secure software when SECCFGR.SECx =1 . A secure write is ignored when SECCFGR.SECx = 0. When SECCFGR.SECx is de-asserted, this SSEC bit is also de-asserted by hardware (on a secure reconfiguration of the channel as non-secure), and the LPDMA transfer from the source is non-secure."]
        #[inline(always)]
        pub const fn set_ssec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "binary logarithm of the destination data width of a single, in bytes. Note: Setting a 8-byte data width causes a user setting error to be reported and none transfer is issued. A destination single transfer must have an aligned address with its data width (start address CH\\[x\\].DAR\\[2:0\\]
versus DDW_LOG2\\[1:0\\]). Otherwise a user setting error is reported and no transfer is issued."]
        #[must_use]
        #[inline(always)]
        pub const fn ddw(&self) -> super::vals::Dw {
            let val = (self.0 >> 16usize) & 0x03;
            super::vals::Dw::from_bits(val as u8)
        }
        #[doc = "binary logarithm of the destination data width of a single, in bytes. Note: Setting a 8-byte data width causes a user setting error to be reported and none transfer is issued. A destination single transfer must have an aligned address with its data width (start address CH\\[x\\].DAR\\[2:0\\]
versus DDW_LOG2\\[1:0\\]). Otherwise a user setting error is reported and no transfer is issued."]
        #[inline(always)]
        pub const fn set_ddw(&mut self, val: super::vals::Dw) {
            self.0 = (self.0 & !(0x03 << 16usize)) | (((val.to_bits() as u32) & 0x03) << 16usize);
        }
        #[doc = "destination incrementing single. The destination address, pointed by CH\\[x\\].DAR, is kept constant after a single transfer, or is incremented by the offset value corresponding to a contiguous data after a single transfer."]
        #[must_use]
        #[inline(always)]
        pub const fn dinc(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "destination incrementing single. The destination address, pointed by CH\\[x\\].DAR, is kept constant after a single transfer, or is incremented by the offset value corresponding to a contiguous data after a single transfer."]
        #[inline(always)]
        pub const fn set_dinc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "security attribute of the LPDMA transfer to the destination (not on STM32C5). If SECCFGR.SECx = 1 and the access is secure: This is a secure register bit. This bit can only be read by a secure software. This bit must be written by a secure software when SECCFGR.SECx = 1. A secure write is ignored when SECCFGR.SECx = 0. When SECCFGR.SECx is de-asserted, this DSEC bit is also de-asserted by hardware (on a secure reconfiguration of the channel as non-secure), and the LPDMA transfer to the destination is non-secure."]
        #[must_use]
        #[inline(always)]
        pub const fn dsec(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "security attribute of the LPDMA transfer to the destination (not on STM32C5). If SECCFGR.SECx = 1 and the access is secure: This is a secure register bit. This bit can only be read by a secure software. This bit must be written by a secure software when SECCFGR.SECx = 1. A secure write is ignored when SECCFGR.SECx = 0. When SECCFGR.SECx is de-asserted, this DSEC bit is also de-asserted by hardware (on a secure reconfiguration of the channel as non-secure), and the LPDMA transfer to the destination is non-secure."]
        #[inline(always)]
        pub const fn set_dsec(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for ChTr1 {
        #[inline(always)]
        fn default() -> ChTr1 {
            ChTr1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for ChTr1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("ChTr1")
                .field("sdw", &self.sdw())
                .field("sinc", &self.sinc())
                .field("pam", &self.pam())
                .field("ssec", &self.ssec())
                .field("ddw", &self.ddw())
                .field("dinc", &self.dinc())
                .field("dsec", &self.dsec())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ChTr1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "ChTr1 {{ sdw: {:?}, sinc: {=bool:?}, pam: {:?}, ssec: {=bool:?}, ddw: {:?}, dinc: {=bool:?}, dsec: {=bool:?} }}",
                self.sdw(),
                self.sinc(),
                self.pam(),
                self.ssec(),
                self.ddw(),
                self.dinc(),
                self.dsec()
            )
        }
    }
    #[doc = "LPDMA channel x transfer register 2"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct ChTr2(pub u32);
    impl ChTr2 {
        #[doc = "LPDMA hardware request selection (REQSEL\\[4:0\\]
on STM32U5, REQSEL\\[5:0\\]
on STM32WBA2, REQSEL\\[6:0\\]
on STM32C5). These bits are ignored if channel x is activated (CH\\[x\\].CR.EN asserted) with SWREQ = 1 (software request for a memory-to-memory transfer). The user must not assign a same input hardware request (same REQSEL value) to different active LPDMA channels (CH\\[x\\].CR.EN = 1 and CH\\[x\\].TR2.SWREQ = 0 for these channels). LPDMA is not intended to hardware support the case of simultaneous enabled channels incorrectly configured with a same hardware peripheral request signal, and there is no user setting error reporting."]
        #[must_use]
        #[inline(always)]
        pub const fn reqsel(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "LPDMA hardware request selection (REQSEL\\[4:0\\]
on STM32U5, REQSEL\\[5:0\\]
on STM32WBA2, REQSEL\\[6:0\\]
on STM32C5). These bits are ignored if channel x is activated (CH\\[x\\].CR.EN asserted) with SWREQ = 1 (software request for a memory-to-memory transfer). The user must not assign a same input hardware request (same REQSEL value) to different active LPDMA channels (CH\\[x\\].CR.EN = 1 and CH\\[x\\].TR2.SWREQ = 0 for these channels). LPDMA is not intended to hardware support the case of simultaneous enabled channels incorrectly configured with a same hardware peripheral request signal, and there is no user setting error reporting."]
        #[inline(always)]
        pub const fn set_reqsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
        #[doc = "software request. This bit is internally taken into account when CH\\[x\\].CR.EN is asserted."]
        #[must_use]
        #[inline(always)]
        pub const fn swreq(&self) -> super::vals::Swreq {
            let val = (self.0 >> 9usize) & 0x01;
            super::vals::Swreq::from_bits(val as u8)
        }
        #[doc = "software request. This bit is internally taken into account when CH\\[x\\].CR.EN is asserted."]
        #[inline(always)]
        pub const fn set_swreq(&mut self, val: super::vals::Swreq) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val.to_bits() as u32) & 0x01) << 9usize);
        }
        #[doc = "Block hardware request. If the channel x is activated (CH\\[x\\].CR.EN asserted) with SWREQ = 1 (software request for a memory-to-memory transfer), this bit is ignored."]
        #[must_use]
        #[inline(always)]
        pub const fn breq(&self) -> super::vals::Breq {
            let val = (self.0 >> 11usize) & 0x01;
            super::vals::Breq::from_bits(val as u8)
        }
        #[doc = "Block hardware request. If the channel x is activated (CH\\[x\\].CR.EN asserted) with SWREQ = 1 (software request for a memory-to-memory transfer), this bit is ignored."]
        #[inline(always)]
        pub const fn set_breq(&mut self, val: super::vals::Breq) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val.to_bits() as u32) & 0x01) << 11usize);
        }
        #[doc = "Hardware request in peripheral flow control mode. 0 = the block transfer completion is controlled by LPDMA (CH\\[x\\].BR1.BNDT), 1 = the block transfer can be early completed by the peripheral itself. Ignored if SWREQ = 1. Only on STM32C5, and only on the channels implemented with peripheral early termination (otherwise reserved)."]
        #[must_use]
        #[inline(always)]
        pub const fn pfreq(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Hardware request in peripheral flow control mode. 0 = the block transfer completion is controlled by LPDMA (CH\\[x\\].BR1.BNDT), 1 = the block transfer can be early completed by the peripheral itself. Ignored if SWREQ = 1. Only on STM32C5, and only on the channels implemented with peripheral early termination (otherwise reserved)."]
        #[inline(always)]
        pub const fn set_pfreq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "trigger mode. These bits define the transfer granularity for its conditioning by the trigger. If the channel x is enabled (CH\\[x\\].CR.EN asserted) with TRIGPOL\\[1:0\\]
= 00 or 11, these TRIGM\\[1:0\\]
bits are ignored. Else, a LPDMA transfer is conditioned by at least one trigger hit. The LPDMA monitoring of a trigger for channel x is started when the channel is enabled/loaded with a new active trigger configuration: rising or falling edge on a selected trigger (TRIGPOL\\[1:0\\]
= 01 or respectively TRIGPOL\\[1:0\\]
= 10). The monitoring of this trigger is kept active during the triggered and uncompleted (data or link) transfer; and if a new trigger is detected then, this hit is internally memorized to grant the next transfer, as long as the defined rising or falling edge is not modified, and the TRIGSEL is not modified, and the channel is enabled. Transferring a next LLIn+1 that updates the CH\\[x\\].TR2 with a new value for any of TRIGSEL or TRIGPOL\\[1:0\\], resets the monitoring, trashing the memorized hit of the formerly defined LLIn trigger. After a first new trigger hitn+1 is memorized, if another second trigger hitn+2 is detected and if the hitn triggered transfer is still not completed, hitn+2 is lost and not memorized. A trigger overrun flag is reported (CH\\[x\\].SR.TOF =1 ), and an interrupt is generated if enabled (CH\\[x\\].CR.TOIE = 1). The channel is not automatically disabled by hardware due to a trigger overrun."]
        #[must_use]
        #[inline(always)]
        pub const fn trigm(&self) -> super::vals::Trigm {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Trigm::from_bits(val as u8)
        }
        #[doc = "trigger mode. These bits define the transfer granularity for its conditioning by the trigger. If the channel x is enabled (CH\\[x\\].CR.EN asserted) with TRIGPOL\\[1:0\\]
= 00 or 11, these TRIGM\\[1:0\\]
bits are ignored. Else, a LPDMA transfer is conditioned by at least one trigger hit. The LPDMA monitoring of a trigger for channel x is started when the channel is enabled/loaded with a new active trigger configuration: rising or falling edge on a selected trigger (TRIGPOL\\[1:0\\]
= 01 or respectively TRIGPOL\\[1:0\\]
= 10). The monitoring of this trigger is kept active during the triggered and uncompleted (data or link) transfer; and if a new trigger is detected then, this hit is internally memorized to grant the next transfer, as long as the defined rising or falling edge is not modified, and the TRIGSEL is not modified, and the channel is enabled. Transferring a next LLIn+1 that updates the CH\\[x\\].TR2 with a new value for any of TRIGSEL or TRIGPOL\\[1:0\\], resets the monitoring, trashing the memorized hit of the formerly defined LLIn trigger. After a first new trigger hitn+1 is memorized, if another second trigger hitn+2 is detected and if the hitn triggered transfer is still not completed, hitn+2 is lost and not memorized. A trigger overrun flag is reported (CH\\[x\\].SR.TOF =1 ), and an interrupt is generated if enabled (CH\\[x\\].CR.TOIE = 1). The channel is not automatically disabled by hardware due to a trigger overrun."]
        #[inline(always)]
        pub const fn set_trigm(&mut self, val: super::vals::Trigm) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
        }
        #[doc = "trigger event input selection (TRIGSEL\\[4:0\\]
on STM32U5 and STM32WBA2, TRIGSEL\\[5:0\\]
on STM32C5). These bits select the trigger event input of the LPDMA transfer, with an active trigger event if TRIGPOL\\[1:0\\]
≠ 00."]
        #[must_use]
        #[inline(always)]
        pub const fn trigsel(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x3f;
            val as u8
        }
        #[doc = "trigger event input selection (TRIGSEL\\[4:0\\]
on STM32U5 and STM32WBA2, TRIGSEL\\[5:0\\]
on STM32C5). These bits select the trigger event input of the LPDMA transfer, with an active trigger event if TRIGPOL\\[1:0\\]
≠ 00."]
        #[inline(always)]
        pub const fn set_trigsel(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 16usize)) | (((val as u32) & 0x3f) << 16usize);
        }
        #[doc = "trigger event polarity. These bits define the polarity of the selected trigger event input defined by TRIGSEL."]
        #[must_use]
        #[inline(always)]
        pub const fn trigpol(&self) -> super::vals::Trigpol {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Trigpol::from_bits(val as u8)
        }
        #[doc = "trigger event polarity. These bits define the polarity of the selected trigger event input defined by TRIGSEL."]
        #[inline(always)]
        pub const fn set_trigpol(&mut self, val: super::vals::Trigpol) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "transfer complete event mode. These bits define the transfer granularity for the transfer complete and half transfer complete events generation. Note: If the initial LLI0 data transfer is null/void (directly programmed by the internal register file with CH\\[x\\].BR1.BNDT\\[15:0\\]
= 0), then neither the complete transfer event nor the half transfer event is generated in block mode; in LLI mode the half transfer event is not generated, and the transfer complete event is generated when is completed the loading of the LLI1."]
        #[must_use]
        #[inline(always)]
        pub const fn tcem(&self) -> super::vals::Tcem {
            let val = (self.0 >> 30usize) & 0x03;
            super::vals::Tcem::from_bits(val as u8)
        }
        #[doc = "transfer complete event mode. These bits define the transfer granularity for the transfer complete and half transfer complete events generation. Note: If the initial LLI0 data transfer is null/void (directly programmed by the internal register file with CH\\[x\\].BR1.BNDT\\[15:0\\]
= 0), then neither the complete transfer event nor the half transfer event is generated in block mode; in LLI mode the half transfer event is not generated, and the transfer complete event is generated when is completed the loading of the LLI1."]
        #[inline(always)]
        pub const fn set_tcem(&mut self, val: super::vals::Tcem) {
            self.0 = (self.0 & !(0x03 << 30usize)) | (((val.to_bits() as u32) & 0x03) << 30usize);
        }
    }
    impl Default for ChTr2 {
        #[inline(always)]
        fn default() -> ChTr2 {
            ChTr2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for ChTr2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("ChTr2")
                .field("reqsel", &self.reqsel())
                .field("swreq", &self.swreq())
                .field("breq", &self.breq())
                .field("pfreq", &self.pfreq())
                .field("trigm", &self.trigm())
                .field("trigsel", &self.trigsel())
                .field("trigpol", &self.trigpol())
                .field("tcem", &self.tcem())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for ChTr2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "ChTr2 {{ reqsel: {=u8:?}, swreq: {:?}, breq: {:?}, pfreq: {=bool:?}, trigm: {:?}, trigsel: {=u8:?}, trigpol: {:?}, tcem: {:?} }}",
                self.reqsel(),
                self.swreq(),
                self.breq(),
                self.pfreq(),
                self.trigm(),
                self.trigsel(),
                self.trigpol(),
                self.tcem()
            )
        }
    }
    #[doc = "LPDMA (secure / nonsecure) masked interrupt status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Misr(pub u32);
    impl Misr {
        #[doc = "masked interrupt status of channel x"]
        #[must_use]
        #[inline(always)]
        pub const fn mis(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "masked interrupt status of channel x"]
        #[inline(always)]
        pub const fn set_mis(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Misr {
        #[inline(always)]
        fn default() -> Misr {
            Misr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Misr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Misr")
                .field("mis[0]", &self.mis(0usize))
                .field("mis[1]", &self.mis(1usize))
                .field("mis[2]", &self.mis(2usize))
                .field("mis[3]", &self.mis(3usize))
                .field("mis[4]", &self.mis(4usize))
                .field("mis[5]", &self.mis(5usize))
                .field("mis[6]", &self.mis(6usize))
                .field("mis[7]", &self.mis(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Misr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Misr {{ mis[0]: {=bool:?}, mis[1]: {=bool:?}, mis[2]: {=bool:?}, mis[3]: {=bool:?}, mis[4]: {=bool:?}, mis[5]: {=bool:?}, mis[6]: {=bool:?}, mis[7]: {=bool:?} }}",
                self.mis(0usize),
                self.mis(1usize),
                self.mis(2usize),
                self.mis(3usize),
                self.mis(4usize),
                self.mis(5usize),
                self.mis(6usize),
                self.mis(7usize)
            )
        }
    }
    #[doc = "LPDMA privileged configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Privcfgr(pub u32);
    impl Privcfgr {
        #[doc = "privileged state of channel x"]
        #[must_use]
        #[inline(always)]
        pub const fn priv_(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "privileged state of channel x"]
        #[inline(always)]
        pub const fn set_priv_(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Privcfgr {
        #[inline(always)]
        fn default() -> Privcfgr {
            Privcfgr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Privcfgr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Privcfgr")
                .field("priv_[0]", &self.priv_(0usize))
                .field("priv_[1]", &self.priv_(1usize))
                .field("priv_[2]", &self.priv_(2usize))
                .field("priv_[3]", &self.priv_(3usize))
                .field("priv_[4]", &self.priv_(4usize))
                .field("priv_[5]", &self.priv_(5usize))
                .field("priv_[6]", &self.priv_(6usize))
                .field("priv_[7]", &self.priv_(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Privcfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Privcfgr {{ priv_[0]: {=bool:?}, priv_[1]: {=bool:?}, priv_[2]: {=bool:?}, priv_[3]: {=bool:?}, priv_[4]: {=bool:?}, priv_[5]: {=bool:?}, priv_[6]: {=bool:?}, priv_[7]: {=bool:?} }}",
                self.priv_(0usize),
                self.priv_(1usize),
                self.priv_(2usize),
                self.priv_(3usize),
                self.priv_(4usize),
                self.priv_(5usize),
                self.priv_(6usize),
                self.priv_(7usize)
            )
        }
    }
    #[doc = "LPDMA configuration lock register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Rcfglockr(pub u32);
    impl Rcfglockr {
        #[doc = "lock the configuration of SECx and PRIVx (channel x), until a global reset"]
        #[must_use]
        #[inline(always)]
        pub const fn lock(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "lock the configuration of SECx and PRIVx (channel x), until a global reset"]
        #[inline(always)]
        pub const fn set_lock(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            self.0 = (self.0 & !(0x01 << offs)) | (((val as u32) & 0x01) << offs);
        }
    }
    impl Default for Rcfglockr {
        #[inline(always)]
        fn default() -> Rcfglockr {
            Rcfglockr(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Rcfglockr {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Rcfglockr")
                .field("lock[0]", &self.lock(0usize))
                .field("lock[1]", &self.lock(1usize))
                .field("lock[2]", &self.lock(2usize))
                .field("lock[3]", &self.lock(3usize))
                .field("lock[4]", &self.lock(4usize))
                .field("lock[5]", &self.lock(5usize))
                .field("lock[6]", &self.lock(6usize))
                .field("lock[7]", &self.lock(7usize))
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Rcfglockr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Rcfglockr {{ lock[0]: {=bool:?}, lock[1]: {=bool:?}, lock[2]: {=bool:?}, lock[3]: {=bool:?}, lock[4]: {=bool:?}, lock[5]: {=bool:?}, lock[6]: {=bool:?}, lock[7]: {=bool:?} }}",
                self.lock(0usize),
                self.lock(1usize),
                self.lock(2usize),
                self.lock(3usize),
                self.lock(4usize),
                self.lock(5usize),
                self.lock(6usize),
                self.lock(7usize)
            )
        }
    }
    #[doc = "LPDMA secure configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Seccfgr(pub u32);
    impl Seccfgr {
        #[doc = "secure state of channel x"]
        #[must_use]
        #[inline(always)]
        pub const fn sec(&self, n: usize) -> bool {
            assert!(n < 8usize);
            let offs = 0usize + n * 1usize;
            let val = (self.0 >> offs) & 0x01;
            val != 0
        }
        #[doc = "secure state of channel x"]
        #[inline(always)]
        pub const fn set_sec(&mut self, n: usize, val: bool) {
            assert!(n < 8usize);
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
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Seccfgr {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Seccfgr {{ sec[0]: {=bool:?}, sec[1]: {=bool:?}, sec[2]: {=bool:?}, sec[3]: {=bool:?}, sec[4]: {=bool:?}, sec[5]: {=bool:?}, sec[6]: {=bool:?}, sec[7]: {=bool:?} }}",
                self.sec(0usize),
                self.sec(1usize),
                self.sec(2usize),
                self.sec(3usize),
                self.sec(4usize),
                self.sec(5usize),
                self.sec(6usize),
                self.sec(7usize)
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Breq {
        #[doc = "the selected hardware request is driven by a peripheral with a hardware request/acknowledge protocol at a single level (LPDMA has no bursts; named Burst for consistency with GPDMA)."]
        Burst = 0x0,
        #[doc = "the selected hardware request is driven by a peripheral with a hardware request/acknowledge protocol at a block level."]
        Block = 0x01,
    }
    impl Breq {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Breq {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Breq {
        #[inline(always)]
        fn from(val: u8) -> Breq {
            Breq::from_bits(val)
        }
    }
    impl From<Breq> for u8 {
        #[inline(always)]
        fn from(val: Breq) -> u8 {
            Breq::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dw {
        #[doc = "byte"]
        Byte = 0x0,
        #[doc = "half-word (2 bytes)"]
        HalfWord = 0x01,
        #[doc = "word (4 bytes)"]
        Word = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Dw {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dw {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dw {
        #[inline(always)]
        fn from(val: u8) -> Dw {
            Dw::from_bits(val)
        }
    }
    impl From<Dw> for u8 {
        #[inline(always)]
        fn from(val: Dw) -> u8 {
            Dw::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lsm {
        #[doc = "channel executed for the full linked-list and completed at the end of the last LLI (CH\\[x\\].LLR = 0). The 16 low-significant bits of the link address are null (LA\\[15:0\\]
= 0) and all the update bits are null (UT1 = UB1 = UT2 = USA = UDA = ULL = 0). Then CH\\[x\\].BR1.BNDT\\[15:0\\]
= 0."]
        RunToCompletion = 0x0,
        #[doc = "channel executed once for the current LLI"]
        LinkStep = 0x01,
    }
    impl Lsm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lsm {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lsm {
        #[inline(always)]
        fn from(val: u8) -> Lsm {
            Lsm::from_bits(val)
        }
    }
    impl From<Lsm> for u8 {
        #[inline(always)]
        fn from(val: Lsm) -> u8 {
            Lsm::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pam {
        #[doc = "If destination is wider: source data is transferred as right aligned, padded with 0s up to the destination data width If source is wider: source data is transferred as right aligned, left-truncated down to the destination data width"]
        ZeroExtendOrLeftTruncate = 0x0,
        #[doc = "If destination is wider: source data is transferred as right aligned, sign extended up to the destination data width If source is wider: source data is transferred as left-aligned, right-truncated down to the destination data width"]
        SignExtendOrRightTruncate = 0x01,
    }
    impl Pam {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pam {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pam {
        #[inline(always)]
        fn from(val: u8) -> Pam {
            Pam::from_bits(val)
        }
    }
    impl From<Pam> for u8 {
        #[inline(always)]
        fn from(val: Pam) -> u8 {
            Pam::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Prio {
        #[doc = "low priority, low weight"]
        LowWithLowWeight = 0x0,
        #[doc = "low priority, mid weight"]
        LowWithMidWeight = 0x01,
        #[doc = "low priority, high weight"]
        LowWithHighWeight = 0x02,
        #[doc = "high priority"]
        High = 0x03,
    }
    impl Prio {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Prio {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Prio {
        #[inline(always)]
        fn from(val: u8) -> Prio {
            Prio::from_bits(val)
        }
    }
    impl From<Prio> for u8 {
        #[inline(always)]
        fn from(val: Prio) -> u8 {
            Prio::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Swreq {
        #[doc = "no software request. The selected hardware request REQSEL is taken into account."]
        Hardware = 0x0,
        #[doc = "software request for a memory-to-memory transfer. The default selected hardware request as per REQSEL is ignored."]
        Software = 0x01,
    }
    impl Swreq {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Swreq {
            unsafe { core::mem::transmute(val & 0x01) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Swreq {
        #[inline(always)]
        fn from(val: u8) -> Swreq {
            Swreq::from_bits(val)
        }
    }
    impl From<Swreq> for u8 {
        #[inline(always)]
        fn from(val: Swreq) -> u8 {
            Swreq::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Tcem {
        #[doc = "at block level (when CH\\[x\\].BR1.BNDT\\[15:0\\]
= 0): the complete (and the half) transfer event is generated at the (respectively half of the) end of a block."]
        EachBlock = 0x0,
        #[doc = "same as 00"]
        EachBlockAlt = 0x01,
        #[doc = "at LLI level: the complete transfer event is generated at the end of the LLI transfer, including the update of the LLI if any. The half transfer event is generated at the half of the LLI data transfer (the LLI data transfer being a block transfer), if any data transfer."]
        EachLinkedListItem = 0x02,
        #[doc = "at channel level: the complete transfer event is generated at the end of the last LLI transfer. The half transfer event is generated at the half of the data transfer of the last LLI. The last LLI updates the link address CH\\[x\\].LLR.LA\\[15:2\\]
to zero and clears all the CH\\[x\\].LLR update bits (UT1, UT2, UB1, USA, UDA and ULL). If the channel transfer is continuous/infinite, no event is generated."]
        LastLinkedListItem = 0x03,
    }
    impl Tcem {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Tcem {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Tcem {
        #[inline(always)]
        fn from(val: u8) -> Tcem {
            Tcem::from_bits(val)
        }
    }
    impl From<Tcem> for u8 {
        #[inline(always)]
        fn from(val: Tcem) -> u8 {
            Tcem::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Trigm {
        #[doc = "at block level: the first single read of each block transfer is conditioned by one hit trigger."]
        Block = 0x0,
        #[doc = "same as 00"]
        BlockAlt = 0x01,
        #[doc = "at link level: a LLI link transfer is conditioned by one hit trigger. The LLI data transfer (if any) is not conditioned."]
        LinkedListItem = 0x02,
        #[doc = "at programmed single level: each programmed single read is conditioned by one hit trigger (LPDMA has no bursts; named Burst for consistency with GPDMA)."]
        Burst = 0x03,
    }
    impl Trigm {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Trigm {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Trigm {
        #[inline(always)]
        fn from(val: u8) -> Trigm {
            Trigm::from_bits(val)
        }
    }
    impl From<Trigm> for u8 {
        #[inline(always)]
        fn from(val: Trigm) -> u8 {
            Trigm::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Trigpol {
        #[doc = "no trigger (masked trigger event)"]
        None = 0x0,
        #[doc = "trigger on the rising edge"]
        RisingEdge = 0x01,
        #[doc = "trigger on the falling edge"]
        FallingEdge = 0x02,
        #[doc = "same as 00"]
        NoneAlt = 0x03,
    }
    impl Trigpol {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Trigpol {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Trigpol {
        #[inline(always)]
        fn from(val: u8) -> Trigpol {
            Trigpol::from_bits(val)
        }
    }
    impl From<Trigpol> for u8 {
        #[inline(always)]
        fn from(val: Trigpol) -> u8 {
            Trigpol::to_bits(val)
        }
    }
}
