#![allow(clippy::missing_safety_doc)]
#![allow(clippy::identity_op)]
#![allow(clippy::unnecessary_cast)]
#![allow(clippy::erasing_op)]

#[doc = "USB OTG core by Synopsys (more docs at <https://www.intel.com/content/www/us/en/programmable/hps/agilex5/index_frames.html>)"]
#[derive(Copy, Clone, Eq, PartialEq)]
pub struct Otg {
    ptr: *mut u8,
}
unsafe impl Send for Otg {}
unsafe impl Sync for Otg {}
impl Otg {
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr as _ }
    }
    #[inline(always)]
    pub const fn as_ptr(&self) -> *mut () {
        self.ptr as _
    }
    #[doc = "Control and status register"]
    #[inline(always)]
    pub const fn gotgctl(self) -> crate::common::Reg<regs::Gotgctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0usize) as _) }
    }
    #[doc = "Interrupt register"]
    #[inline(always)]
    pub const fn gotgint(self) -> crate::common::Reg<regs::Gotgint, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x04usize) as _) }
    }
    #[doc = "AHB configuration register"]
    #[inline(always)]
    pub const fn gahbcfg(self) -> crate::common::Reg<regs::Gahbcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x08usize) as _) }
    }
    #[doc = "USB configuration register"]
    #[inline(always)]
    pub const fn gusbcfg(self) -> crate::common::Reg<regs::Gusbcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0cusize) as _) }
    }
    #[doc = "Reset register"]
    #[inline(always)]
    pub const fn grstctl(self) -> crate::common::Reg<regs::Grstctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x10usize) as _) }
    }
    #[doc = "Core interrupt register"]
    #[inline(always)]
    pub const fn gintsts(self) -> crate::common::Reg<regs::Gintsts, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x14usize) as _) }
    }
    #[doc = "Interrupt mask register"]
    #[inline(always)]
    pub const fn gintmsk(self) -> crate::common::Reg<regs::Gintmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x18usize) as _) }
    }
    #[doc = "Receive status debug read register"]
    #[inline(always)]
    pub const fn grxstsr(self) -> crate::common::Reg<regs::Grxsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1cusize) as _) }
    }
    #[doc = "Status read and pop register"]
    #[inline(always)]
    pub const fn grxstsp(self) -> crate::common::Reg<regs::Grxsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x20usize) as _) }
    }
    #[doc = "Receive FIFO size register"]
    #[inline(always)]
    pub const fn grxfsiz(self) -> crate::common::Reg<regs::Grxfsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x24usize) as _) }
    }
    #[doc = "Endpoint 0 transmit FIFO size register (device mode)"]
    #[inline(always)]
    pub const fn dieptxf0(self) -> crate::common::Reg<regs::Fsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Non-periodic transmit FIFO size register (host mode)"]
    #[inline(always)]
    pub const fn hnptxfsiz(self) -> crate::common::Reg<regs::Fsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x28usize) as _) }
    }
    #[doc = "Non-periodic transmit FIFO/queue status register (host mode)"]
    #[inline(always)]
    pub const fn hnptxsts(self) -> crate::common::Reg<regs::Hnptxsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x2cusize) as _) }
    }
    #[doc = "OTG I2C access register (only listed in the RM0033/RM0090 OTG_HS register map, fields undocumented by ST)"]
    #[inline(always)]
    pub const fn gi2cctl(self) -> crate::common::Reg<regs::Gi2cctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x30usize) as _) }
    }
    #[doc = "General core configuration register, for core_id 0x0000_1xxx (F1/F2/F4 OTG_FS and OTG_HS)"]
    #[inline(always)]
    pub const fn gccfg_v1(self) -> crate::common::Reg<regs::GccfgV1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "General core configuration register, for core_id 0x0000_\\[234\\]xxx and 0x0000_5100 (OTG_FS of F4x2/F4x6/F7/L4/L4+/H7/U5, H7Rx/Sx, H5E/H5F; MP1 OTG_HS)"]
    #[inline(always)]
    pub const fn gccfg_v2(self) -> crate::common::Reg<regs::GccfgV2, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "General core configuration register, for core_id 0x0000_5000, 0x0000_61xx and 0x0000_62xx (OTG_HS of U5, H7Rx/Sx, N6, WBA6, H5E/H5F)"]
    #[inline(always)]
    pub const fn gccfg_v3(self) -> crate::common::Reg<regs::GccfgV3, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x38usize) as _) }
    }
    #[doc = "Core ID register"]
    #[inline(always)]
    pub const fn cid(self) -> crate::common::Reg<regs::Cid, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x3cusize) as _) }
    }
    #[doc = "Synopsis ID Register (undocumented by ST)"]
    #[inline(always)]
    pub const fn snpsid(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x40usize) as _) }
    }
    #[doc = "User HW Config 1 Register (undocumented by ST)"]
    #[inline(always)]
    pub const fn hwcfg1(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x44usize) as _) }
    }
    #[doc = "User HW Config 2 Register (undocumented by ST)"]
    #[inline(always)]
    pub const fn hwcfg2(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x48usize) as _) }
    }
    #[doc = "User HW Config 3 Register (undocumented by ST)"]
    #[inline(always)]
    pub const fn hwcfg3(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x4cusize) as _) }
    }
    #[doc = "User HW Config 4 Register (undocumented by ST)"]
    #[inline(always)]
    pub const fn hwcfg4(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x50usize) as _) }
    }
    #[doc = "OTG core LPM configuration register"]
    #[inline(always)]
    pub const fn glpmcfg(self) -> crate::common::Reg<regs::Glpmcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x54usize) as _) }
    }
    #[doc = "Global PowerDn Register"]
    #[inline(always)]
    pub const fn gpwrdn(self) -> crate::common::Reg<regs::Gpwrdn, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x58usize) as _) }
    }
    #[doc = "Global DFIFO SW Config Register"]
    #[inline(always)]
    pub const fn gdfifocfg(self) -> crate::common::Reg<regs::Gdfifocfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x5cusize) as _) }
    }
    #[doc = "ADP (Attach Detection Protocol) Control Register"]
    #[inline(always)]
    pub const fn adpctl(self) -> crate::common::Reg<regs::Adpctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x60usize) as _) }
    }
    #[doc = "Host periodic transmit FIFO size register"]
    #[inline(always)]
    pub const fn hptxfsiz(self) -> crate::common::Reg<regs::Fsiz, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0100usize) as _) }
    }
    #[doc = "Device IN endpoint transmit FIFO size register"]
    #[inline(always)]
    pub const fn dieptxf(self, n: usize) -> crate::common::Reg<regs::Fsiz, crate::common::RW> {
        assert!(n < 8usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0104usize + n * 4usize) as _) }
    }
    #[doc = "Host configuration register"]
    #[inline(always)]
    pub const fn hcfg(self) -> crate::common::Reg<regs::Hcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0400usize) as _) }
    }
    #[doc = "Host frame interval register"]
    #[inline(always)]
    pub const fn hfir(self) -> crate::common::Reg<regs::Hfir, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0404usize) as _) }
    }
    #[doc = "Host frame number/frame time remaining register"]
    #[inline(always)]
    pub const fn hfnum(self) -> crate::common::Reg<regs::Hfnum, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0408usize) as _) }
    }
    #[doc = "Periodic transmit FIFO/queue status register"]
    #[inline(always)]
    pub const fn hptxsts(self) -> crate::common::Reg<regs::Hptxsts, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0410usize) as _) }
    }
    #[doc = "Host all channels interrupt register"]
    #[inline(always)]
    pub const fn haint(self) -> crate::common::Reg<regs::Haint, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0414usize) as _) }
    }
    #[doc = "Host all channels interrupt mask register"]
    #[inline(always)]
    pub const fn haintmsk(self) -> crate::common::Reg<regs::Haintmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0418usize) as _) }
    }
    #[doc = "Host Frame Scheduling List Register"]
    #[inline(always)]
    pub const fn hflbaddr(self) -> crate::common::Reg<u32, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x041cusize) as _) }
    }
    #[doc = "Host port control and status register"]
    #[inline(always)]
    pub const fn hprt(self) -> crate::common::Reg<regs::Hprt, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0440usize) as _) }
    }
    #[doc = "Host channel characteristics register"]
    #[inline(always)]
    pub const fn hcchar(self, n: usize) -> crate::common::Reg<regs::Hcchar, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0500usize + n * 32usize) as _) }
    }
    #[doc = "Host channel split control register"]
    #[inline(always)]
    pub const fn hcsplt(self, n: usize) -> crate::common::Reg<regs::Hcsplt, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0504usize + n * 32usize) as _) }
    }
    #[doc = "Host channel interrupt register"]
    #[inline(always)]
    pub const fn hcint(self, n: usize) -> crate::common::Reg<regs::Hcint, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0508usize + n * 32usize) as _) }
    }
    #[doc = "Host channel mask register"]
    #[inline(always)]
    pub const fn hcintmsk(self, n: usize) -> crate::common::Reg<regs::Hcintmsk, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x050cusize + n * 32usize) as _) }
    }
    #[doc = "Host channel transfer size register"]
    #[inline(always)]
    pub const fn hctsiz(self, n: usize) -> crate::common::Reg<regs::Hctsiz, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0510usize + n * 32usize) as _) }
    }
    #[doc = "Host channel DMA address register (config for scatter/gather)"]
    #[inline(always)]
    pub const fn hcdma(self, n: usize) -> crate::common::Reg<regs::Hcdma, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0514usize + n * 32usize) as _) }
    }
    #[doc = "Host channel DMA address register (address for current transfer; debug)"]
    #[inline(always)]
    pub const fn hcdmab(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x051cusize + n * 32usize) as _) }
    }
    #[doc = "Device configuration register"]
    #[inline(always)]
    pub const fn dcfg(self) -> crate::common::Reg<regs::Dcfg, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0800usize) as _) }
    }
    #[doc = "Device control register"]
    #[inline(always)]
    pub const fn dctl(self) -> crate::common::Reg<regs::Dctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0804usize) as _) }
    }
    #[doc = "Device status register"]
    #[inline(always)]
    pub const fn dsts(self) -> crate::common::Reg<regs::Dsts, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0808usize) as _) }
    }
    #[doc = "Device IN endpoint common interrupt mask register"]
    #[inline(always)]
    pub const fn diepmsk(self) -> crate::common::Reg<regs::Diepmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0810usize) as _) }
    }
    #[doc = "Device OUT endpoint common interrupt mask register"]
    #[inline(always)]
    pub const fn doepmsk(self) -> crate::common::Reg<regs::Doepmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0814usize) as _) }
    }
    #[doc = "Device all endpoints interrupt register"]
    #[inline(always)]
    pub const fn daint(self) -> crate::common::Reg<regs::Daint, crate::common::R> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0818usize) as _) }
    }
    #[doc = "All endpoints interrupt mask register"]
    #[inline(always)]
    pub const fn daintmsk(self) -> crate::common::Reg<regs::Daintmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x081cusize) as _) }
    }
    #[doc = "Device VBUS discharge time register"]
    #[inline(always)]
    pub const fn dvbusdis(self) -> crate::common::Reg<regs::Dvbusdis, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0828usize) as _) }
    }
    #[doc = "Device VBUS pulsing time register"]
    #[inline(always)]
    pub const fn dvbuspulse(self) -> crate::common::Reg<regs::Dvbuspulse, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x082cusize) as _) }
    }
    #[doc = "Device threshold control register"]
    #[inline(always)]
    pub const fn dthrctl(self) -> crate::common::Reg<regs::Dthrctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0830usize) as _) }
    }
    #[doc = "Device IN endpoint FIFO empty interrupt mask register"]
    #[inline(always)]
    pub const fn diepempmsk(self) -> crate::common::Reg<regs::Diepempmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0834usize) as _) }
    }
    #[doc = "Device each endpoint interrupt register"]
    #[inline(always)]
    pub const fn deachint(self) -> crate::common::Reg<regs::Deachint, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0838usize) as _) }
    }
    #[doc = "Device each endpoint interrupt mask register"]
    #[inline(always)]
    pub const fn deachintmsk(self) -> crate::common::Reg<regs::Deachintmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x083cusize) as _) }
    }
    #[doc = "Device each IN endpoint-1 interrupt mask register"]
    #[inline(always)]
    pub const fn diepeachmsk1(self) -> crate::common::Reg<regs::Diepmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0844usize) as _) }
    }
    #[doc = "Device each OUT endpoint-1 interrupt mask register"]
    #[inline(always)]
    pub const fn doepeachmsk1(self) -> crate::common::Reg<regs::Doepmsk, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0884usize) as _) }
    }
    #[doc = "Device IN endpoint control register"]
    #[inline(always)]
    pub const fn diepctl(self, n: usize) -> crate::common::Reg<regs::Diepctl, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0900usize + n * 32usize) as _) }
    }
    #[doc = "Device IN endpoint interrupt register"]
    #[inline(always)]
    pub const fn diepint(self, n: usize) -> crate::common::Reg<regs::Diepint, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0908usize + n * 32usize) as _) }
    }
    #[doc = "Device IN endpoint transfer size register"]
    #[inline(always)]
    pub const fn dieptsiz(self, n: usize) -> crate::common::Reg<regs::Dieptsiz, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0910usize + n * 32usize) as _) }
    }
    #[doc = "Device IN endpoint DMA address register"]
    #[inline(always)]
    pub const fn diepdma(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0914usize + n * 32usize) as _) }
    }
    #[doc = "Device IN endpoint transmit FIFO status register"]
    #[inline(always)]
    pub const fn dtxfsts(self, n: usize) -> crate::common::Reg<regs::Dtxfsts, crate::common::R> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0918usize + n * 32usize) as _) }
    }
    #[doc = "Device OUT endpoint control register"]
    #[inline(always)]
    pub const fn doepctl(self, n: usize) -> crate::common::Reg<regs::Doepctl, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b00usize + n * 32usize) as _) }
    }
    #[doc = "Device OUT endpoint interrupt register"]
    #[inline(always)]
    pub const fn doepint(self, n: usize) -> crate::common::Reg<regs::Doepint, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b08usize + n * 32usize) as _) }
    }
    #[doc = "Device OUT endpoint transfer size register"]
    #[inline(always)]
    pub const fn doeptsiz(self, n: usize) -> crate::common::Reg<regs::Doeptsiz, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b10usize + n * 32usize) as _) }
    }
    #[doc = "Device OUT endpoint DMA address register"]
    #[inline(always)]
    pub const fn doepdma(self, n: usize) -> crate::common::Reg<u32, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0b14usize + n * 32usize) as _) }
    }
    #[doc = "Power and clock gating control register"]
    #[inline(always)]
    pub const fn pcgcctl(self) -> crate::common::Reg<regs::Pcgcctl, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e00usize) as _) }
    }
    #[doc = "Power and clock gating control register 1"]
    #[inline(always)]
    pub const fn pcgcctl1(self) -> crate::common::Reg<regs::Pcgcctl1, crate::common::RW> {
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x0e04usize) as _) }
    }
    #[doc = "Device endpoint / host channel FIFO register"]
    #[inline(always)]
    pub const fn fifo(self, n: usize) -> crate::common::Reg<regs::Fifo, crate::common::RW> {
        assert!(n < 16usize);
        unsafe { crate::common::Reg::from_ptr(self.ptr.wrapping_add(0x1000usize + n * 4096usize) as _) }
    }
}
pub mod regs {
    #[doc = "ADP (Attach Detection Protocol) Control Register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Adpctl(pub u32);
    impl Adpctl {
        #[doc = "Probe discharge time (TADP_DSCHG): 0: 4 ms, 1: 8 ms, 2: 16 ms, 3: 32 ms"]
        #[must_use]
        #[inline(always)]
        pub const fn prb_dschg(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x03;
            val as u8
        }
        #[doc = "Probe discharge time (TADP_DSCHG): 0: 4 ms, 1: 8 ms, 2: 16 ms, 3: 32 ms"]
        #[inline(always)]
        pub const fn set_prb_dschg(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val as u32) & 0x03) << 0usize);
        }
        #[doc = "Probe delta (RTIM resolution): 0: 1 cycle, 1: 2 cycles, 2: 3 cycles, 3: 4 cycles of 32 kHz"]
        #[must_use]
        #[inline(always)]
        pub const fn prb_delta(&self) -> u8 {
            let val = (self.0 >> 2usize) & 0x03;
            val as u8
        }
        #[doc = "Probe delta (RTIM resolution): 0: 1 cycle, 1: 2 cycles, 2: 3 cycles, 3: 4 cycles of 32 kHz"]
        #[inline(always)]
        pub const fn set_prb_delta(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 2usize)) | (((val as u32) & 0x03) << 2usize);
        }
        #[doc = "Probe period (TADP_PRD): 0: 0.625-0.925 s, 1: 1.25-1.85 s, 2: 1.9-2.6 s"]
        #[must_use]
        #[inline(always)]
        pub const fn prb_per(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x03;
            val as u8
        }
        #[doc = "Probe period (TADP_PRD): 0: 0.625-0.925 s, 1: 1.25-1.85 s, 2: 1.9-2.6 s"]
        #[inline(always)]
        pub const fn set_prb_per(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 4usize)) | (((val as u32) & 0x03) << 4usize);
        }
        #[doc = "Ramp time, in 32 kHz clock cycles (value + 1)"]
        #[must_use]
        #[inline(always)]
        pub const fn rtim(&self) -> u16 {
            let val = (self.0 >> 6usize) & 0x07ff;
            val as u16
        }
        #[doc = "Ramp time, in 32 kHz clock cycles (value + 1)"]
        #[inline(always)]
        pub const fn set_rtim(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 6usize)) | (((val as u32) & 0x07ff) << 6usize);
        }
        #[doc = "Enable Probe"]
        #[must_use]
        #[inline(always)]
        pub const fn enaprb(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Enable Probe"]
        #[inline(always)]
        pub const fn set_enaprb(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Enable Sense"]
        #[must_use]
        #[inline(always)]
        pub const fn enasns(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable Sense"]
        #[inline(always)]
        pub const fn set_enasns(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "ADP Reset"]
        #[must_use]
        #[inline(always)]
        pub const fn adpres(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "ADP Reset"]
        #[inline(always)]
        pub const fn set_adpres(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "ADP Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn adpen(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "ADP Enable"]
        #[inline(always)]
        pub const fn set_adpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "ADP probe interrupt flag"]
        #[must_use]
        #[inline(always)]
        pub const fn adp_prb_int(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "ADP probe interrupt flag"]
        #[inline(always)]
        pub const fn set_adp_prb_int(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "ADP sense interrupt flag"]
        #[must_use]
        #[inline(always)]
        pub const fn adp_sns_int(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "ADP sense interrupt flag"]
        #[inline(always)]
        pub const fn set_adp_sns_int(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "ADP timeout interrupt flag"]
        #[must_use]
        #[inline(always)]
        pub const fn adp_tmout_int(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "ADP timeout interrupt flag"]
        #[inline(always)]
        pub const fn set_adp_tmout_int(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "ADP Probe Interrupt Mask"]
        #[must_use]
        #[inline(always)]
        pub const fn adp_prb_msk(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "ADP Probe Interrupt Mask"]
        #[inline(always)]
        pub const fn set_adp_prb_msk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "ADP sense interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn adp_sns_msk(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "ADP sense interrupt mask"]
        #[inline(always)]
        pub const fn set_adp_sns_msk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "ADP Timeout Interrupt Mask"]
        #[must_use]
        #[inline(always)]
        pub const fn adp_tmout_msk(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "ADP Timeout Interrupt Mask"]
        #[inline(always)]
        pub const fn set_adp_tmout_msk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "Access Request"]
        #[must_use]
        #[inline(always)]
        pub const fn ar(&self) -> super::vals::Ar {
            let val = (self.0 >> 27usize) & 0x03;
            super::vals::Ar::from_bits(val as u8)
        }
        #[doc = "Access Request"]
        #[inline(always)]
        pub const fn set_ar(&mut self, val: super::vals::Ar) {
            self.0 = (self.0 & !(0x03 << 27usize)) | (((val.to_bits() as u32) & 0x03) << 27usize);
        }
    }
    impl Default for Adpctl {
        #[inline(always)]
        fn default() -> Adpctl {
            Adpctl(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Adpctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Adpctl")
                .field("prb_dschg", &self.prb_dschg())
                .field("prb_delta", &self.prb_delta())
                .field("prb_per", &self.prb_per())
                .field("rtim", &self.rtim())
                .field("enaprb", &self.enaprb())
                .field("enasns", &self.enasns())
                .field("adpres", &self.adpres())
                .field("adpen", &self.adpen())
                .field("adp_prb_int", &self.adp_prb_int())
                .field("adp_sns_int", &self.adp_sns_int())
                .field("adp_tmout_int", &self.adp_tmout_int())
                .field("adp_prb_msk", &self.adp_prb_msk())
                .field("adp_sns_msk", &self.adp_sns_msk())
                .field("adp_tmout_msk", &self.adp_tmout_msk())
                .field("ar", &self.ar())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Adpctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Adpctl {{ prb_dschg: {=u8:?}, prb_delta: {=u8:?}, prb_per: {=u8:?}, rtim: {=u16:?}, enaprb: {=bool:?}, enasns: {=bool:?}, adpres: {=bool:?}, adpen: {=bool:?}, adp_prb_int: {=bool:?}, adp_sns_int: {=bool:?}, adp_tmout_int: {=bool:?}, adp_prb_msk: {=bool:?}, adp_sns_msk: {=bool:?}, adp_tmout_msk: {=bool:?}, ar: {:?} }}",
                self.prb_dschg(),
                self.prb_delta(),
                self.prb_per(),
                self.rtim(),
                self.enaprb(),
                self.enasns(),
                self.adpres(),
                self.adpen(),
                self.adp_prb_int(),
                self.adp_sns_int(),
                self.adp_tmout_int(),
                self.adp_prb_msk(),
                self.adp_sns_msk(),
                self.adp_tmout_msk(),
                self.ar()
            )
        }
    }
    #[doc = "Core ID register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Cid(pub u32);
    impl Cid {
        #[doc = "Product ID field"]
        #[must_use]
        #[inline(always)]
        pub const fn product_id(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Product ID field"]
        #[inline(always)]
        pub const fn set_product_id(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Cid {
        #[inline(always)]
        fn default() -> Cid {
            Cid(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Cid {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Cid").field("product_id", &self.product_id()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Cid {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Cid {{ product_id: {=u32:?} }}", self.product_id())
        }
    }
    #[doc = "Device all endpoints interrupt register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Daint(pub u32);
    impl Daint {
        #[doc = "IN endpoint interrupt bits"]
        #[must_use]
        #[inline(always)]
        pub const fn iepint(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "IN endpoint interrupt bits"]
        #[inline(always)]
        pub const fn set_iepint(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "OUT endpoint interrupt bits"]
        #[must_use]
        #[inline(always)]
        pub const fn oepint(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "OUT endpoint interrupt bits"]
        #[inline(always)]
        pub const fn set_oepint(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Daint {
        #[inline(always)]
        fn default() -> Daint {
            Daint(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Daint {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Daint")
                .field("iepint", &self.iepint())
                .field("oepint", &self.oepint())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Daint {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Daint {{ iepint: {=u16:?}, oepint: {=u16:?} }}",
                self.iepint(),
                self.oepint()
            )
        }
    }
    #[doc = "All endpoints interrupt mask register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Daintmsk(pub u32);
    impl Daintmsk {
        #[doc = "IN EP interrupt mask bits"]
        #[must_use]
        #[inline(always)]
        pub const fn iepm(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "IN EP interrupt mask bits"]
        #[inline(always)]
        pub const fn set_iepm(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "OUT EP interrupt mask bits"]
        #[must_use]
        #[inline(always)]
        pub const fn oepm(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "OUT EP interrupt mask bits"]
        #[inline(always)]
        pub const fn set_oepm(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Daintmsk {
        #[inline(always)]
        fn default() -> Daintmsk {
            Daintmsk(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Daintmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Daintmsk")
                .field("iepm", &self.iepm())
                .field("oepm", &self.oepm())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Daintmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Daintmsk {{ iepm: {=u16:?}, oepm: {=u16:?} }}",
                self.iepm(),
                self.oepm()
            )
        }
    }
    #[doc = "Device configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dcfg(pub u32);
    impl Dcfg {
        #[doc = "Device speed"]
        #[must_use]
        #[inline(always)]
        pub const fn dspd(&self) -> super::vals::Dspd {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Dspd::from_bits(val as u8)
        }
        #[doc = "Device speed"]
        #[inline(always)]
        pub const fn set_dspd(&mut self, val: super::vals::Dspd) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "Non-zero-length status OUT handshake"]
        #[must_use]
        #[inline(always)]
        pub const fn nzlsohsk(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Non-zero-length status OUT handshake"]
        #[inline(always)]
        pub const fn set_nzlsohsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Device address"]
        #[must_use]
        #[inline(always)]
        pub const fn dad(&self) -> u8 {
            let val = (self.0 >> 4usize) & 0x7f;
            val as u8
        }
        #[doc = "Device address"]
        #[inline(always)]
        pub const fn set_dad(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 4usize)) | (((val as u32) & 0x7f) << 4usize);
        }
        #[doc = "Periodic frame interval"]
        #[must_use]
        #[inline(always)]
        pub const fn pfivl(&self) -> super::vals::Pfivl {
            let val = (self.0 >> 11usize) & 0x03;
            super::vals::Pfivl::from_bits(val as u8)
        }
        #[doc = "Periodic frame interval"]
        #[inline(always)]
        pub const fn set_pfivl(&mut self, val: super::vals::Pfivl) {
            self.0 = (self.0 & !(0x03 << 11usize)) | (((val.to_bits() as u32) & 0x03) << 11usize);
        }
        #[doc = "Transceiver delay"]
        #[must_use]
        #[inline(always)]
        pub const fn xcvrdly(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Transceiver delay"]
        #[inline(always)]
        pub const fn set_xcvrdly(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Erratic error interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn erratim(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Erratic error interrupt mask"]
        #[inline(always)]
        pub const fn set_erratim(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Enable scatter/gather DMA in device mode (only on H7)"]
        #[must_use]
        #[inline(always)]
        pub const fn descdma(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Enable scatter/gather DMA in device mode (only on H7)"]
        #[inline(always)]
        pub const fn set_descdma(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Periodic schedule interval (OTG_HS only)"]
        #[must_use]
        #[inline(always)]
        pub const fn perschivl(&self) -> super::vals::Perschivl {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Perschivl::from_bits(val as u8)
        }
        #[doc = "Periodic schedule interval (OTG_HS only)"]
        #[inline(always)]
        pub const fn set_perschivl(&mut self, val: super::vals::Perschivl) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
    }
    impl Default for Dcfg {
        #[inline(always)]
        fn default() -> Dcfg {
            Dcfg(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dcfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dcfg")
                .field("dspd", &self.dspd())
                .field("nzlsohsk", &self.nzlsohsk())
                .field("dad", &self.dad())
                .field("pfivl", &self.pfivl())
                .field("xcvrdly", &self.xcvrdly())
                .field("erratim", &self.erratim())
                .field("descdma", &self.descdma())
                .field("perschivl", &self.perschivl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dcfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dcfg {{ dspd: {:?}, nzlsohsk: {=bool:?}, dad: {=u8:?}, pfivl: {:?}, xcvrdly: {=bool:?}, erratim: {=bool:?}, descdma: {=bool:?}, perschivl: {:?} }}",
                self.dspd(),
                self.nzlsohsk(),
                self.dad(),
                self.pfivl(),
                self.xcvrdly(),
                self.erratim(),
                self.descdma(),
                self.perschivl()
            )
        }
    }
    #[doc = "Device control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dctl(pub u32);
    impl Dctl {
        #[doc = "Remote wakeup signaling"]
        #[must_use]
        #[inline(always)]
        pub const fn rwusig(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Remote wakeup signaling"]
        #[inline(always)]
        pub const fn set_rwusig(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Soft disconnect"]
        #[must_use]
        #[inline(always)]
        pub const fn sdis(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Soft disconnect"]
        #[inline(always)]
        pub const fn set_sdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Global IN NAK status"]
        #[must_use]
        #[inline(always)]
        pub const fn ginsts(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Global IN NAK status"]
        #[inline(always)]
        pub const fn set_ginsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Global OUT NAK status"]
        #[must_use]
        #[inline(always)]
        pub const fn gonsts(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Global OUT NAK status"]
        #[inline(always)]
        pub const fn set_gonsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Test control"]
        #[must_use]
        #[inline(always)]
        pub const fn tctl(&self) -> super::vals::Tctl {
            let val = (self.0 >> 4usize) & 0x07;
            super::vals::Tctl::from_bits(val as u8)
        }
        #[doc = "Test control"]
        #[inline(always)]
        pub const fn set_tctl(&mut self, val: super::vals::Tctl) {
            self.0 = (self.0 & !(0x07 << 4usize)) | (((val.to_bits() as u32) & 0x07) << 4usize);
        }
        #[doc = "Set global IN NAK"]
        #[must_use]
        #[inline(always)]
        pub const fn sginak(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Set global IN NAK"]
        #[inline(always)]
        pub const fn set_sginak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Clear global IN NAK"]
        #[must_use]
        #[inline(always)]
        pub const fn cginak(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Clear global IN NAK"]
        #[inline(always)]
        pub const fn set_cginak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Set global OUT NAK"]
        #[must_use]
        #[inline(always)]
        pub const fn sgonak(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Set global OUT NAK"]
        #[inline(always)]
        pub const fn set_sgonak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Clear global OUT NAK"]
        #[must_use]
        #[inline(always)]
        pub const fn cgonak(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Clear global OUT NAK"]
        #[inline(always)]
        pub const fn set_cgonak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Power-on programming done"]
        #[must_use]
        #[inline(always)]
        pub const fn poprgdne(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Power-on programming done"]
        #[inline(always)]
        pub const fn set_poprgdne(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Enable continue on BNA (only on H7)"]
        #[must_use]
        #[inline(always)]
        pub const fn encontonbna(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Enable continue on BNA (only on H7)"]
        #[inline(always)]
        pub const fn set_encontonbna(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Deep sleep BESL reject. Not available on F1/F2/F4."]
        #[must_use]
        #[inline(always)]
        pub const fn dsbeslrjct(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Deep sleep BESL reject. Not available on F1/F2/F4."]
        #[inline(always)]
        pub const fn set_dsbeslrjct(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
    }
    impl Default for Dctl {
        #[inline(always)]
        fn default() -> Dctl {
            Dctl(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dctl")
                .field("rwusig", &self.rwusig())
                .field("sdis", &self.sdis())
                .field("ginsts", &self.ginsts())
                .field("gonsts", &self.gonsts())
                .field("tctl", &self.tctl())
                .field("sginak", &self.sginak())
                .field("cginak", &self.cginak())
                .field("sgonak", &self.sgonak())
                .field("cgonak", &self.cgonak())
                .field("poprgdne", &self.poprgdne())
                .field("encontonbna", &self.encontonbna())
                .field("dsbeslrjct", &self.dsbeslrjct())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dctl {{ rwusig: {=bool:?}, sdis: {=bool:?}, ginsts: {=bool:?}, gonsts: {=bool:?}, tctl: {:?}, sginak: {=bool:?}, cginak: {=bool:?}, sgonak: {=bool:?}, cgonak: {=bool:?}, poprgdne: {=bool:?}, encontonbna: {=bool:?}, dsbeslrjct: {=bool:?} }}",
                self.rwusig(),
                self.sdis(),
                self.ginsts(),
                self.gonsts(),
                self.tctl(),
                self.sginak(),
                self.cginak(),
                self.sgonak(),
                self.cgonak(),
                self.poprgdne(),
                self.encontonbna(),
                self.dsbeslrjct()
            )
        }
    }
    #[doc = "Device each endpoint interrupt register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Deachint(pub u32);
    impl Deachint {
        #[doc = "IN endpoint 1 interrupt bit"]
        #[must_use]
        #[inline(always)]
        pub const fn iep1int(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "IN endpoint 1 interrupt bit"]
        #[inline(always)]
        pub const fn set_iep1int(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "OUT endpoint 1 interrupt bit"]
        #[must_use]
        #[inline(always)]
        pub const fn oep1int(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "OUT endpoint 1 interrupt bit"]
        #[inline(always)]
        pub const fn set_oep1int(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
    }
    impl Default for Deachint {
        #[inline(always)]
        fn default() -> Deachint {
            Deachint(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Deachint {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Deachint")
                .field("iep1int", &self.iep1int())
                .field("oep1int", &self.oep1int())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Deachint {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Deachint {{ iep1int: {=bool:?}, oep1int: {=bool:?} }}",
                self.iep1int(),
                self.oep1int()
            )
        }
    }
    #[doc = "Device each endpoint interrupt mask register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Deachintmsk(pub u32);
    impl Deachintmsk {
        #[doc = "IN endpoint 1 interrupt mask bit"]
        #[must_use]
        #[inline(always)]
        pub const fn iep1intm(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "IN endpoint 1 interrupt mask bit"]
        #[inline(always)]
        pub const fn set_iep1intm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "OUT endpoint 1 interrupt mask bit"]
        #[must_use]
        #[inline(always)]
        pub const fn oep1intm(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "OUT endpoint 1 interrupt mask bit"]
        #[inline(always)]
        pub const fn set_oep1intm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
    }
    impl Default for Deachintmsk {
        #[inline(always)]
        fn default() -> Deachintmsk {
            Deachintmsk(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Deachintmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Deachintmsk")
                .field("iep1intm", &self.iep1intm())
                .field("oep1intm", &self.oep1intm())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Deachintmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Deachintmsk {{ iep1intm: {=bool:?}, oep1intm: {=bool:?} }}",
                self.iep1intm(),
                self.oep1intm()
            )
        }
    }
    #[doc = "Device endpoint control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diepctl(pub u32);
    impl Diepctl {
        #[doc = "MPSIZ"]
        #[must_use]
        #[inline(always)]
        pub const fn mpsiz(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "MPSIZ"]
        #[inline(always)]
        pub const fn set_mpsiz(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "USBAEP"]
        #[must_use]
        #[inline(always)]
        pub const fn usbaep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USBAEP"]
        #[inline(always)]
        pub const fn set_usbaep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "EONUM/DPID"]
        #[must_use]
        #[inline(always)]
        pub const fn eonum_dpid(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "EONUM/DPID"]
        #[inline(always)]
        pub const fn set_eonum_dpid(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "NAKSTS"]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAKSTS"]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "EPTYP"]
        #[must_use]
        #[inline(always)]
        pub const fn eptyp(&self) -> super::vals::Eptyp {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Eptyp::from_bits(val as u8)
        }
        #[doc = "EPTYP"]
        #[inline(always)]
        pub const fn set_eptyp(&mut self, val: super::vals::Eptyp) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "STALL"]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "STALL"]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "TXFNUM"]
        #[must_use]
        #[inline(always)]
        pub const fn txfnum(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x0f;
            val as u8
        }
        #[doc = "TXFNUM"]
        #[inline(always)]
        pub const fn set_txfnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 22usize)) | (((val as u32) & 0x0f) << 22usize);
        }
        #[doc = "CNAK"]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "CNAK"]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "SNAK"]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "SNAK"]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "SD0PID/SEVNFRM"]
        #[must_use]
        #[inline(always)]
        pub const fn sd0pid_sevnfrm(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "SD0PID/SEVNFRM"]
        #[inline(always)]
        pub const fn set_sd0pid_sevnfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "SODDFRM/SD1PID"]
        #[must_use]
        #[inline(always)]
        pub const fn soddfrm_sd1pid(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "SODDFRM/SD1PID"]
        #[inline(always)]
        pub const fn set_soddfrm_sd1pid(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "EPDIS"]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "EPDIS"]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "EPENA"]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "EPENA"]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Diepctl {
        #[inline(always)]
        fn default() -> Diepctl {
            Diepctl(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Diepctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diepctl")
                .field("mpsiz", &self.mpsiz())
                .field("usbaep", &self.usbaep())
                .field("eonum_dpid", &self.eonum_dpid())
                .field("naksts", &self.naksts())
                .field("eptyp", &self.eptyp())
                .field("stall", &self.stall())
                .field("txfnum", &self.txfnum())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("sd0pid_sevnfrm", &self.sd0pid_sevnfrm())
                .field("soddfrm_sd1pid", &self.soddfrm_sd1pid())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diepctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diepctl {{ mpsiz: {=u16:?}, usbaep: {=bool:?}, eonum_dpid: {=bool:?}, naksts: {=bool:?}, eptyp: {:?}, stall: {=bool:?}, txfnum: {=u8:?}, cnak: {=bool:?}, snak: {=bool:?}, sd0pid_sevnfrm: {=bool:?}, soddfrm_sd1pid: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mpsiz(),
                self.usbaep(),
                self.eonum_dpid(),
                self.naksts(),
                self.eptyp(),
                self.stall(),
                self.txfnum(),
                self.cnak(),
                self.snak(),
                self.sd0pid_sevnfrm(),
                self.soddfrm_sd1pid(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device IN endpoint FIFO empty interrupt mask register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diepempmsk(pub u32);
    impl Diepempmsk {
        #[doc = "IN EP Tx FIFO empty interrupt mask bits"]
        #[must_use]
        #[inline(always)]
        pub const fn ineptxfem(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "IN EP Tx FIFO empty interrupt mask bits"]
        #[inline(always)]
        pub const fn set_ineptxfem(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Diepempmsk {
        #[inline(always)]
        fn default() -> Diepempmsk {
            Diepempmsk(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Diepempmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diepempmsk")
                .field("ineptxfem", &self.ineptxfem())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diepempmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Diepempmsk {{ ineptxfem: {=u16:?} }}", self.ineptxfem())
        }
    }
    #[doc = "Device endpoint interrupt register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diepint(pub u32);
    impl Diepint {
        #[doc = "XFRC"]
        #[must_use]
        #[inline(always)]
        pub const fn xfrc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "XFRC"]
        #[inline(always)]
        pub const fn set_xfrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "EPDISD"]
        #[must_use]
        #[inline(always)]
        pub const fn epdisd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "EPDISD"]
        #[inline(always)]
        pub const fn set_epdisd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB error"]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB error"]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "TOC"]
        #[must_use]
        #[inline(always)]
        pub const fn toc(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "TOC"]
        #[inline(always)]
        pub const fn set_toc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "ITTXFE"]
        #[must_use]
        #[inline(always)]
        pub const fn ittxfe(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "ITTXFE"]
        #[inline(always)]
        pub const fn set_ittxfe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IN token received with EP mismatch"]
        #[must_use]
        #[inline(always)]
        pub const fn inepnm(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "IN token received with EP mismatch"]
        #[inline(always)]
        pub const fn set_inepnm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "INEPNE"]
        #[must_use]
        #[inline(always)]
        pub const fn inepne(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "INEPNE"]
        #[inline(always)]
        pub const fn set_inepne(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "TXFE"]
        #[must_use]
        #[inline(always)]
        pub const fn txfe(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "TXFE"]
        #[inline(always)]
        pub const fn set_txfe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Transmit FIFO underrun"]
        #[must_use]
        #[inline(always)]
        pub const fn txfifoudrn(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Transmit FIFO underrun"]
        #[inline(always)]
        pub const fn set_txfifoudrn(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Buffer not available interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn bna(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Buffer not available interrupt"]
        #[inline(always)]
        pub const fn set_bna(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Packet dropped status"]
        #[must_use]
        #[inline(always)]
        pub const fn pktdrpsts(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Packet dropped status"]
        #[inline(always)]
        pub const fn set_pktdrpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "NAK input"]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK input"]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Diepint {
        #[inline(always)]
        fn default() -> Diepint {
            Diepint(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Diepint {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diepint")
                .field("xfrc", &self.xfrc())
                .field("epdisd", &self.epdisd())
                .field("ahberr", &self.ahberr())
                .field("toc", &self.toc())
                .field("ittxfe", &self.ittxfe())
                .field("inepnm", &self.inepnm())
                .field("inepne", &self.inepne())
                .field("txfe", &self.txfe())
                .field("txfifoudrn", &self.txfifoudrn())
                .field("bna", &self.bna())
                .field("pktdrpsts", &self.pktdrpsts())
                .field("nak", &self.nak())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diepint {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diepint {{ xfrc: {=bool:?}, epdisd: {=bool:?}, ahberr: {=bool:?}, toc: {=bool:?}, ittxfe: {=bool:?}, inepnm: {=bool:?}, inepne: {=bool:?}, txfe: {=bool:?}, txfifoudrn: {=bool:?}, bna: {=bool:?}, pktdrpsts: {=bool:?}, nak: {=bool:?} }}",
                self.xfrc(),
                self.epdisd(),
                self.ahberr(),
                self.toc(),
                self.ittxfe(),
                self.inepnm(),
                self.inepne(),
                self.txfe(),
                self.txfifoudrn(),
                self.bna(),
                self.pktdrpsts(),
                self.nak()
            )
        }
    }
    #[doc = "Device IN endpoint common interrupt mask register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Diepmsk(pub u32);
    impl Diepmsk {
        #[doc = "Transfer completed interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn xfrcm(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer completed interrupt mask"]
        #[inline(always)]
        pub const fn set_xfrcm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint disabled interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn epdm(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint disabled interrupt mask"]
        #[inline(always)]
        pub const fn set_epdm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB error mask"]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrm(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB error mask"]
        #[inline(always)]
        pub const fn set_ahberrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Timeout condition mask (Non-isochronous endpoints)"]
        #[must_use]
        #[inline(always)]
        pub const fn tom(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Timeout condition mask (Non-isochronous endpoints)"]
        #[inline(always)]
        pub const fn set_tom(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "IN token received when TxFIFO empty mask"]
        #[must_use]
        #[inline(always)]
        pub const fn ittxfemsk(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "IN token received when TxFIFO empty mask"]
        #[inline(always)]
        pub const fn set_ittxfemsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "IN token received with EP mismatch mask"]
        #[must_use]
        #[inline(always)]
        pub const fn inepnmm(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "IN token received with EP mismatch mask"]
        #[inline(always)]
        pub const fn set_inepnmm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "IN endpoint NAK effective mask"]
        #[must_use]
        #[inline(always)]
        pub const fn inepnem(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "IN endpoint NAK effective mask"]
        #[inline(always)]
        pub const fn set_inepnem(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "FIFO underrun mask"]
        #[must_use]
        #[inline(always)]
        pub const fn txfurm(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "FIFO underrun mask"]
        #[inline(always)]
        pub const fn set_txfurm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "BNA interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn bnam(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "BNA interrupt mask"]
        #[inline(always)]
        pub const fn set_bnam(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "NAK interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn nakm(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK interrupt mask"]
        #[inline(always)]
        pub const fn set_nakm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Diepmsk {
        #[inline(always)]
        fn default() -> Diepmsk {
            Diepmsk(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Diepmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Diepmsk")
                .field("xfrcm", &self.xfrcm())
                .field("epdm", &self.epdm())
                .field("ahberrm", &self.ahberrm())
                .field("tom", &self.tom())
                .field("ittxfemsk", &self.ittxfemsk())
                .field("inepnmm", &self.inepnmm())
                .field("inepnem", &self.inepnem())
                .field("txfurm", &self.txfurm())
                .field("bnam", &self.bnam())
                .field("nakm", &self.nakm())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Diepmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Diepmsk {{ xfrcm: {=bool:?}, epdm: {=bool:?}, ahberrm: {=bool:?}, tom: {=bool:?}, ittxfemsk: {=bool:?}, inepnmm: {=bool:?}, inepnem: {=bool:?}, txfurm: {=bool:?}, bnam: {=bool:?}, nakm: {=bool:?} }}",
                self.xfrcm(),
                self.epdm(),
                self.ahberrm(),
                self.tom(),
                self.ittxfemsk(),
                self.inepnmm(),
                self.inepnem(),
                self.txfurm(),
                self.bnam(),
                self.nakm()
            )
        }
    }
    #[doc = "Device endpoint transfer size register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dieptsiz(pub u32);
    impl Dieptsiz {
        #[doc = "Transfer size"]
        #[must_use]
        #[inline(always)]
        pub const fn xfrsiz(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer size"]
        #[inline(always)]
        pub const fn set_xfrsiz(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet count"]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet count"]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Multi count"]
        #[must_use]
        #[inline(always)]
        pub const fn mcnt(&self) -> u8 {
            let val = (self.0 >> 29usize) & 0x03;
            val as u8
        }
        #[doc = "Multi count"]
        #[inline(always)]
        pub const fn set_mcnt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Dieptsiz {
        #[inline(always)]
        fn default() -> Dieptsiz {
            Dieptsiz(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dieptsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dieptsiz")
                .field("xfrsiz", &self.xfrsiz())
                .field("pktcnt", &self.pktcnt())
                .field("mcnt", &self.mcnt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dieptsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dieptsiz {{ xfrsiz: {=u32:?}, pktcnt: {=u16:?}, mcnt: {=u8:?} }}",
                self.xfrsiz(),
                self.pktcnt(),
                self.mcnt()
            )
        }
    }
    #[doc = "Device endpoint control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doepctl(pub u32);
    impl Doepctl {
        #[doc = "MPSIZ"]
        #[must_use]
        #[inline(always)]
        pub const fn mpsiz(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "MPSIZ"]
        #[inline(always)]
        pub const fn set_mpsiz(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "USBAEP"]
        #[must_use]
        #[inline(always)]
        pub const fn usbaep(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "USBAEP"]
        #[inline(always)]
        pub const fn set_usbaep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "EONUM/DPID"]
        #[must_use]
        #[inline(always)]
        pub const fn eonum_dpid(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "EONUM/DPID"]
        #[inline(always)]
        pub const fn set_eonum_dpid(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "NAKSTS"]
        #[must_use]
        #[inline(always)]
        pub const fn naksts(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "NAKSTS"]
        #[inline(always)]
        pub const fn set_naksts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "EPTYP"]
        #[must_use]
        #[inline(always)]
        pub const fn eptyp(&self) -> super::vals::Eptyp {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Eptyp::from_bits(val as u8)
        }
        #[doc = "EPTYP"]
        #[inline(always)]
        pub const fn set_eptyp(&mut self, val: super::vals::Eptyp) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "SNPM"]
        #[must_use]
        #[inline(always)]
        pub const fn snpm(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "SNPM"]
        #[inline(always)]
        pub const fn set_snpm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "STALL"]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "STALL"]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "CNAK"]
        #[must_use]
        #[inline(always)]
        pub const fn cnak(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "CNAK"]
        #[inline(always)]
        pub const fn set_cnak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "SNAK"]
        #[must_use]
        #[inline(always)]
        pub const fn snak(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "SNAK"]
        #[inline(always)]
        pub const fn set_snak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "SD0PID/SEVNFRM"]
        #[must_use]
        #[inline(always)]
        pub const fn sd0pid_sevnfrm(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "SD0PID/SEVNFRM"]
        #[inline(always)]
        pub const fn set_sd0pid_sevnfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "SODDFRM"]
        #[must_use]
        #[inline(always)]
        pub const fn soddfrm_sd1pid(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "SODDFRM"]
        #[inline(always)]
        pub const fn set_soddfrm_sd1pid(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "EPDIS"]
        #[must_use]
        #[inline(always)]
        pub const fn epdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "EPDIS"]
        #[inline(always)]
        pub const fn set_epdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "EPENA"]
        #[must_use]
        #[inline(always)]
        pub const fn epena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "EPENA"]
        #[inline(always)]
        pub const fn set_epena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Doepctl {
        #[inline(always)]
        fn default() -> Doepctl {
            Doepctl(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Doepctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doepctl")
                .field("mpsiz", &self.mpsiz())
                .field("usbaep", &self.usbaep())
                .field("eonum_dpid", &self.eonum_dpid())
                .field("naksts", &self.naksts())
                .field("eptyp", &self.eptyp())
                .field("snpm", &self.snpm())
                .field("stall", &self.stall())
                .field("cnak", &self.cnak())
                .field("snak", &self.snak())
                .field("sd0pid_sevnfrm", &self.sd0pid_sevnfrm())
                .field("soddfrm_sd1pid", &self.soddfrm_sd1pid())
                .field("epdis", &self.epdis())
                .field("epena", &self.epena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doepctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doepctl {{ mpsiz: {=u16:?}, usbaep: {=bool:?}, eonum_dpid: {=bool:?}, naksts: {=bool:?}, eptyp: {:?}, snpm: {=bool:?}, stall: {=bool:?}, cnak: {=bool:?}, snak: {=bool:?}, sd0pid_sevnfrm: {=bool:?}, soddfrm_sd1pid: {=bool:?}, epdis: {=bool:?}, epena: {=bool:?} }}",
                self.mpsiz(),
                self.usbaep(),
                self.eonum_dpid(),
                self.naksts(),
                self.eptyp(),
                self.snpm(),
                self.stall(),
                self.cnak(),
                self.snak(),
                self.sd0pid_sevnfrm(),
                self.soddfrm_sd1pid(),
                self.epdis(),
                self.epena()
            )
        }
    }
    #[doc = "Device endpoint interrupt register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doepint(pub u32);
    impl Doepint {
        #[doc = "XFRC"]
        #[must_use]
        #[inline(always)]
        pub const fn xfrc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "XFRC"]
        #[inline(always)]
        pub const fn set_xfrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "EPDISD"]
        #[must_use]
        #[inline(always)]
        pub const fn epdisd(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "EPDISD"]
        #[inline(always)]
        pub const fn set_epdisd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB error"]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB error"]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STUP"]
        #[must_use]
        #[inline(always)]
        pub const fn stup(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STUP"]
        #[inline(always)]
        pub const fn set_stup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "OTEPDIS"]
        #[must_use]
        #[inline(always)]
        pub const fn otepdis(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "OTEPDIS"]
        #[inline(always)]
        pub const fn set_otepdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Status phase received for control write"]
        #[must_use]
        #[inline(always)]
        pub const fn stsphsrx(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Status phase received for control write"]
        #[inline(always)]
        pub const fn set_stsphsrx(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "B2BSTUP"]
        #[must_use]
        #[inline(always)]
        pub const fn b2bstup(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "B2BSTUP"]
        #[inline(always)]
        pub const fn set_b2bstup(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "OUT packet error"]
        #[must_use]
        #[inline(always)]
        pub const fn outpkterr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "OUT packet error"]
        #[inline(always)]
        pub const fn set_outpkterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Buffer not available interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn bna(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Buffer not available interrupt"]
        #[inline(always)]
        pub const fn set_bna(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Babble error interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn berr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Babble error interrupt"]
        #[inline(always)]
        pub const fn set_berr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK input"]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK input"]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "NYET interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn nyet(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "NYET interrupt"]
        #[inline(always)]
        pub const fn set_nyet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "Setup packet received"]
        #[must_use]
        #[inline(always)]
        pub const fn stpktrx(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Setup packet received"]
        #[inline(always)]
        pub const fn set_stpktrx(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
    }
    impl Default for Doepint {
        #[inline(always)]
        fn default() -> Doepint {
            Doepint(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Doepint {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doepint")
                .field("xfrc", &self.xfrc())
                .field("epdisd", &self.epdisd())
                .field("ahberr", &self.ahberr())
                .field("stup", &self.stup())
                .field("otepdis", &self.otepdis())
                .field("stsphsrx", &self.stsphsrx())
                .field("b2bstup", &self.b2bstup())
                .field("outpkterr", &self.outpkterr())
                .field("bna", &self.bna())
                .field("berr", &self.berr())
                .field("nak", &self.nak())
                .field("nyet", &self.nyet())
                .field("stpktrx", &self.stpktrx())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doepint {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doepint {{ xfrc: {=bool:?}, epdisd: {=bool:?}, ahberr: {=bool:?}, stup: {=bool:?}, otepdis: {=bool:?}, stsphsrx: {=bool:?}, b2bstup: {=bool:?}, outpkterr: {=bool:?}, bna: {=bool:?}, berr: {=bool:?}, nak: {=bool:?}, nyet: {=bool:?}, stpktrx: {=bool:?} }}",
                self.xfrc(),
                self.epdisd(),
                self.ahberr(),
                self.stup(),
                self.otepdis(),
                self.stsphsrx(),
                self.b2bstup(),
                self.outpkterr(),
                self.bna(),
                self.berr(),
                self.nak(),
                self.nyet(),
                self.stpktrx()
            )
        }
    }
    #[doc = "Device OUT endpoint common interrupt mask register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doepmsk(pub u32);
    impl Doepmsk {
        #[doc = "Transfer completed interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn xfrcm(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer completed interrupt mask"]
        #[inline(always)]
        pub const fn set_xfrcm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Endpoint disabled interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn epdm(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint disabled interrupt mask"]
        #[inline(always)]
        pub const fn set_epdm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB error mask"]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrm(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB error mask"]
        #[inline(always)]
        pub const fn set_ahberrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "SETUP phase done mask"]
        #[must_use]
        #[inline(always)]
        pub const fn stupm(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "SETUP phase done mask"]
        #[inline(always)]
        pub const fn set_stupm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "OUT token received when endpoint disabled mask"]
        #[must_use]
        #[inline(always)]
        pub const fn otepdm(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "OUT token received when endpoint disabled mask"]
        #[inline(always)]
        pub const fn set_otepdm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Status phase received for control write mask"]
        #[must_use]
        #[inline(always)]
        pub const fn stsphsrxm(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Status phase received for control write mask"]
        #[inline(always)]
        pub const fn set_stsphsrxm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Back-to-back SETUP packets received mask"]
        #[must_use]
        #[inline(always)]
        pub const fn b2bstupm(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Back-to-back SETUP packets received mask"]
        #[inline(always)]
        pub const fn set_b2bstupm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "OUT packet error mask"]
        #[must_use]
        #[inline(always)]
        pub const fn outpkterrm(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "OUT packet error mask"]
        #[inline(always)]
        pub const fn set_outpkterrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "BNA interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn bnam(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "BNA interrupt mask"]
        #[inline(always)]
        pub const fn set_bnam(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Babble error interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn berrm(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Babble error interrupt mask"]
        #[inline(always)]
        pub const fn set_berrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "NAK interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn nakmsk(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "NAK interrupt mask"]
        #[inline(always)]
        pub const fn set_nakmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "NYET interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn nyetmsk(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "NYET interrupt mask"]
        #[inline(always)]
        pub const fn set_nyetmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
    }
    impl Default for Doepmsk {
        #[inline(always)]
        fn default() -> Doepmsk {
            Doepmsk(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Doepmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doepmsk")
                .field("xfrcm", &self.xfrcm())
                .field("epdm", &self.epdm())
                .field("ahberrm", &self.ahberrm())
                .field("stupm", &self.stupm())
                .field("otepdm", &self.otepdm())
                .field("stsphsrxm", &self.stsphsrxm())
                .field("b2bstupm", &self.b2bstupm())
                .field("outpkterrm", &self.outpkterrm())
                .field("bnam", &self.bnam())
                .field("berrm", &self.berrm())
                .field("nakmsk", &self.nakmsk())
                .field("nyetmsk", &self.nyetmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doepmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doepmsk {{ xfrcm: {=bool:?}, epdm: {=bool:?}, ahberrm: {=bool:?}, stupm: {=bool:?}, otepdm: {=bool:?}, stsphsrxm: {=bool:?}, b2bstupm: {=bool:?}, outpkterrm: {=bool:?}, bnam: {=bool:?}, berrm: {=bool:?}, nakmsk: {=bool:?}, nyetmsk: {=bool:?} }}",
                self.xfrcm(),
                self.epdm(),
                self.ahberrm(),
                self.stupm(),
                self.otepdm(),
                self.stsphsrxm(),
                self.b2bstupm(),
                self.outpkterrm(),
                self.bnam(),
                self.berrm(),
                self.nakmsk(),
                self.nyetmsk()
            )
        }
    }
    #[doc = "Device OUT endpoint transfer size register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Doeptsiz(pub u32);
    impl Doeptsiz {
        #[doc = "Transfer size"]
        #[must_use]
        #[inline(always)]
        pub const fn xfrsiz(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer size"]
        #[inline(always)]
        pub const fn set_xfrsiz(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "Packet count"]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet count"]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Received data PID/SETUP packet count"]
        #[must_use]
        #[inline(always)]
        pub const fn rxdpid_stupcnt(&self) -> u8 {
            let val = (self.0 >> 29usize) & 0x03;
            val as u8
        }
        #[doc = "Received data PID/SETUP packet count"]
        #[inline(always)]
        pub const fn set_rxdpid_stupcnt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val as u32) & 0x03) << 29usize);
        }
    }
    impl Default for Doeptsiz {
        #[inline(always)]
        fn default() -> Doeptsiz {
            Doeptsiz(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Doeptsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Doeptsiz")
                .field("xfrsiz", &self.xfrsiz())
                .field("pktcnt", &self.pktcnt())
                .field("rxdpid_stupcnt", &self.rxdpid_stupcnt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Doeptsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Doeptsiz {{ xfrsiz: {=u32:?}, pktcnt: {=u16:?}, rxdpid_stupcnt: {=u8:?} }}",
                self.xfrsiz(),
                self.pktcnt(),
                self.rxdpid_stupcnt()
            )
        }
    }
    #[doc = "Device status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dsts(pub u32);
    impl Dsts {
        #[doc = "Suspend status"]
        #[must_use]
        #[inline(always)]
        pub const fn suspsts(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Suspend status"]
        #[inline(always)]
        pub const fn set_suspsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Enumerated speed"]
        #[must_use]
        #[inline(always)]
        pub const fn enumspd(&self) -> super::vals::Dspd {
            let val = (self.0 >> 1usize) & 0x03;
            super::vals::Dspd::from_bits(val as u8)
        }
        #[doc = "Enumerated speed"]
        #[inline(always)]
        pub const fn set_enumspd(&mut self, val: super::vals::Dspd) {
            self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u32) & 0x03) << 1usize);
        }
        #[doc = "Erratic error"]
        #[must_use]
        #[inline(always)]
        pub const fn eerr(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Erratic error"]
        #[inline(always)]
        pub const fn set_eerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Frame number of the received SOF"]
        #[must_use]
        #[inline(always)]
        pub const fn fnsof(&self) -> u16 {
            let val = (self.0 >> 8usize) & 0x3fff;
            val as u16
        }
        #[doc = "Frame number of the received SOF"]
        #[inline(always)]
        pub const fn set_fnsof(&mut self, val: u16) {
            self.0 = (self.0 & !(0x3fff << 8usize)) | (((val as u32) & 0x3fff) << 8usize);
        }
        #[doc = "Device line status (bit 22: DM, bit 23: DP). Not available on F1/F2/F4."]
        #[must_use]
        #[inline(always)]
        pub const fn devlnsts(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x03;
            val as u8
        }
        #[doc = "Device line status (bit 22: DM, bit 23: DP). Not available on F1/F2/F4."]
        #[inline(always)]
        pub const fn set_devlnsts(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 22usize)) | (((val as u32) & 0x03) << 22usize);
        }
    }
    impl Default for Dsts {
        #[inline(always)]
        fn default() -> Dsts {
            Dsts(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dsts")
                .field("suspsts", &self.suspsts())
                .field("enumspd", &self.enumspd())
                .field("eerr", &self.eerr())
                .field("fnsof", &self.fnsof())
                .field("devlnsts", &self.devlnsts())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dsts {{ suspsts: {=bool:?}, enumspd: {:?}, eerr: {=bool:?}, fnsof: {=u16:?}, devlnsts: {=u8:?} }}",
                self.suspsts(),
                self.enumspd(),
                self.eerr(),
                self.fnsof(),
                self.devlnsts()
            )
        }
    }
    #[doc = "Device threshold control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dthrctl(pub u32);
    impl Dthrctl {
        #[doc = "Nonisochronous IN endpoints threshold enable"]
        #[must_use]
        #[inline(always)]
        pub const fn nonisothren(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Nonisochronous IN endpoints threshold enable"]
        #[inline(always)]
        pub const fn set_nonisothren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "ISO IN endpoint threshold enable"]
        #[must_use]
        #[inline(always)]
        pub const fn isothren(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "ISO IN endpoint threshold enable"]
        #[inline(always)]
        pub const fn set_isothren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Transmit threshold length, in 32-bit words"]
        #[must_use]
        #[inline(always)]
        pub const fn txthrlen(&self) -> u16 {
            let val = (self.0 >> 2usize) & 0x01ff;
            val as u16
        }
        #[doc = "Transmit threshold length, in 32-bit words"]
        #[inline(always)]
        pub const fn set_txthrlen(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 2usize)) | (((val as u32) & 0x01ff) << 2usize);
        }
        #[doc = "Receive threshold enable"]
        #[must_use]
        #[inline(always)]
        pub const fn rxthren(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Receive threshold enable"]
        #[inline(always)]
        pub const fn set_rxthren(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Receive threshold length, in 32-bit words"]
        #[must_use]
        #[inline(always)]
        pub const fn rxthrlen(&self) -> u16 {
            let val = (self.0 >> 17usize) & 0x01ff;
            val as u16
        }
        #[doc = "Receive threshold length, in 32-bit words"]
        #[inline(always)]
        pub const fn set_rxthrlen(&mut self, val: u16) {
            self.0 = (self.0 & !(0x01ff << 17usize)) | (((val as u32) & 0x01ff) << 17usize);
        }
        #[doc = "Arbiter parking enable"]
        #[must_use]
        #[inline(always)]
        pub const fn arpen(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Arbiter parking enable"]
        #[inline(always)]
        pub const fn set_arpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
    }
    impl Default for Dthrctl {
        #[inline(always)]
        fn default() -> Dthrctl {
            Dthrctl(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dthrctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dthrctl")
                .field("nonisothren", &self.nonisothren())
                .field("isothren", &self.isothren())
                .field("txthrlen", &self.txthrlen())
                .field("rxthren", &self.rxthren())
                .field("rxthrlen", &self.rxthrlen())
                .field("arpen", &self.arpen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dthrctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Dthrctl {{ nonisothren: {=bool:?}, isothren: {=bool:?}, txthrlen: {=u16:?}, rxthren: {=bool:?}, rxthrlen: {=u16:?}, arpen: {=bool:?} }}",
                self.nonisothren(),
                self.isothren(),
                self.txthrlen(),
                self.rxthren(),
                self.rxthrlen(),
                self.arpen()
            )
        }
    }
    #[doc = "Device IN endpoint transmit FIFO status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dtxfsts(pub u32);
    impl Dtxfsts {
        #[doc = "IN endpoint TxFIFO space available"]
        #[must_use]
        #[inline(always)]
        pub const fn ineptfsav(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "IN endpoint TxFIFO space available"]
        #[inline(always)]
        pub const fn set_ineptfsav(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Dtxfsts {
        #[inline(always)]
        fn default() -> Dtxfsts {
            Dtxfsts(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dtxfsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dtxfsts").field("ineptfsav", &self.ineptfsav()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dtxfsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dtxfsts {{ ineptfsav: {=u16:?} }}", self.ineptfsav())
        }
    }
    #[doc = "Device VBUS discharge time register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dvbusdis(pub u32);
    impl Dvbusdis {
        #[doc = "Device VBUS discharge time"]
        #[must_use]
        #[inline(always)]
        pub const fn vbusdt(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Device VBUS discharge time"]
        #[inline(always)]
        pub const fn set_vbusdt(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Dvbusdis {
        #[inline(always)]
        fn default() -> Dvbusdis {
            Dvbusdis(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dvbusdis {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dvbusdis").field("vbusdt", &self.vbusdt()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dvbusdis {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dvbusdis {{ vbusdt: {=u16:?} }}", self.vbusdt())
        }
    }
    #[doc = "Device VBUS pulsing time register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Dvbuspulse(pub u32);
    impl Dvbuspulse {
        #[doc = "Device VBUS pulsing time (bits 11:0 on F1/F2/F4)"]
        #[must_use]
        #[inline(always)]
        pub const fn dvbusp(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Device VBUS pulsing time (bits 11:0 on F1/F2/F4)"]
        #[inline(always)]
        pub const fn set_dvbusp(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Dvbuspulse {
        #[inline(always)]
        fn default() -> Dvbuspulse {
            Dvbuspulse(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Dvbuspulse {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Dvbuspulse").field("dvbusp", &self.dvbusp()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Dvbuspulse {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Dvbuspulse {{ dvbusp: {=u16:?} }}", self.dvbusp())
        }
    }
    #[doc = "FIFO register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fifo(pub u32);
    impl Fifo {
        #[doc = "Data"]
        #[must_use]
        #[inline(always)]
        pub const fn data(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "Data"]
        #[inline(always)]
        pub const fn set_data(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
    }
    impl Default for Fifo {
        #[inline(always)]
        fn default() -> Fifo {
            Fifo(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fifo {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fifo").field("data", &self.data()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fifo {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Fifo {{ data: {=u32:?} }}", self.data())
        }
    }
    #[doc = "FIFO size register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Fsiz(pub u32);
    impl Fsiz {
        #[doc = "RAM start address"]
        #[must_use]
        #[inline(always)]
        pub const fn sa(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "RAM start address"]
        #[inline(always)]
        pub const fn set_sa(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "FIFO depth"]
        #[must_use]
        #[inline(always)]
        pub const fn fd(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "FIFO depth"]
        #[inline(always)]
        pub const fn set_fd(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Fsiz {
        #[inline(always)]
        fn default() -> Fsiz {
            Fsiz(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Fsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Fsiz")
                .field("sa", &self.sa())
                .field("fd", &self.fd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Fsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Fsiz {{ sa: {=u16:?}, fd: {=u16:?} }}", self.sa(), self.fd())
        }
    }
    #[doc = "AHB configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gahbcfg(pub u32);
    impl Gahbcfg {
        #[doc = "Global interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn gint(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Global interrupt mask"]
        #[inline(always)]
        pub const fn set_gint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Burst length/type"]
        #[must_use]
        #[inline(always)]
        pub const fn hbstlen(&self) -> super::vals::Hbstlen {
            let val = (self.0 >> 1usize) & 0x0f;
            super::vals::Hbstlen::from_bits(val as u8)
        }
        #[doc = "Burst length/type"]
        #[inline(always)]
        pub const fn set_hbstlen(&mut self, val: super::vals::Hbstlen) {
            self.0 = (self.0 & !(0x0f << 1usize)) | (((val.to_bits() as u32) & 0x0f) << 1usize);
        }
        #[doc = "DMA enable"]
        #[must_use]
        #[inline(always)]
        pub const fn dmaen(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "DMA enable"]
        #[inline(always)]
        pub const fn set_dmaen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "TxFIFO empty level"]
        #[must_use]
        #[inline(always)]
        pub const fn txfelvl(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "TxFIFO empty level"]
        #[inline(always)]
        pub const fn set_txfelvl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Periodic TxFIFO empty level"]
        #[must_use]
        #[inline(always)]
        pub const fn ptxfelvl(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Periodic TxFIFO empty level"]
        #[inline(always)]
        pub const fn set_ptxfelvl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
    }
    impl Default for Gahbcfg {
        #[inline(always)]
        fn default() -> Gahbcfg {
            Gahbcfg(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gahbcfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gahbcfg")
                .field("gint", &self.gint())
                .field("hbstlen", &self.hbstlen())
                .field("dmaen", &self.dmaen())
                .field("txfelvl", &self.txfelvl())
                .field("ptxfelvl", &self.ptxfelvl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gahbcfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gahbcfg {{ gint: {=bool:?}, hbstlen: {:?}, dmaen: {=bool:?}, txfelvl: {=bool:?}, ptxfelvl: {=bool:?} }}",
                self.gint(),
                self.hbstlen(),
                self.dmaen(),
                self.txfelvl(),
                self.ptxfelvl()
            )
        }
    }
    #[doc = "General core configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct GccfgV1(pub u32);
    impl GccfgV1 {
        #[doc = "Power down"]
        #[must_use]
        #[inline(always)]
        pub const fn pwrdwn(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Power down"]
        #[inline(always)]
        pub const fn set_pwrdwn(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Enable I2C bus connection for the external I2C PHY interface (OTG_HS only)"]
        #[must_use]
        #[inline(always)]
        pub const fn i2cpaden(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Enable I2C bus connection for the external I2C PHY interface (OTG_HS only)"]
        #[inline(always)]
        pub const fn set_i2cpaden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Enable the VBUS \"A\" sensing device"]
        #[must_use]
        #[inline(always)]
        pub const fn vbusasen(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Enable the VBUS \"A\" sensing device"]
        #[inline(always)]
        pub const fn set_vbusasen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Enable the VBUS \"B\" sensing device"]
        #[must_use]
        #[inline(always)]
        pub const fn vbusbsen(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Enable the VBUS \"B\" sensing device"]
        #[inline(always)]
        pub const fn set_vbusbsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "SOF output enable"]
        #[must_use]
        #[inline(always)]
        pub const fn sofouten(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "SOF output enable"]
        #[inline(always)]
        pub const fn set_sofouten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "VBUS sensing disable (not available on F105/F107)"]
        #[must_use]
        #[inline(always)]
        pub const fn novbussens(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "VBUS sensing disable (not available on F105/F107)"]
        #[inline(always)]
        pub const fn set_novbussens(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
    }
    impl Default for GccfgV1 {
        #[inline(always)]
        fn default() -> GccfgV1 {
            GccfgV1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for GccfgV1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("GccfgV1")
                .field("pwrdwn", &self.pwrdwn())
                .field("i2cpaden", &self.i2cpaden())
                .field("vbusasen", &self.vbusasen())
                .field("vbusbsen", &self.vbusbsen())
                .field("sofouten", &self.sofouten())
                .field("novbussens", &self.novbussens())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for GccfgV1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "GccfgV1 {{ pwrdwn: {=bool:?}, i2cpaden: {=bool:?}, vbusasen: {=bool:?}, vbusbsen: {=bool:?}, sofouten: {=bool:?}, novbussens: {=bool:?} }}",
                self.pwrdwn(),
                self.i2cpaden(),
                self.vbusasen(),
                self.vbusbsen(),
                self.sofouten(),
                self.novbussens()
            )
        }
    }
    #[doc = "General core configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct GccfgV2(pub u32);
    impl GccfgV2 {
        #[doc = "Data contact detection (DCD) status (not on H7Rx/Sx and H5E/H5F)"]
        #[must_use]
        #[inline(always)]
        pub const fn dcdet(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Data contact detection (DCD) status (not on H7Rx/Sx and H5E/H5F)"]
        #[inline(always)]
        pub const fn set_dcdet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Primary detection (PD) status"]
        #[must_use]
        #[inline(always)]
        pub const fn pdet(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Primary detection (PD) status"]
        #[inline(always)]
        pub const fn set_pdet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Secondary detection (SD) status"]
        #[must_use]
        #[inline(always)]
        pub const fn sdet(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Secondary detection (SD) status"]
        #[inline(always)]
        pub const fn set_sdet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "DM pull-up detection status"]
        #[must_use]
        #[inline(always)]
        pub const fn ps2det(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "DM pull-up detection status"]
        #[inline(always)]
        pub const fn set_ps2det(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "VBUS session indicator (only on H7Rx/Sx OTG_FS, core_id 0x4000)"]
        #[must_use]
        #[inline(always)]
        pub const fn sessvld(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "VBUS session indicator (only on H7Rx/Sx OTG_FS, core_id 0x4000)"]
        #[inline(always)]
        pub const fn set_sessvld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Power down"]
        #[must_use]
        #[inline(always)]
        pub const fn pwrdwn(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Power down"]
        #[inline(always)]
        pub const fn set_pwrdwn(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Battery charging detector (BCD) enable"]
        #[must_use]
        #[inline(always)]
        pub const fn bcden(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Battery charging detector (BCD) enable"]
        #[inline(always)]
        pub const fn set_bcden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Data contact detection (DCD) mode enable (not on H7Rx/Sx and H5E/H5F)"]
        #[must_use]
        #[inline(always)]
        pub const fn dcden(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Data contact detection (DCD) mode enable (not on H7Rx/Sx and H5E/H5F)"]
        #[inline(always)]
        pub const fn set_dcden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Primary detection (PD) mode enable"]
        #[must_use]
        #[inline(always)]
        pub const fn pden(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Primary detection (PD) mode enable"]
        #[inline(always)]
        pub const fn set_pden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Secondary detection (SD) mode enable"]
        #[must_use]
        #[inline(always)]
        pub const fn sden(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Secondary detection (SD) mode enable"]
        #[inline(always)]
        pub const fn set_sden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "USB VBUS detection enable (not on H5E/H5F)"]
        #[must_use]
        #[inline(always)]
        pub const fn vbden(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "USB VBUS detection enable (not on H5E/H5F)"]
        #[inline(always)]
        pub const fn set_vbden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "USB ID detection enable (only on MP1 OTG_HS)"]
        #[must_use]
        #[inline(always)]
        pub const fn iden(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "USB ID detection enable (only on MP1 OTG_HS)"]
        #[inline(always)]
        pub const fn set_iden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Internal high-speed PHY enable. Not documented in any RM (from the F7x3 CMSIS header)."]
        #[must_use]
        #[inline(always)]
        pub const fn phyhsen(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Internal high-speed PHY enable. Not documented in any RM (from the F7x3 CMSIS header)."]
        #[inline(always)]
        pub const fn set_phyhsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Output resistance compensation disable (only on H5E/H5F OTG_FS, core_id 0x5100)"]
        #[must_use]
        #[inline(always)]
        pub const fn compdis(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Output resistance compensation disable (only on H5E/H5F OTG_FS, core_id 0x5100)"]
        #[inline(always)]
        pub const fn set_compdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Force host mode pull-downs (only on H5E/H5F OTG_FS, core_id 0x5100)"]
        #[must_use]
        #[inline(always)]
        pub const fn forcehostpd(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Force host mode pull-downs (only on H5E/H5F OTG_FS, core_id 0x5100)"]
        #[inline(always)]
        pub const fn set_forcehostpd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
    }
    impl Default for GccfgV2 {
        #[inline(always)]
        fn default() -> GccfgV2 {
            GccfgV2(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for GccfgV2 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("GccfgV2")
                .field("dcdet", &self.dcdet())
                .field("pdet", &self.pdet())
                .field("sdet", &self.sdet())
                .field("ps2det", &self.ps2det())
                .field("sessvld", &self.sessvld())
                .field("pwrdwn", &self.pwrdwn())
                .field("bcden", &self.bcden())
                .field("dcden", &self.dcden())
                .field("pden", &self.pden())
                .field("sden", &self.sden())
                .field("vbden", &self.vbden())
                .field("iden", &self.iden())
                .field("phyhsen", &self.phyhsen())
                .field("compdis", &self.compdis())
                .field("forcehostpd", &self.forcehostpd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for GccfgV2 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "GccfgV2 {{ dcdet: {=bool:?}, pdet: {=bool:?}, sdet: {=bool:?}, ps2det: {=bool:?}, sessvld: {=bool:?}, pwrdwn: {=bool:?}, bcden: {=bool:?}, dcden: {=bool:?}, pden: {=bool:?}, sden: {=bool:?}, vbden: {=bool:?}, iden: {=bool:?}, phyhsen: {=bool:?}, compdis: {=bool:?}, forcehostpd: {=bool:?} }}",
                self.dcdet(),
                self.pdet(),
                self.sdet(),
                self.ps2det(),
                self.sessvld(),
                self.pwrdwn(),
                self.bcden(),
                self.dcden(),
                self.pden(),
                self.sden(),
                self.vbden(),
                self.iden(),
                self.phyhsen(),
                self.compdis(),
                self.forcehostpd()
            )
        }
    }
    #[doc = "OTG general core configuration register."]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct GccfgV3(pub u32);
    impl GccfgV3 {
        #[doc = "Charger detection, result of the current mode (primary or secondary)."]
        #[must_use]
        #[inline(always)]
        pub const fn chgdet(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Charger detection, result of the current mode (primary or secondary)."]
        #[inline(always)]
        pub const fn set_chgdet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Single-Ended DP indicator This bit gives the voltage level on DP (also result of the comparison with V<sub>LGC</sub> threshold as defined in BC v1.2 standard)."]
        #[must_use]
        #[inline(always)]
        pub const fn fsvplus(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Single-Ended DP indicator This bit gives the voltage level on DP (also result of the comparison with V<sub>LGC</sub> threshold as defined in BC v1.2 standard)."]
        #[inline(always)]
        pub const fn set_fsvplus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Single-Ended DM indicator This bit gives the voltage level on DM (also result of the comparison with V<sub>LGC</sub> threshold as defined in BC v1.2 standard)."]
        #[must_use]
        #[inline(always)]
        pub const fn fsvminus(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Single-Ended DM indicator This bit gives the voltage level on DM (also result of the comparison with V<sub>LGC</sub> threshold as defined in BC v1.2 standard)."]
        #[inline(always)]
        pub const fn set_fsvminus(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "VBUS session indicator Indicates if VBUS is above VBUS session threshold (not on N6 and H5E/H5F)."]
        #[must_use]
        #[inline(always)]
        pub const fn sessvld(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "VBUS session indicator Indicates if VBUS is above VBUS session threshold (not on N6 and H5E/H5F)."]
        #[inline(always)]
        pub const fn set_sessvld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "VBUS valid indicator (only on N6)"]
        #[must_use]
        #[inline(always)]
        pub const fn vbusvld(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "VBUS valid indicator (only on N6)"]
        #[inline(always)]
        pub const fn set_vbusvld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Host CDP behavior enable."]
        #[must_use]
        #[inline(always)]
        pub const fn hcdpen(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Host CDP behavior enable."]
        #[inline(always)]
        pub const fn set_hcdpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Host CDP port voltage detector enable on DP."]
        #[must_use]
        #[inline(always)]
        pub const fn hcdpdeten(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Host CDP port voltage detector enable on DP."]
        #[inline(always)]
        pub const fn set_hcdpdeten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Host CDP port Voltage source enable on DM."]
        #[must_use]
        #[inline(always)]
        pub const fn hvdmsrcen(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "Host CDP port Voltage source enable on DM."]
        #[inline(always)]
        pub const fn set_hvdmsrcen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Data Contact Detection enable."]
        #[must_use]
        #[inline(always)]
        pub const fn dcden(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Data Contact Detection enable."]
        #[inline(always)]
        pub const fn set_dcden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Primary detection enable."]
        #[must_use]
        #[inline(always)]
        pub const fn pden(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Primary detection enable."]
        #[inline(always)]
        pub const fn set_pden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "VBUS detection enable Enables VBUS Sensing Comparators in order to detect VBUS presence and/or perform OTG operation (not on N6 and H5E/H5F)."]
        #[must_use]
        #[inline(always)]
        pub const fn vbden(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "VBUS detection enable Enables VBUS Sensing Comparators in order to detect VBUS presence and/or perform OTG operation (not on N6 and H5E/H5F)."]
        #[inline(always)]
        pub const fn set_vbden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Secondary detection enable."]
        #[must_use]
        #[inline(always)]
        pub const fn sden(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Secondary detection enable."]
        #[inline(always)]
        pub const fn set_sden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Software override value of the VBUS B-session detection."]
        #[must_use]
        #[inline(always)]
        pub const fn vbvaloval(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Software override value of the VBUS B-session detection."]
        #[inline(always)]
        pub const fn set_vbvaloval(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Enables a software override of the VBUS B-session detection (not on N6)."]
        #[must_use]
        #[inline(always)]
        pub const fn vbvaloven(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Enables a software override of the VBUS B-session detection (not on N6)."]
        #[inline(always)]
        pub const fn set_vbvaloven(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Force host mode pull-downs If the ID pin functions are enabled, the host mode pull-downs on DP and DM activate automatically. However, whenever that is not the case, yet host mode is required, this bit must be used to force the pull-downs active."]
        #[must_use]
        #[inline(always)]
        pub const fn forcehostpd(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Force host mode pull-downs If the ID pin functions are enabled, the host mode pull-downs on DP and DM activate automatically. However, whenever that is not the case, yet host mode is required, this bit must be used to force the pull-downs active."]
        #[inline(always)]
        pub const fn set_forcehostpd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Force battery charging (BC) mode (only on N6 and H5E/H5F OTG_HS)"]
        #[must_use]
        #[inline(always)]
        pub const fn bcden(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Force battery charging (BC) mode (only on N6 and H5E/H5F OTG_HS)"]
        #[inline(always)]
        pub const fn set_bcden(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "ID pin pull-up disable (only on N6)"]
        #[must_use]
        #[inline(always)]
        pub const fn idpullupdis(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "ID pin pull-up disable (only on N6)"]
        #[inline(always)]
        pub const fn set_idpullupdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
    }
    impl Default for GccfgV3 {
        #[inline(always)]
        fn default() -> GccfgV3 {
            GccfgV3(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for GccfgV3 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("GccfgV3")
                .field("chgdet", &self.chgdet())
                .field("fsvplus", &self.fsvplus())
                .field("fsvminus", &self.fsvminus())
                .field("sessvld", &self.sessvld())
                .field("vbusvld", &self.vbusvld())
                .field("hcdpen", &self.hcdpen())
                .field("hcdpdeten", &self.hcdpdeten())
                .field("hvdmsrcen", &self.hvdmsrcen())
                .field("dcden", &self.dcden())
                .field("pden", &self.pden())
                .field("vbden", &self.vbden())
                .field("sden", &self.sden())
                .field("vbvaloval", &self.vbvaloval())
                .field("vbvaloven", &self.vbvaloven())
                .field("forcehostpd", &self.forcehostpd())
                .field("bcden", &self.bcden())
                .field("idpullupdis", &self.idpullupdis())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for GccfgV3 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "GccfgV3 {{ chgdet: {=bool:?}, fsvplus: {=bool:?}, fsvminus: {=bool:?}, sessvld: {=bool:?}, vbusvld: {=bool:?}, hcdpen: {=bool:?}, hcdpdeten: {=bool:?}, hvdmsrcen: {=bool:?}, dcden: {=bool:?}, pden: {=bool:?}, vbden: {=bool:?}, sden: {=bool:?}, vbvaloval: {=bool:?}, vbvaloven: {=bool:?}, forcehostpd: {=bool:?}, bcden: {=bool:?}, idpullupdis: {=bool:?} }}",
                self.chgdet(),
                self.fsvplus(),
                self.fsvminus(),
                self.sessvld(),
                self.vbusvld(),
                self.hcdpen(),
                self.hcdpdeten(),
                self.hvdmsrcen(),
                self.dcden(),
                self.pden(),
                self.vbden(),
                self.sden(),
                self.vbvaloval(),
                self.vbvaloven(),
                self.forcehostpd(),
                self.bcden(),
                self.idpullupdis()
            )
        }
    }
    #[doc = "DFIFO software configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gdfifocfg(pub u32);
    impl Gdfifocfg {
        #[doc = "Global FIFO configuration"]
        #[must_use]
        #[inline(always)]
        pub const fn gdfifocfg(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Global FIFO configuration"]
        #[inline(always)]
        pub const fn set_gdfifocfg(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Endpoint info base address"]
        #[must_use]
        #[inline(always)]
        pub const fn epinfbaddr(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Endpoint info base address"]
        #[inline(always)]
        pub const fn set_epinfbaddr(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Gdfifocfg {
        #[inline(always)]
        fn default() -> Gdfifocfg {
            Gdfifocfg(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gdfifocfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gdfifocfg")
                .field("gdfifocfg", &self.gdfifocfg())
                .field("epinfbaddr", &self.epinfbaddr())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gdfifocfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gdfifocfg {{ gdfifocfg: {=u16:?}, epinfbaddr: {=u16:?} }}",
                self.gdfifocfg(),
                self.epinfbaddr()
            )
        }
    }
    #[doc = "I2C access register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gi2cctl(pub u32);
    impl Gi2cctl {
        #[doc = "I2C Read/Write Data"]
        #[must_use]
        #[inline(always)]
        pub const fn rwdata(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "I2C Read/Write Data"]
        #[inline(always)]
        pub const fn set_rwdata(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "I2C Register Address"]
        #[must_use]
        #[inline(always)]
        pub const fn regaddr(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "I2C Register Address"]
        #[inline(always)]
        pub const fn set_regaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "I2C Address"]
        #[must_use]
        #[inline(always)]
        pub const fn addr(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0x7f;
            val as u8
        }
        #[doc = "I2C Address"]
        #[inline(always)]
        pub const fn set_addr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 16usize)) | (((val as u32) & 0x7f) << 16usize);
        }
        #[doc = "I2C Enable"]
        #[must_use]
        #[inline(always)]
        pub const fn i2cen(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "I2C Enable"]
        #[inline(always)]
        pub const fn set_i2cen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "I2C ACK"]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "I2C ACK"]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "I2C Device Address"]
        #[must_use]
        #[inline(always)]
        pub const fn i2cdevadr(&self) -> u8 {
            let val = (self.0 >> 26usize) & 0x03;
            val as u8
        }
        #[doc = "I2C Device Address"]
        #[inline(always)]
        pub const fn set_i2cdevadr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 26usize)) | (((val as u32) & 0x03) << 26usize);
        }
        #[doc = "I2C DatSe0 USB mode"]
        #[must_use]
        #[inline(always)]
        pub const fn i2cdatse0(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "I2C DatSe0 USB mode"]
        #[inline(always)]
        pub const fn set_i2cdatse0(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Read/Write Indicator"]
        #[must_use]
        #[inline(always)]
        pub const fn rw(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Read/Write Indicator"]
        #[inline(always)]
        pub const fn set_rw(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "I2C Busy/Done"]
        #[must_use]
        #[inline(always)]
        pub const fn bsydne(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "I2C Busy/Done"]
        #[inline(always)]
        pub const fn set_bsydne(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Gi2cctl {
        #[inline(always)]
        fn default() -> Gi2cctl {
            Gi2cctl(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gi2cctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gi2cctl")
                .field("rwdata", &self.rwdata())
                .field("regaddr", &self.regaddr())
                .field("addr", &self.addr())
                .field("i2cen", &self.i2cen())
                .field("ack", &self.ack())
                .field("i2cdevadr", &self.i2cdevadr())
                .field("i2cdatse0", &self.i2cdatse0())
                .field("rw", &self.rw())
                .field("bsydne", &self.bsydne())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gi2cctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gi2cctl {{ rwdata: {=u8:?}, regaddr: {=u8:?}, addr: {=u8:?}, i2cen: {=bool:?}, ack: {=bool:?}, i2cdevadr: {=u8:?}, i2cdatse0: {=bool:?}, rw: {=bool:?}, bsydne: {=bool:?} }}",
                self.rwdata(),
                self.regaddr(),
                self.addr(),
                self.i2cen(),
                self.ack(),
                self.i2cdevadr(),
                self.i2cdatse0(),
                self.rw(),
                self.bsydne()
            )
        }
    }
    #[doc = "Interrupt mask register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gintmsk(pub u32);
    impl Gintmsk {
        #[doc = "Mode mismatch interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn mmism(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Mode mismatch interrupt mask"]
        #[inline(always)]
        pub const fn set_mmism(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "OTG interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn otgint(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "OTG interrupt mask"]
        #[inline(always)]
        pub const fn set_otgint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Start of frame mask"]
        #[must_use]
        #[inline(always)]
        pub const fn sofm(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Start of frame mask"]
        #[inline(always)]
        pub const fn set_sofm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Receive FIFO non-empty mask"]
        #[must_use]
        #[inline(always)]
        pub const fn rxflvlm(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Receive FIFO non-empty mask"]
        #[inline(always)]
        pub const fn set_rxflvlm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Non-periodic TxFIFO empty mask"]
        #[must_use]
        #[inline(always)]
        pub const fn nptxfem(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Non-periodic TxFIFO empty mask"]
        #[inline(always)]
        pub const fn set_nptxfem(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Global non-periodic IN NAK effective mask"]
        #[must_use]
        #[inline(always)]
        pub const fn ginakeffm(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Global non-periodic IN NAK effective mask"]
        #[inline(always)]
        pub const fn set_ginakeffm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Global OUT NAK effective mask"]
        #[must_use]
        #[inline(always)]
        pub const fn gonakeffm(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Global OUT NAK effective mask"]
        #[inline(always)]
        pub const fn set_gonakeffm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Early suspend mask"]
        #[must_use]
        #[inline(always)]
        pub const fn esuspm(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Early suspend mask"]
        #[inline(always)]
        pub const fn set_esuspm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "USB suspend mask"]
        #[must_use]
        #[inline(always)]
        pub const fn usbsuspm(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "USB suspend mask"]
        #[inline(always)]
        pub const fn set_usbsuspm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "USB reset mask"]
        #[must_use]
        #[inline(always)]
        pub const fn usbrst(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "USB reset mask"]
        #[inline(always)]
        pub const fn set_usbrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enumeration done mask"]
        #[must_use]
        #[inline(always)]
        pub const fn enumdnem(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Enumeration done mask"]
        #[inline(always)]
        pub const fn set_enumdnem(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Isochronous OUT packet dropped interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn isoodrpm(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Isochronous OUT packet dropped interrupt mask"]
        #[inline(always)]
        pub const fn set_isoodrpm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "End of periodic frame interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn eopfm(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "End of periodic frame interrupt mask"]
        #[inline(always)]
        pub const fn set_eopfm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "IN endpoints interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn iepint(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "IN endpoints interrupt mask"]
        #[inline(always)]
        pub const fn set_iepint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "OUT endpoints interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn oepint(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "OUT endpoints interrupt mask"]
        #[inline(always)]
        pub const fn set_oepint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Incomplete isochronous IN transfer mask"]
        #[must_use]
        #[inline(always)]
        pub const fn iisoixfrm(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Incomplete isochronous IN transfer mask"]
        #[inline(always)]
        pub const fn set_iisoixfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Incomplete periodic transfer mask (host mode) / Incomplete isochronous OUT transfer mask (device mode)"]
        #[must_use]
        #[inline(always)]
        pub const fn ipxfrm_iisooxfrm(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Incomplete periodic transfer mask (host mode) / Incomplete isochronous OUT transfer mask (device mode)"]
        #[inline(always)]
        pub const fn set_ipxfrm_iisooxfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Data fetch suspended mask"]
        #[must_use]
        #[inline(always)]
        pub const fn fsuspm(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Data fetch suspended mask"]
        #[inline(always)]
        pub const fn set_fsuspm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Reset detected interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn rstdetm(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Reset detected interrupt mask"]
        #[inline(always)]
        pub const fn set_rstdetm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Host port interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn prtim(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Host port interrupt mask"]
        #[inline(always)]
        pub const fn set_prtim(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Host channels interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn hcim(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Host channels interrupt mask"]
        #[inline(always)]
        pub const fn set_hcim(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Periodic TxFIFO empty mask"]
        #[must_use]
        #[inline(always)]
        pub const fn ptxfem(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Periodic TxFIFO empty mask"]
        #[inline(always)]
        pub const fn set_ptxfem(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "LPM interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn lpmintm(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "LPM interrupt mask"]
        #[inline(always)]
        pub const fn set_lpmintm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Connector ID status change mask"]
        #[must_use]
        #[inline(always)]
        pub const fn cidschgm(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Connector ID status change mask"]
        #[inline(always)]
        pub const fn set_cidschgm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Disconnect detected interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn discint(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Disconnect detected interrupt mask"]
        #[inline(always)]
        pub const fn set_discint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Session request/new session detected interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn srqim(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Session request/new session detected interrupt mask"]
        #[inline(always)]
        pub const fn set_srqim(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Resume/remote wakeup detected interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn wuim(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Resume/remote wakeup detected interrupt mask"]
        #[inline(always)]
        pub const fn set_wuim(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Gintmsk {
        #[inline(always)]
        fn default() -> Gintmsk {
            Gintmsk(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gintmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gintmsk")
                .field("mmism", &self.mmism())
                .field("otgint", &self.otgint())
                .field("sofm", &self.sofm())
                .field("rxflvlm", &self.rxflvlm())
                .field("nptxfem", &self.nptxfem())
                .field("ginakeffm", &self.ginakeffm())
                .field("gonakeffm", &self.gonakeffm())
                .field("esuspm", &self.esuspm())
                .field("usbsuspm", &self.usbsuspm())
                .field("usbrst", &self.usbrst())
                .field("enumdnem", &self.enumdnem())
                .field("isoodrpm", &self.isoodrpm())
                .field("eopfm", &self.eopfm())
                .field("iepint", &self.iepint())
                .field("oepint", &self.oepint())
                .field("iisoixfrm", &self.iisoixfrm())
                .field("ipxfrm_iisooxfrm", &self.ipxfrm_iisooxfrm())
                .field("fsuspm", &self.fsuspm())
                .field("rstdetm", &self.rstdetm())
                .field("prtim", &self.prtim())
                .field("hcim", &self.hcim())
                .field("ptxfem", &self.ptxfem())
                .field("lpmintm", &self.lpmintm())
                .field("cidschgm", &self.cidschgm())
                .field("discint", &self.discint())
                .field("srqim", &self.srqim())
                .field("wuim", &self.wuim())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gintmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gintmsk {{ mmism: {=bool:?}, otgint: {=bool:?}, sofm: {=bool:?}, rxflvlm: {=bool:?}, nptxfem: {=bool:?}, ginakeffm: {=bool:?}, gonakeffm: {=bool:?}, esuspm: {=bool:?}, usbsuspm: {=bool:?}, usbrst: {=bool:?}, enumdnem: {=bool:?}, isoodrpm: {=bool:?}, eopfm: {=bool:?}, iepint: {=bool:?}, oepint: {=bool:?}, iisoixfrm: {=bool:?}, ipxfrm_iisooxfrm: {=bool:?}, fsuspm: {=bool:?}, rstdetm: {=bool:?}, prtim: {=bool:?}, hcim: {=bool:?}, ptxfem: {=bool:?}, lpmintm: {=bool:?}, cidschgm: {=bool:?}, discint: {=bool:?}, srqim: {=bool:?}, wuim: {=bool:?} }}",
                self.mmism(),
                self.otgint(),
                self.sofm(),
                self.rxflvlm(),
                self.nptxfem(),
                self.ginakeffm(),
                self.gonakeffm(),
                self.esuspm(),
                self.usbsuspm(),
                self.usbrst(),
                self.enumdnem(),
                self.isoodrpm(),
                self.eopfm(),
                self.iepint(),
                self.oepint(),
                self.iisoixfrm(),
                self.ipxfrm_iisooxfrm(),
                self.fsuspm(),
                self.rstdetm(),
                self.prtim(),
                self.hcim(),
                self.ptxfem(),
                self.lpmintm(),
                self.cidschgm(),
                self.discint(),
                self.srqim(),
                self.wuim()
            )
        }
    }
    #[doc = "Core interrupt register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gintsts(pub u32);
    impl Gintsts {
        #[doc = "Current mode of operation"]
        #[must_use]
        #[inline(always)]
        pub const fn cmod(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Current mode of operation"]
        #[inline(always)]
        pub const fn set_cmod(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Mode mismatch interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn mmis(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Mode mismatch interrupt"]
        #[inline(always)]
        pub const fn set_mmis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "OTG interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn otgint(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "OTG interrupt"]
        #[inline(always)]
        pub const fn set_otgint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Start of frame"]
        #[must_use]
        #[inline(always)]
        pub const fn sof(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Start of frame"]
        #[inline(always)]
        pub const fn set_sof(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "RxFIFO non-empty"]
        #[must_use]
        #[inline(always)]
        pub const fn rxflvl(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "RxFIFO non-empty"]
        #[inline(always)]
        pub const fn set_rxflvl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Non-periodic TxFIFO empty"]
        #[must_use]
        #[inline(always)]
        pub const fn nptxfe(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Non-periodic TxFIFO empty"]
        #[inline(always)]
        pub const fn set_nptxfe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Global IN non-periodic NAK effective"]
        #[must_use]
        #[inline(always)]
        pub const fn ginakeff(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Global IN non-periodic NAK effective"]
        #[inline(always)]
        pub const fn set_ginakeff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Global OUT NAK effective"]
        #[must_use]
        #[inline(always)]
        pub const fn gonakeff(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Global OUT NAK effective"]
        #[inline(always)]
        pub const fn set_gonakeff(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Early suspend"]
        #[must_use]
        #[inline(always)]
        pub const fn esusp(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Early suspend"]
        #[inline(always)]
        pub const fn set_esusp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "USB suspend"]
        #[must_use]
        #[inline(always)]
        pub const fn usbsusp(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "USB suspend"]
        #[inline(always)]
        pub const fn set_usbsusp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "USB reset"]
        #[must_use]
        #[inline(always)]
        pub const fn usbrst(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "USB reset"]
        #[inline(always)]
        pub const fn set_usbrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Enumeration done"]
        #[must_use]
        #[inline(always)]
        pub const fn enumdne(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Enumeration done"]
        #[inline(always)]
        pub const fn set_enumdne(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
        #[doc = "Isochronous OUT packet dropped interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn isoodrp(&self) -> bool {
            let val = (self.0 >> 14usize) & 0x01;
            val != 0
        }
        #[doc = "Isochronous OUT packet dropped interrupt"]
        #[inline(always)]
        pub const fn set_isoodrp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 14usize)) | (((val as u32) & 0x01) << 14usize);
        }
        #[doc = "End of periodic frame interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn eopf(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "End of periodic frame interrupt"]
        #[inline(always)]
        pub const fn set_eopf(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "IN endpoint interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn iepint(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "IN endpoint interrupt"]
        #[inline(always)]
        pub const fn set_iepint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "OUT endpoint interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn oepint(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "OUT endpoint interrupt"]
        #[inline(always)]
        pub const fn set_oepint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "Incomplete isochronous IN transfer"]
        #[must_use]
        #[inline(always)]
        pub const fn iisoixfr(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "Incomplete isochronous IN transfer"]
        #[inline(always)]
        pub const fn set_iisoixfr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Incomplete periodic transfer (host mode) / Incomplete isochronous OUT transfer (device mode)"]
        #[must_use]
        #[inline(always)]
        pub const fn ipxfr_incompisoout(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Incomplete periodic transfer (host mode) / Incomplete isochronous OUT transfer (device mode)"]
        #[inline(always)]
        pub const fn set_ipxfr_incompisoout(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "Data fetch suspended"]
        #[must_use]
        #[inline(always)]
        pub const fn datafsusp(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "Data fetch suspended"]
        #[inline(always)]
        pub const fn set_datafsusp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Reset detected"]
        #[must_use]
        #[inline(always)]
        pub const fn rstdet(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Reset detected"]
        #[inline(always)]
        pub const fn set_rstdet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Host port interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn hprtint(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Host port interrupt"]
        #[inline(always)]
        pub const fn set_hprtint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "Host channels interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn hcint(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "Host channels interrupt"]
        #[inline(always)]
        pub const fn set_hcint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Periodic TxFIFO empty"]
        #[must_use]
        #[inline(always)]
        pub const fn ptxfe(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Periodic TxFIFO empty"]
        #[inline(always)]
        pub const fn set_ptxfe(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
        #[doc = "LPM interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn lpmint(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "LPM interrupt"]
        #[inline(always)]
        pub const fn set_lpmint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
        #[doc = "Connector ID status change"]
        #[must_use]
        #[inline(always)]
        pub const fn cidschg(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Connector ID status change"]
        #[inline(always)]
        pub const fn set_cidschg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
        #[doc = "Disconnect detected interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn discint(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Disconnect detected interrupt"]
        #[inline(always)]
        pub const fn set_discint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Session request/new session detected interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn srqint(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Session request/new session detected interrupt"]
        #[inline(always)]
        pub const fn set_srqint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Resume/remote wakeup detected interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn wkupint(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Resume/remote wakeup detected interrupt"]
        #[inline(always)]
        pub const fn set_wkupint(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Gintsts {
        #[inline(always)]
        fn default() -> Gintsts {
            Gintsts(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gintsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gintsts")
                .field("cmod", &self.cmod())
                .field("mmis", &self.mmis())
                .field("otgint", &self.otgint())
                .field("sof", &self.sof())
                .field("rxflvl", &self.rxflvl())
                .field("nptxfe", &self.nptxfe())
                .field("ginakeff", &self.ginakeff())
                .field("gonakeff", &self.gonakeff())
                .field("esusp", &self.esusp())
                .field("usbsusp", &self.usbsusp())
                .field("usbrst", &self.usbrst())
                .field("enumdne", &self.enumdne())
                .field("isoodrp", &self.isoodrp())
                .field("eopf", &self.eopf())
                .field("iepint", &self.iepint())
                .field("oepint", &self.oepint())
                .field("iisoixfr", &self.iisoixfr())
                .field("ipxfr_incompisoout", &self.ipxfr_incompisoout())
                .field("datafsusp", &self.datafsusp())
                .field("rstdet", &self.rstdet())
                .field("hprtint", &self.hprtint())
                .field("hcint", &self.hcint())
                .field("ptxfe", &self.ptxfe())
                .field("lpmint", &self.lpmint())
                .field("cidschg", &self.cidschg())
                .field("discint", &self.discint())
                .field("srqint", &self.srqint())
                .field("wkupint", &self.wkupint())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gintsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gintsts {{ cmod: {=bool:?}, mmis: {=bool:?}, otgint: {=bool:?}, sof: {=bool:?}, rxflvl: {=bool:?}, nptxfe: {=bool:?}, ginakeff: {=bool:?}, gonakeff: {=bool:?}, esusp: {=bool:?}, usbsusp: {=bool:?}, usbrst: {=bool:?}, enumdne: {=bool:?}, isoodrp: {=bool:?}, eopf: {=bool:?}, iepint: {=bool:?}, oepint: {=bool:?}, iisoixfr: {=bool:?}, ipxfr_incompisoout: {=bool:?}, datafsusp: {=bool:?}, rstdet: {=bool:?}, hprtint: {=bool:?}, hcint: {=bool:?}, ptxfe: {=bool:?}, lpmint: {=bool:?}, cidschg: {=bool:?}, discint: {=bool:?}, srqint: {=bool:?}, wkupint: {=bool:?} }}",
                self.cmod(),
                self.mmis(),
                self.otgint(),
                self.sof(),
                self.rxflvl(),
                self.nptxfe(),
                self.ginakeff(),
                self.gonakeff(),
                self.esusp(),
                self.usbsusp(),
                self.usbrst(),
                self.enumdne(),
                self.isoodrp(),
                self.eopf(),
                self.iepint(),
                self.oepint(),
                self.iisoixfr(),
                self.ipxfr_incompisoout(),
                self.datafsusp(),
                self.rstdet(),
                self.hprtint(),
                self.hcint(),
                self.ptxfe(),
                self.lpmint(),
                self.cidschg(),
                self.discint(),
                self.srqint(),
                self.wkupint()
            )
        }
    }
    #[doc = "Core LPM configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Glpmcfg(pub u32);
    impl Glpmcfg {
        #[doc = "LPM support enable"]
        #[must_use]
        #[inline(always)]
        pub const fn lpmen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "LPM support enable"]
        #[inline(always)]
        pub const fn set_lpmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "LPM token acknowledge enable"]
        #[must_use]
        #[inline(always)]
        pub const fn lpmack(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "LPM token acknowledge enable"]
        #[inline(always)]
        pub const fn set_lpmack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Best effort service latency"]
        #[must_use]
        #[inline(always)]
        pub const fn besl(&self) -> u8 {
            let val = (self.0 >> 2usize) & 0x0f;
            val as u8
        }
        #[doc = "Best effort service latency"]
        #[inline(always)]
        pub const fn set_besl(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 2usize)) | (((val as u32) & 0x0f) << 2usize);
        }
        #[doc = "bRemoteWake value"]
        #[must_use]
        #[inline(always)]
        pub const fn remwake(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "bRemoteWake value"]
        #[inline(always)]
        pub const fn set_remwake(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "L1 Shallow Sleep enable"]
        #[must_use]
        #[inline(always)]
        pub const fn l1ssen(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "L1 Shallow Sleep enable"]
        #[inline(always)]
        pub const fn set_l1ssen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "BESL threshold"]
        #[must_use]
        #[inline(always)]
        pub const fn beslthrs(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0x0f;
            val as u8
        }
        #[doc = "BESL threshold"]
        #[inline(always)]
        pub const fn set_beslthrs(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 8usize)) | (((val as u32) & 0x0f) << 8usize);
        }
        #[doc = "L1 deep sleep enable"]
        #[must_use]
        #[inline(always)]
        pub const fn l1dsen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "L1 deep sleep enable"]
        #[inline(always)]
        pub const fn set_l1dsen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "LPM response"]
        #[must_use]
        #[inline(always)]
        pub const fn lpmrst(&self) -> super::vals::Lpmrsp {
            let val = (self.0 >> 13usize) & 0x03;
            super::vals::Lpmrsp::from_bits(val as u8)
        }
        #[doc = "LPM response"]
        #[inline(always)]
        pub const fn set_lpmrst(&mut self, val: super::vals::Lpmrsp) {
            self.0 = (self.0 & !(0x03 << 13usize)) | (((val.to_bits() as u32) & 0x03) << 13usize);
        }
        #[doc = "Port sleep status"]
        #[must_use]
        #[inline(always)]
        pub const fn slpsts(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Port sleep status"]
        #[inline(always)]
        pub const fn set_slpsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Sleep State Resume OK"]
        #[must_use]
        #[inline(always)]
        pub const fn l1rsmok(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Sleep State Resume OK"]
        #[inline(always)]
        pub const fn set_l1rsmok(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "LPM Channel Index"]
        #[must_use]
        #[inline(always)]
        pub const fn lpmchidx(&self) -> u8 {
            let val = (self.0 >> 17usize) & 0x0f;
            val as u8
        }
        #[doc = "LPM Channel Index"]
        #[inline(always)]
        pub const fn set_lpmchidx(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 17usize)) | (((val as u32) & 0x0f) << 17usize);
        }
        #[doc = "LPM retry count"]
        #[must_use]
        #[inline(always)]
        pub const fn lpmrcnt(&self) -> u8 {
            let val = (self.0 >> 21usize) & 0x07;
            val as u8
        }
        #[doc = "LPM retry count"]
        #[inline(always)]
        pub const fn set_lpmrcnt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 21usize)) | (((val as u32) & 0x07) << 21usize);
        }
        #[doc = "Send LPM transaction"]
        #[must_use]
        #[inline(always)]
        pub const fn sndlpm(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Send LPM transaction"]
        #[inline(always)]
        pub const fn set_sndlpm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "LPM retry count status"]
        #[must_use]
        #[inline(always)]
        pub const fn lpmrcntsts(&self) -> u8 {
            let val = (self.0 >> 25usize) & 0x07;
            val as u8
        }
        #[doc = "LPM retry count status"]
        #[inline(always)]
        pub const fn set_lpmrcntsts(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 25usize)) | (((val as u32) & 0x07) << 25usize);
        }
        #[doc = "Enable best effort service latency"]
        #[must_use]
        #[inline(always)]
        pub const fn enbesl(&self) -> bool {
            let val = (self.0 >> 28usize) & 0x01;
            val != 0
        }
        #[doc = "Enable best effort service latency"]
        #[inline(always)]
        pub const fn set_enbesl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 28usize)) | (((val as u32) & 0x01) << 28usize);
        }
    }
    impl Default for Glpmcfg {
        #[inline(always)]
        fn default() -> Glpmcfg {
            Glpmcfg(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Glpmcfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Glpmcfg")
                .field("lpmen", &self.lpmen())
                .field("lpmack", &self.lpmack())
                .field("besl", &self.besl())
                .field("remwake", &self.remwake())
                .field("l1ssen", &self.l1ssen())
                .field("beslthrs", &self.beslthrs())
                .field("l1dsen", &self.l1dsen())
                .field("lpmrst", &self.lpmrst())
                .field("slpsts", &self.slpsts())
                .field("l1rsmok", &self.l1rsmok())
                .field("lpmchidx", &self.lpmchidx())
                .field("lpmrcnt", &self.lpmrcnt())
                .field("sndlpm", &self.sndlpm())
                .field("lpmrcntsts", &self.lpmrcntsts())
                .field("enbesl", &self.enbesl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Glpmcfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Glpmcfg {{ lpmen: {=bool:?}, lpmack: {=bool:?}, besl: {=u8:?}, remwake: {=bool:?}, l1ssen: {=bool:?}, beslthrs: {=u8:?}, l1dsen: {=bool:?}, lpmrst: {:?}, slpsts: {=bool:?}, l1rsmok: {=bool:?}, lpmchidx: {=u8:?}, lpmrcnt: {=u8:?}, sndlpm: {=bool:?}, lpmrcntsts: {=u8:?}, enbesl: {=bool:?} }}",
                self.lpmen(),
                self.lpmack(),
                self.besl(),
                self.remwake(),
                self.l1ssen(),
                self.beslthrs(),
                self.l1dsen(),
                self.lpmrst(),
                self.slpsts(),
                self.l1rsmok(),
                self.lpmchidx(),
                self.lpmrcnt(),
                self.sndlpm(),
                self.lpmrcntsts(),
                self.enbesl()
            )
        }
    }
    #[doc = "Control and status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gotgctl(pub u32);
    impl Gotgctl {
        #[doc = "Session request success"]
        #[must_use]
        #[inline(always)]
        pub const fn srqscs(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Session request success"]
        #[inline(always)]
        pub const fn set_srqscs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Session request"]
        #[must_use]
        #[inline(always)]
        pub const fn srq(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Session request"]
        #[inline(always)]
        pub const fn set_srq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "VBUS valid override enable"]
        #[must_use]
        #[inline(always)]
        pub const fn vbvaloen(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "VBUS valid override enable"]
        #[inline(always)]
        pub const fn set_vbvaloen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "VBUS valid override value"]
        #[must_use]
        #[inline(always)]
        pub const fn vbvaloval(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "VBUS valid override value"]
        #[inline(always)]
        pub const fn set_vbvaloval(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "A-peripheral session valid override enable"]
        #[must_use]
        #[inline(always)]
        pub const fn avaloen(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "A-peripheral session valid override enable"]
        #[inline(always)]
        pub const fn set_avaloen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "A-peripheral session valid override value"]
        #[must_use]
        #[inline(always)]
        pub const fn avaloval(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "A-peripheral session valid override value"]
        #[inline(always)]
        pub const fn set_avaloval(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "B-peripheral session valid override enable"]
        #[must_use]
        #[inline(always)]
        pub const fn bvaloen(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "B-peripheral session valid override enable"]
        #[inline(always)]
        pub const fn set_bvaloen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "B-peripheral session valid override value"]
        #[must_use]
        #[inline(always)]
        pub const fn bvaloval(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "B-peripheral session valid override value"]
        #[inline(always)]
        pub const fn set_bvaloval(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Host negotiation success"]
        #[must_use]
        #[inline(always)]
        pub const fn hngscs(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Host negotiation success"]
        #[inline(always)]
        pub const fn set_hngscs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "HNP request"]
        #[must_use]
        #[inline(always)]
        pub const fn hnprq(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "HNP request"]
        #[inline(always)]
        pub const fn set_hnprq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Host set HNP enable"]
        #[must_use]
        #[inline(always)]
        pub const fn hshnpen(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Host set HNP enable"]
        #[inline(always)]
        pub const fn set_hshnpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Device HNP enabled"]
        #[must_use]
        #[inline(always)]
        pub const fn dhnpen(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Device HNP enabled"]
        #[inline(always)]
        pub const fn set_dhnpen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Embedded host enable"]
        #[must_use]
        #[inline(always)]
        pub const fn ehen(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Embedded host enable"]
        #[inline(always)]
        pub const fn set_ehen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Connector ID status"]
        #[must_use]
        #[inline(always)]
        pub const fn cidsts(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Connector ID status"]
        #[inline(always)]
        pub const fn set_cidsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Long/short debounce time"]
        #[must_use]
        #[inline(always)]
        pub const fn dbct(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Long/short debounce time"]
        #[inline(always)]
        pub const fn set_dbct(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "A-session valid"]
        #[must_use]
        #[inline(always)]
        pub const fn asvld(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "A-session valid"]
        #[inline(always)]
        pub const fn set_asvld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "B-session valid"]
        #[must_use]
        #[inline(always)]
        pub const fn bsvld(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "B-session valid"]
        #[inline(always)]
        pub const fn set_bsvld(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "OTG version (0: OTG 1.3, 1: OTG 2.0). Not available on F1/F2/F4."]
        #[must_use]
        #[inline(always)]
        pub const fn otgver(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "OTG version (0: OTG 1.3, 1: OTG 2.0). Not available on F1/F2/F4."]
        #[inline(always)]
        pub const fn set_otgver(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "Current mode of operation (0: device, 1: host). Not available on F1/F2/F4."]
        #[must_use]
        #[inline(always)]
        pub const fn curmod(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "Current mode of operation (0: device, 1: host). Not available on F1/F2/F4."]
        #[inline(always)]
        pub const fn set_curmod(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
    }
    impl Default for Gotgctl {
        #[inline(always)]
        fn default() -> Gotgctl {
            Gotgctl(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gotgctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gotgctl")
                .field("srqscs", &self.srqscs())
                .field("srq", &self.srq())
                .field("vbvaloen", &self.vbvaloen())
                .field("vbvaloval", &self.vbvaloval())
                .field("avaloen", &self.avaloen())
                .field("avaloval", &self.avaloval())
                .field("bvaloen", &self.bvaloen())
                .field("bvaloval", &self.bvaloval())
                .field("hngscs", &self.hngscs())
                .field("hnprq", &self.hnprq())
                .field("hshnpen", &self.hshnpen())
                .field("dhnpen", &self.dhnpen())
                .field("ehen", &self.ehen())
                .field("cidsts", &self.cidsts())
                .field("dbct", &self.dbct())
                .field("asvld", &self.asvld())
                .field("bsvld", &self.bsvld())
                .field("otgver", &self.otgver())
                .field("curmod", &self.curmod())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gotgctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gotgctl {{ srqscs: {=bool:?}, srq: {=bool:?}, vbvaloen: {=bool:?}, vbvaloval: {=bool:?}, avaloen: {=bool:?}, avaloval: {=bool:?}, bvaloen: {=bool:?}, bvaloval: {=bool:?}, hngscs: {=bool:?}, hnprq: {=bool:?}, hshnpen: {=bool:?}, dhnpen: {=bool:?}, ehen: {=bool:?}, cidsts: {=bool:?}, dbct: {=bool:?}, asvld: {=bool:?}, bsvld: {=bool:?}, otgver: {=bool:?}, curmod: {=bool:?} }}",
                self.srqscs(),
                self.srq(),
                self.vbvaloen(),
                self.vbvaloval(),
                self.avaloen(),
                self.avaloval(),
                self.bvaloen(),
                self.bvaloval(),
                self.hngscs(),
                self.hnprq(),
                self.hshnpen(),
                self.dhnpen(),
                self.ehen(),
                self.cidsts(),
                self.dbct(),
                self.asvld(),
                self.bsvld(),
                self.otgver(),
                self.curmod()
            )
        }
    }
    #[doc = "Interrupt register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gotgint(pub u32);
    impl Gotgint {
        #[doc = "Session end detected"]
        #[must_use]
        #[inline(always)]
        pub const fn sedet(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Session end detected"]
        #[inline(always)]
        pub const fn set_sedet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Session request success status change"]
        #[must_use]
        #[inline(always)]
        pub const fn srsschg(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Session request success status change"]
        #[inline(always)]
        pub const fn set_srsschg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Host negotiation success status change"]
        #[must_use]
        #[inline(always)]
        pub const fn hnsschg(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Host negotiation success status change"]
        #[inline(always)]
        pub const fn set_hnsschg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Host negotiation detected"]
        #[must_use]
        #[inline(always)]
        pub const fn hngdet(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Host negotiation detected"]
        #[inline(always)]
        pub const fn set_hngdet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "A-device timeout change"]
        #[must_use]
        #[inline(always)]
        pub const fn adtochg(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "A-device timeout change"]
        #[inline(always)]
        pub const fn set_adtochg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "Debounce done"]
        #[must_use]
        #[inline(always)]
        pub const fn dbcdne(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "Debounce done"]
        #[inline(always)]
        pub const fn set_dbcdne(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
    }
    impl Default for Gotgint {
        #[inline(always)]
        fn default() -> Gotgint {
            Gotgint(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gotgint {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gotgint")
                .field("sedet", &self.sedet())
                .field("srsschg", &self.srsschg())
                .field("hnsschg", &self.hnsschg())
                .field("hngdet", &self.hngdet())
                .field("adtochg", &self.adtochg())
                .field("dbcdne", &self.dbcdne())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gotgint {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gotgint {{ sedet: {=bool:?}, srsschg: {=bool:?}, hnsschg: {=bool:?}, hngdet: {=bool:?}, adtochg: {=bool:?}, dbcdne: {=bool:?} }}",
                self.sedet(),
                self.srsschg(),
                self.hnsschg(),
                self.hngdet(),
                self.adtochg(),
                self.dbcdne()
            )
        }
    }
    #[doc = "Power down register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gpwrdn(pub u32);
    impl Gpwrdn {
        #[doc = "ADP module enable"]
        #[must_use]
        #[inline(always)]
        pub const fn adpmen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "ADP module enable"]
        #[inline(always)]
        pub const fn set_adpmen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "ADP interrupt flag"]
        #[must_use]
        #[inline(always)]
        pub const fn adpif(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "ADP interrupt flag"]
        #[inline(always)]
        pub const fn set_adpif(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
    }
    impl Default for Gpwrdn {
        #[inline(always)]
        fn default() -> Gpwrdn {
            Gpwrdn(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gpwrdn {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gpwrdn")
                .field("adpmen", &self.adpmen())
                .field("adpif", &self.adpif())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gpwrdn {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gpwrdn {{ adpmen: {=bool:?}, adpif: {=bool:?} }}",
                self.adpmen(),
                self.adpif()
            )
        }
    }
    #[doc = "Reset register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Grstctl(pub u32);
    impl Grstctl {
        #[doc = "Core soft reset"]
        #[must_use]
        #[inline(always)]
        pub const fn csrst(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Core soft reset"]
        #[inline(always)]
        pub const fn set_csrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "HCLK soft reset"]
        #[must_use]
        #[inline(always)]
        pub const fn hsrst(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "HCLK soft reset"]
        #[inline(always)]
        pub const fn set_hsrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Host frame counter reset"]
        #[must_use]
        #[inline(always)]
        pub const fn fcrst(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Host frame counter reset"]
        #[inline(always)]
        pub const fn set_fcrst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "RxFIFO flush"]
        #[must_use]
        #[inline(always)]
        pub const fn rxfflsh(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "RxFIFO flush"]
        #[inline(always)]
        pub const fn set_rxfflsh(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "TxFIFO flush"]
        #[must_use]
        #[inline(always)]
        pub const fn txfflsh(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "TxFIFO flush"]
        #[inline(always)]
        pub const fn set_txfflsh(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "TxFIFO number"]
        #[must_use]
        #[inline(always)]
        pub const fn txfnum(&self) -> u8 {
            let val = (self.0 >> 6usize) & 0x1f;
            val as u8
        }
        #[doc = "TxFIFO number"]
        #[inline(always)]
        pub const fn set_txfnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x1f << 6usize)) | (((val as u32) & 0x1f) << 6usize);
        }
        #[doc = "Core soft reset done, cleared by the application along with CSRST (only on WBA6 and H5E/H5F)"]
        #[must_use]
        #[inline(always)]
        pub const fn csrstdone(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Core soft reset done, cleared by the application along with CSRST (only on WBA6 and H5E/H5F)"]
        #[inline(always)]
        pub const fn set_csrstdone(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "DMA request signal enabled for USB OTG HS"]
        #[must_use]
        #[inline(always)]
        pub const fn dmareq(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "DMA request signal enabled for USB OTG HS"]
        #[inline(always)]
        pub const fn set_dmareq(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "AHB master idle"]
        #[must_use]
        #[inline(always)]
        pub const fn ahbidl(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "AHB master idle"]
        #[inline(always)]
        pub const fn set_ahbidl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Grstctl {
        #[inline(always)]
        fn default() -> Grstctl {
            Grstctl(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Grstctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Grstctl")
                .field("csrst", &self.csrst())
                .field("hsrst", &self.hsrst())
                .field("fcrst", &self.fcrst())
                .field("rxfflsh", &self.rxfflsh())
                .field("txfflsh", &self.txfflsh())
                .field("txfnum", &self.txfnum())
                .field("csrstdone", &self.csrstdone())
                .field("dmareq", &self.dmareq())
                .field("ahbidl", &self.ahbidl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Grstctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Grstctl {{ csrst: {=bool:?}, hsrst: {=bool:?}, fcrst: {=bool:?}, rxfflsh: {=bool:?}, txfflsh: {=bool:?}, txfnum: {=u8:?}, csrstdone: {=bool:?}, dmareq: {=bool:?}, ahbidl: {=bool:?} }}",
                self.csrst(),
                self.hsrst(),
                self.fcrst(),
                self.rxfflsh(),
                self.txfflsh(),
                self.txfnum(),
                self.csrstdone(),
                self.dmareq(),
                self.ahbidl()
            )
        }
    }
    #[doc = "Receive FIFO size register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Grxfsiz(pub u32);
    impl Grxfsiz {
        #[doc = "RxFIFO depth"]
        #[must_use]
        #[inline(always)]
        pub const fn rxfd(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "RxFIFO depth"]
        #[inline(always)]
        pub const fn set_rxfd(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Grxfsiz {
        #[inline(always)]
        fn default() -> Grxfsiz {
            Grxfsiz(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Grxfsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Grxfsiz").field("rxfd", &self.rxfd()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Grxfsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Grxfsiz {{ rxfd: {=u16:?} }}", self.rxfd())
        }
    }
    #[doc = "Status read and pop register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Grxsts(pub u32);
    impl Grxsts {
        #[doc = "Endpoint number (device mode) / Channel number (host mode)"]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint number (device mode) / Channel number (host mode)"]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 0usize)) | (((val as u32) & 0x0f) << 0usize);
        }
        #[doc = "Byte count"]
        #[must_use]
        #[inline(always)]
        pub const fn bcnt(&self) -> u16 {
            let val = (self.0 >> 4usize) & 0x07ff;
            val as u16
        }
        #[doc = "Byte count"]
        #[inline(always)]
        pub const fn set_bcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 4usize)) | (((val as u32) & 0x07ff) << 4usize);
        }
        #[doc = "Data PID"]
        #[must_use]
        #[inline(always)]
        pub const fn dpid(&self) -> super::vals::Dpid {
            let val = (self.0 >> 15usize) & 0x03;
            super::vals::Dpid::from_bits(val as u8)
        }
        #[doc = "Data PID"]
        #[inline(always)]
        pub const fn set_dpid(&mut self, val: super::vals::Dpid) {
            self.0 = (self.0 & !(0x03 << 15usize)) | (((val.to_bits() as u32) & 0x03) << 15usize);
        }
        #[doc = "Packet status (device mode)"]
        #[must_use]
        #[inline(always)]
        pub const fn pktstsd(&self) -> super::vals::Pktstsd {
            let val = (self.0 >> 17usize) & 0x0f;
            super::vals::Pktstsd::from_bits(val as u8)
        }
        #[doc = "Packet status (device mode)"]
        #[inline(always)]
        pub const fn set_pktstsd(&mut self, val: super::vals::Pktstsd) {
            self.0 = (self.0 & !(0x0f << 17usize)) | (((val.to_bits() as u32) & 0x0f) << 17usize);
        }
        #[doc = "Packet status (host mode)"]
        #[must_use]
        #[inline(always)]
        pub const fn pktstsh(&self) -> super::vals::Pktstsh {
            let val = (self.0 >> 17usize) & 0x0f;
            super::vals::Pktstsh::from_bits(val as u8)
        }
        #[doc = "Packet status (host mode)"]
        #[inline(always)]
        pub const fn set_pktstsh(&mut self, val: super::vals::Pktstsh) {
            self.0 = (self.0 & !(0x0f << 17usize)) | (((val.to_bits() as u32) & 0x0f) << 17usize);
        }
        #[doc = "Frame number (device mode)"]
        #[must_use]
        #[inline(always)]
        pub const fn frmnum(&self) -> u8 {
            let val = (self.0 >> 21usize) & 0x0f;
            val as u8
        }
        #[doc = "Frame number (device mode)"]
        #[inline(always)]
        pub const fn set_frmnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 21usize)) | (((val as u32) & 0x0f) << 21usize);
        }
        #[doc = "Status phase start (device mode). Not available on F1/F2/F4."]
        #[must_use]
        #[inline(always)]
        pub const fn stsphst(&self) -> bool {
            let val = (self.0 >> 27usize) & 0x01;
            val != 0
        }
        #[doc = "Status phase start (device mode). Not available on F1/F2/F4."]
        #[inline(always)]
        pub const fn set_stsphst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 27usize)) | (((val as u32) & 0x01) << 27usize);
        }
    }
    impl Default for Grxsts {
        #[inline(always)]
        fn default() -> Grxsts {
            Grxsts(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Grxsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Grxsts")
                .field("epnum", &self.epnum())
                .field("bcnt", &self.bcnt())
                .field("dpid", &self.dpid())
                .field("pktstsd", &self.pktstsd())
                .field("pktstsh", &self.pktstsh())
                .field("frmnum", &self.frmnum())
                .field("stsphst", &self.stsphst())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Grxsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Grxsts {{ epnum: {=u8:?}, bcnt: {=u16:?}, dpid: {:?}, pktstsd: {:?}, pktstsh: {:?}, frmnum: {=u8:?}, stsphst: {=bool:?} }}",
                self.epnum(),
                self.bcnt(),
                self.dpid(),
                self.pktstsd(),
                self.pktstsh(),
                self.frmnum(),
                self.stsphst()
            )
        }
    }
    #[doc = "USB configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Gusbcfg(pub u32);
    impl Gusbcfg {
        #[doc = "FS timeout calibration"]
        #[must_use]
        #[inline(always)]
        pub const fn tocal(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x07;
            val as u8
        }
        #[doc = "FS timeout calibration"]
        #[inline(always)]
        pub const fn set_tocal(&mut self, val: u8) {
            self.0 = (self.0 & !(0x07 << 0usize)) | (((val as u32) & 0x07) << 0usize);
        }
        #[doc = "Select high speed interface: 0: UTMI (internal HS PHY), 1: ULPI (only on F72x/F73x)"]
        #[must_use]
        #[inline(always)]
        pub const fn ulpissel(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Select high speed interface: 0: UTMI (internal HS PHY), 1: ULPI (only on F72x/F73x)"]
        #[inline(always)]
        pub const fn set_ulpissel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Full-speed internal serial transceiver enable"]
        #[must_use]
        #[inline(always)]
        pub const fn physel(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Full-speed internal serial transceiver enable"]
        #[inline(always)]
        pub const fn set_physel(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "SRP-capable"]
        #[must_use]
        #[inline(always)]
        pub const fn srpcap(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "SRP-capable"]
        #[inline(always)]
        pub const fn set_srpcap(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "HNP-capable"]
        #[must_use]
        #[inline(always)]
        pub const fn hnpcap(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "HNP-capable"]
        #[inline(always)]
        pub const fn set_hnpcap(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "USB turnaround time"]
        #[must_use]
        #[inline(always)]
        pub const fn trdt(&self) -> u8 {
            let val = (self.0 >> 10usize) & 0x0f;
            val as u8
        }
        #[doc = "USB turnaround time"]
        #[inline(always)]
        pub const fn set_trdt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 10usize)) | (((val as u32) & 0x0f) << 10usize);
        }
        #[doc = "PHY Low-power clock select"]
        #[must_use]
        #[inline(always)]
        pub const fn phylpcs(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "PHY Low-power clock select"]
        #[inline(always)]
        pub const fn set_phylpcs(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "ULPI FS/LS select"]
        #[must_use]
        #[inline(always)]
        pub const fn ulpifsls(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "ULPI FS/LS select"]
        #[inline(always)]
        pub const fn set_ulpifsls(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "ULPI Auto-resume"]
        #[must_use]
        #[inline(always)]
        pub const fn ulpiar(&self) -> bool {
            let val = (self.0 >> 18usize) & 0x01;
            val != 0
        }
        #[doc = "ULPI Auto-resume"]
        #[inline(always)]
        pub const fn set_ulpiar(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 18usize)) | (((val as u32) & 0x01) << 18usize);
        }
        #[doc = "ULPI Clock SuspendM"]
        #[must_use]
        #[inline(always)]
        pub const fn ulpicsm(&self) -> bool {
            let val = (self.0 >> 19usize) & 0x01;
            val != 0
        }
        #[doc = "ULPI Clock SuspendM"]
        #[inline(always)]
        pub const fn set_ulpicsm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 19usize)) | (((val as u32) & 0x01) << 19usize);
        }
        #[doc = "ULPI External VBUS Drive"]
        #[must_use]
        #[inline(always)]
        pub const fn ulpievbusd(&self) -> bool {
            let val = (self.0 >> 20usize) & 0x01;
            val != 0
        }
        #[doc = "ULPI External VBUS Drive"]
        #[inline(always)]
        pub const fn set_ulpievbusd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 20usize)) | (((val as u32) & 0x01) << 20usize);
        }
        #[doc = "ULPI external VBUS indicator"]
        #[must_use]
        #[inline(always)]
        pub const fn ulpievbusi(&self) -> bool {
            let val = (self.0 >> 21usize) & 0x01;
            val != 0
        }
        #[doc = "ULPI external VBUS indicator"]
        #[inline(always)]
        pub const fn set_ulpievbusi(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 21usize)) | (((val as u32) & 0x01) << 21usize);
        }
        #[doc = "TermSel DLine pulsing selection"]
        #[must_use]
        #[inline(always)]
        pub const fn tsdps(&self) -> bool {
            let val = (self.0 >> 22usize) & 0x01;
            val != 0
        }
        #[doc = "TermSel DLine pulsing selection"]
        #[inline(always)]
        pub const fn set_tsdps(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 22usize)) | (((val as u32) & 0x01) << 22usize);
        }
        #[doc = "Indicator complement"]
        #[must_use]
        #[inline(always)]
        pub const fn pcci(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Indicator complement"]
        #[inline(always)]
        pub const fn set_pcci(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Indicator pass through"]
        #[must_use]
        #[inline(always)]
        pub const fn ptci(&self) -> bool {
            let val = (self.0 >> 24usize) & 0x01;
            val != 0
        }
        #[doc = "Indicator pass through"]
        #[inline(always)]
        pub const fn set_ptci(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 24usize)) | (((val as u32) & 0x01) << 24usize);
        }
        #[doc = "ULPI interface protect disable"]
        #[must_use]
        #[inline(always)]
        pub const fn ulpiipd(&self) -> bool {
            let val = (self.0 >> 25usize) & 0x01;
            val != 0
        }
        #[doc = "ULPI interface protect disable"]
        #[inline(always)]
        pub const fn set_ulpiipd(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 25usize)) | (((val as u32) & 0x01) << 25usize);
        }
        #[doc = "Force host mode"]
        #[must_use]
        #[inline(always)]
        pub const fn fhmod(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Force host mode"]
        #[inline(always)]
        pub const fn set_fhmod(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Force device mode"]
        #[must_use]
        #[inline(always)]
        pub const fn fdmod(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Force device mode"]
        #[inline(always)]
        pub const fn set_fdmod(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Corrupt Tx packet"]
        #[must_use]
        #[inline(always)]
        pub const fn ctxpkt(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Corrupt Tx packet"]
        #[inline(always)]
        pub const fn set_ctxpkt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Gusbcfg {
        #[inline(always)]
        fn default() -> Gusbcfg {
            Gusbcfg(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Gusbcfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Gusbcfg")
                .field("tocal", &self.tocal())
                .field("ulpissel", &self.ulpissel())
                .field("physel", &self.physel())
                .field("srpcap", &self.srpcap())
                .field("hnpcap", &self.hnpcap())
                .field("trdt", &self.trdt())
                .field("phylpcs", &self.phylpcs())
                .field("ulpifsls", &self.ulpifsls())
                .field("ulpiar", &self.ulpiar())
                .field("ulpicsm", &self.ulpicsm())
                .field("ulpievbusd", &self.ulpievbusd())
                .field("ulpievbusi", &self.ulpievbusi())
                .field("tsdps", &self.tsdps())
                .field("pcci", &self.pcci())
                .field("ptci", &self.ptci())
                .field("ulpiipd", &self.ulpiipd())
                .field("fhmod", &self.fhmod())
                .field("fdmod", &self.fdmod())
                .field("ctxpkt", &self.ctxpkt())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Gusbcfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Gusbcfg {{ tocal: {=u8:?}, ulpissel: {=bool:?}, physel: {=bool:?}, srpcap: {=bool:?}, hnpcap: {=bool:?}, trdt: {=u8:?}, phylpcs: {=bool:?}, ulpifsls: {=bool:?}, ulpiar: {=bool:?}, ulpicsm: {=bool:?}, ulpievbusd: {=bool:?}, ulpievbusi: {=bool:?}, tsdps: {=bool:?}, pcci: {=bool:?}, ptci: {=bool:?}, ulpiipd: {=bool:?}, fhmod: {=bool:?}, fdmod: {=bool:?}, ctxpkt: {=bool:?} }}",
                self.tocal(),
                self.ulpissel(),
                self.physel(),
                self.srpcap(),
                self.hnpcap(),
                self.trdt(),
                self.phylpcs(),
                self.ulpifsls(),
                self.ulpiar(),
                self.ulpicsm(),
                self.ulpievbusd(),
                self.ulpievbusi(),
                self.tsdps(),
                self.pcci(),
                self.ptci(),
                self.ulpiipd(),
                self.fhmod(),
                self.fdmod(),
                self.ctxpkt()
            )
        }
    }
    #[doc = "Host all channels interrupt register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Haint(pub u32);
    impl Haint {
        #[doc = "Channel interrupts"]
        #[must_use]
        #[inline(always)]
        pub const fn haint(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Channel interrupts"]
        #[inline(always)]
        pub const fn set_haint(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Haint {
        #[inline(always)]
        fn default() -> Haint {
            Haint(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Haint {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Haint").field("haint", &self.haint()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Haint {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Haint {{ haint: {=u16:?} }}", self.haint())
        }
    }
    #[doc = "Host all channels interrupt mask register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Haintmsk(pub u32);
    impl Haintmsk {
        #[doc = "Channel interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn haintm(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Channel interrupt mask"]
        #[inline(always)]
        pub const fn set_haintm(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
    }
    impl Default for Haintmsk {
        #[inline(always)]
        fn default() -> Haintmsk {
            Haintmsk(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Haintmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Haintmsk").field("haintm", &self.haintm()).finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Haintmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(f, "Haintmsk {{ haintm: {=u16:?} }}", self.haintm())
        }
    }
    #[doc = "Host channel characteristics register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hcchar(pub u32);
    impl Hcchar {
        #[doc = "Maximum packet size"]
        #[must_use]
        #[inline(always)]
        pub const fn mpsiz(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0x07ff;
            val as u16
        }
        #[doc = "Maximum packet size"]
        #[inline(always)]
        pub const fn set_mpsiz(&mut self, val: u16) {
            self.0 = (self.0 & !(0x07ff << 0usize)) | (((val as u32) & 0x07ff) << 0usize);
        }
        #[doc = "Endpoint number"]
        #[must_use]
        #[inline(always)]
        pub const fn epnum(&self) -> u8 {
            let val = (self.0 >> 11usize) & 0x0f;
            val as u8
        }
        #[doc = "Endpoint number"]
        #[inline(always)]
        pub const fn set_epnum(&mut self, val: u8) {
            self.0 = (self.0 & !(0x0f << 11usize)) | (((val as u32) & 0x0f) << 11usize);
        }
        #[doc = "Endpoint direction"]
        #[must_use]
        #[inline(always)]
        pub const fn epdir(&self) -> bool {
            let val = (self.0 >> 15usize) & 0x01;
            val != 0
        }
        #[doc = "Endpoint direction"]
        #[inline(always)]
        pub const fn set_epdir(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 15usize)) | (((val as u32) & 0x01) << 15usize);
        }
        #[doc = "Low-speed device"]
        #[must_use]
        #[inline(always)]
        pub const fn lsdev(&self) -> bool {
            let val = (self.0 >> 17usize) & 0x01;
            val != 0
        }
        #[doc = "Low-speed device"]
        #[inline(always)]
        pub const fn set_lsdev(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 17usize)) | (((val as u32) & 0x01) << 17usize);
        }
        #[doc = "Endpoint type"]
        #[must_use]
        #[inline(always)]
        pub const fn eptyp(&self) -> super::vals::Eptyp {
            let val = (self.0 >> 18usize) & 0x03;
            super::vals::Eptyp::from_bits(val as u8)
        }
        #[doc = "Endpoint type"]
        #[inline(always)]
        pub const fn set_eptyp(&mut self, val: super::vals::Eptyp) {
            self.0 = (self.0 & !(0x03 << 18usize)) | (((val.to_bits() as u32) & 0x03) << 18usize);
        }
        #[doc = "Multicount"]
        #[must_use]
        #[inline(always)]
        pub const fn mcnt(&self) -> u8 {
            let val = (self.0 >> 20usize) & 0x03;
            val as u8
        }
        #[doc = "Multicount"]
        #[inline(always)]
        pub const fn set_mcnt(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 20usize)) | (((val as u32) & 0x03) << 20usize);
        }
        #[doc = "Device address"]
        #[must_use]
        #[inline(always)]
        pub const fn dad(&self) -> u8 {
            let val = (self.0 >> 22usize) & 0x7f;
            val as u8
        }
        #[doc = "Device address"]
        #[inline(always)]
        pub const fn set_dad(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 22usize)) | (((val as u32) & 0x7f) << 22usize);
        }
        #[doc = "Odd frame (request iso/interrupt transaction to be performed on odd micro-frame)"]
        #[must_use]
        #[inline(always)]
        pub const fn oddfrm(&self) -> bool {
            let val = (self.0 >> 29usize) & 0x01;
            val != 0
        }
        #[doc = "Odd frame (request iso/interrupt transaction to be performed on odd micro-frame)"]
        #[inline(always)]
        pub const fn set_oddfrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 29usize)) | (((val as u32) & 0x01) << 29usize);
        }
        #[doc = "Channel disable"]
        #[must_use]
        #[inline(always)]
        pub const fn chdis(&self) -> bool {
            let val = (self.0 >> 30usize) & 0x01;
            val != 0
        }
        #[doc = "Channel disable"]
        #[inline(always)]
        pub const fn set_chdis(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 30usize)) | (((val as u32) & 0x01) << 30usize);
        }
        #[doc = "Channel enable"]
        #[must_use]
        #[inline(always)]
        pub const fn chena(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Channel enable"]
        #[inline(always)]
        pub const fn set_chena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hcchar {
        #[inline(always)]
        fn default() -> Hcchar {
            Hcchar(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hcchar {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hcchar")
                .field("mpsiz", &self.mpsiz())
                .field("epnum", &self.epnum())
                .field("epdir", &self.epdir())
                .field("lsdev", &self.lsdev())
                .field("eptyp", &self.eptyp())
                .field("mcnt", &self.mcnt())
                .field("dad", &self.dad())
                .field("oddfrm", &self.oddfrm())
                .field("chdis", &self.chdis())
                .field("chena", &self.chena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hcchar {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hcchar {{ mpsiz: {=u16:?}, epnum: {=u8:?}, epdir: {=bool:?}, lsdev: {=bool:?}, eptyp: {:?}, mcnt: {=u8:?}, dad: {=u8:?}, oddfrm: {=bool:?}, chdis: {=bool:?}, chena: {=bool:?} }}",
                self.mpsiz(),
                self.epnum(),
                self.epdir(),
                self.lsdev(),
                self.eptyp(),
                self.mcnt(),
                self.dad(),
                self.oddfrm(),
                self.chdis(),
                self.chena()
            )
        }
    }
    #[doc = "Host channel DMA config register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hcdma(pub u32);
    impl Hcdma {
        #[doc = "QTD list base address"]
        #[must_use]
        #[inline(always)]
        pub const fn qtdaddr(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0xffff_ffff;
            val as u32
        }
        #[doc = "QTD list base address"]
        #[inline(always)]
        pub const fn set_qtdaddr(&mut self, val: u32) {
            self.0 = (self.0 & !(0xffff_ffff << 0usize)) | (((val as u32) & 0xffff_ffff) << 0usize);
        }
        #[doc = "Current QTD (transfer descriptor) index. 6 bits (8:3) for non-isochronous channels only; for isochronous channels the CTD field spans bits (N-1):3 with N = 4 to 11."]
        #[must_use]
        #[inline(always)]
        pub const fn cqtd(&self) -> u8 {
            let val = (self.0 >> 3usize) & 0x3f;
            val as u8
        }
        #[doc = "Current QTD (transfer descriptor) index. 6 bits (8:3) for non-isochronous channels only; for isochronous channels the CTD field spans bits (N-1):3 with N = 4 to 11."]
        #[inline(always)]
        pub const fn set_cqtd(&mut self, val: u8) {
            self.0 = (self.0 & !(0x3f << 3usize)) | (((val as u32) & 0x3f) << 3usize);
        }
    }
    impl Default for Hcdma {
        #[inline(always)]
        fn default() -> Hcdma {
            Hcdma(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hcdma {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hcdma")
                .field("qtdaddr", &self.qtdaddr())
                .field("cqtd", &self.cqtd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hcdma {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hcdma {{ qtdaddr: {=u32:?}, cqtd: {=u8:?} }}",
                self.qtdaddr(),
                self.cqtd()
            )
        }
    }
    #[doc = "Host configuration register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hcfg(pub u32);
    impl Hcfg {
        #[doc = "FS/LS PHY clock select"]
        #[must_use]
        #[inline(always)]
        pub const fn fslspcs(&self) -> super::vals::Fslspcs {
            let val = (self.0 >> 0usize) & 0x03;
            super::vals::Fslspcs::from_bits(val as u8)
        }
        #[doc = "FS/LS PHY clock select"]
        #[inline(always)]
        pub const fn set_fslspcs(&mut self, val: super::vals::Fslspcs) {
            self.0 = (self.0 & !(0x03 << 0usize)) | (((val.to_bits() as u32) & 0x03) << 0usize);
        }
        #[doc = "FS- and LS-only support"]
        #[must_use]
        #[inline(always)]
        pub const fn fslss(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "FS- and LS-only support"]
        #[inline(always)]
        pub const fn set_fslss(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Descriptor DMA-mode enable (qtd)"]
        #[must_use]
        #[inline(always)]
        pub const fn descdma(&self) -> bool {
            let val = (self.0 >> 23usize) & 0x01;
            val != 0
        }
        #[doc = "Descriptor DMA-mode enable (qtd)"]
        #[inline(always)]
        pub const fn set_descdma(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 23usize)) | (((val as u32) & 0x01) << 23usize);
        }
        #[doc = "Frame list length. RM0399/RM0433/RM0455/RM0468 document 01: 8, 10: 16, 11: 32 entries (00 reserved); the enum follows the Synopsys databook encoding (unverified on silicon)."]
        #[must_use]
        #[inline(always)]
        pub const fn frlistlen(&self) -> super::vals::Frlistlen {
            let val = (self.0 >> 24usize) & 0x03;
            super::vals::Frlistlen::from_bits(val as u8)
        }
        #[doc = "Frame list length. RM0399/RM0433/RM0455/RM0468 document 01: 8, 10: 16, 11: 32 entries (00 reserved); the enum follows the Synopsys databook encoding (unverified on silicon)."]
        #[inline(always)]
        pub const fn set_frlistlen(&mut self, val: super::vals::Frlistlen) {
            self.0 = (self.0 & !(0x03 << 24usize)) | (((val.to_bits() as u32) & 0x03) << 24usize);
        }
        #[doc = "Period scheduling enable"]
        #[must_use]
        #[inline(always)]
        pub const fn perschedena(&self) -> bool {
            let val = (self.0 >> 26usize) & 0x01;
            val != 0
        }
        #[doc = "Period scheduling enable"]
        #[inline(always)]
        pub const fn set_perschedena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 26usize)) | (((val as u32) & 0x01) << 26usize);
        }
    }
    impl Default for Hcfg {
        #[inline(always)]
        fn default() -> Hcfg {
            Hcfg(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hcfg {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hcfg")
                .field("fslspcs", &self.fslspcs())
                .field("fslss", &self.fslss())
                .field("descdma", &self.descdma())
                .field("frlistlen", &self.frlistlen())
                .field("perschedena", &self.perschedena())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hcfg {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hcfg {{ fslspcs: {:?}, fslss: {=bool:?}, descdma: {=bool:?}, frlistlen: {:?}, perschedena: {=bool:?} }}",
                self.fslspcs(),
                self.fslss(),
                self.descdma(),
                self.frlistlen(),
                self.perschedena()
            )
        }
    }
    #[doc = "Host channel interrupt register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hcint(pub u32);
    impl Hcint {
        #[doc = "Transfer completed"]
        #[must_use]
        #[inline(always)]
        pub const fn xfrc(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer completed"]
        #[inline(always)]
        pub const fn set_xfrc(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel halted"]
        #[must_use]
        #[inline(always)]
        pub const fn chh(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel halted"]
        #[inline(always)]
        pub const fn set_chh(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB error"]
        #[must_use]
        #[inline(always)]
        pub const fn ahberr(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB error"]
        #[inline(always)]
        pub const fn set_ahberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL response received interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn stall(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL response received interrupt"]
        #[inline(always)]
        pub const fn set_stall(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK response received interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn nak(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK response received interrupt"]
        #[inline(always)]
        pub const fn set_nak(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK response received/transmitted interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn ack(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK response received/transmitted interrupt"]
        #[inline(always)]
        pub const fn set_ack(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Not yet ready response received interrupt"]
        #[must_use]
        #[inline(always)]
        pub const fn nyet(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Not yet ready response received interrupt"]
        #[inline(always)]
        pub const fn set_nyet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Transaction error"]
        #[must_use]
        #[inline(always)]
        pub const fn txerr(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction error"]
        #[inline(always)]
        pub const fn set_txerr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble error"]
        #[must_use]
        #[inline(always)]
        pub const fn bberr(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble error"]
        #[inline(always)]
        pub const fn set_bberr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame overrun"]
        #[must_use]
        #[inline(always)]
        pub const fn frmor(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame overrun"]
        #[inline(always)]
        pub const fn set_frmor(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data toggle error"]
        #[must_use]
        #[inline(always)]
        pub const fn dterr(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data toggle error"]
        #[inline(always)]
        pub const fn set_dterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Buffer not available interrupt (only on H7)"]
        #[must_use]
        #[inline(always)]
        pub const fn bna(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Buffer not available interrupt (only on H7)"]
        #[inline(always)]
        pub const fn set_bna(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Excessive transaction error (only on H7)"]
        #[must_use]
        #[inline(always)]
        pub const fn xcsxacterr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Excessive transaction error (only on H7)"]
        #[inline(always)]
        pub const fn set_xcsxacterr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Descriptor rollover interrupt (only on H7)"]
        #[must_use]
        #[inline(always)]
        pub const fn desclstroll(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Descriptor rollover interrupt (only on H7)"]
        #[inline(always)]
        pub const fn set_desclstroll(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Hcint {
        #[inline(always)]
        fn default() -> Hcint {
            Hcint(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hcint {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hcint")
                .field("xfrc", &self.xfrc())
                .field("chh", &self.chh())
                .field("ahberr", &self.ahberr())
                .field("stall", &self.stall())
                .field("nak", &self.nak())
                .field("ack", &self.ack())
                .field("nyet", &self.nyet())
                .field("txerr", &self.txerr())
                .field("bberr", &self.bberr())
                .field("frmor", &self.frmor())
                .field("dterr", &self.dterr())
                .field("bna", &self.bna())
                .field("xcsxacterr", &self.xcsxacterr())
                .field("desclstroll", &self.desclstroll())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hcint {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hcint {{ xfrc: {=bool:?}, chh: {=bool:?}, ahberr: {=bool:?}, stall: {=bool:?}, nak: {=bool:?}, ack: {=bool:?}, nyet: {=bool:?}, txerr: {=bool:?}, bberr: {=bool:?}, frmor: {=bool:?}, dterr: {=bool:?}, bna: {=bool:?}, xcsxacterr: {=bool:?}, desclstroll: {=bool:?} }}",
                self.xfrc(),
                self.chh(),
                self.ahberr(),
                self.stall(),
                self.nak(),
                self.ack(),
                self.nyet(),
                self.txerr(),
                self.bberr(),
                self.frmor(),
                self.dterr(),
                self.bna(),
                self.xcsxacterr(),
                self.desclstroll()
            )
        }
    }
    #[doc = "Host channel mask register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hcintmsk(pub u32);
    impl Hcintmsk {
        #[doc = "Transfer completed mask"]
        #[must_use]
        #[inline(always)]
        pub const fn xfrcm(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Transfer completed mask"]
        #[inline(always)]
        pub const fn set_xfrcm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Channel halted mask"]
        #[must_use]
        #[inline(always)]
        pub const fn chhm(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Channel halted mask"]
        #[inline(always)]
        pub const fn set_chhm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "AHB error mask"]
        #[must_use]
        #[inline(always)]
        pub const fn ahberrm(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "AHB error mask"]
        #[inline(always)]
        pub const fn set_ahberrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "STALL response received interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn stallm(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "STALL response received interrupt mask"]
        #[inline(always)]
        pub const fn set_stallm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "NAK response received interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn nakm(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "NAK response received interrupt mask"]
        #[inline(always)]
        pub const fn set_nakm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "ACK response received/transmitted interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn ackm(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "ACK response received/transmitted interrupt mask"]
        #[inline(always)]
        pub const fn set_ackm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Response received interrupt mask"]
        #[must_use]
        #[inline(always)]
        pub const fn nyet(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Response received interrupt mask"]
        #[inline(always)]
        pub const fn set_nyet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Transaction error mask"]
        #[must_use]
        #[inline(always)]
        pub const fn txerrm(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Transaction error mask"]
        #[inline(always)]
        pub const fn set_txerrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Babble error mask"]
        #[must_use]
        #[inline(always)]
        pub const fn bberrm(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Babble error mask"]
        #[inline(always)]
        pub const fn set_bberrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Frame overrun mask"]
        #[must_use]
        #[inline(always)]
        pub const fn frmorm(&self) -> bool {
            let val = (self.0 >> 9usize) & 0x01;
            val != 0
        }
        #[doc = "Frame overrun mask"]
        #[inline(always)]
        pub const fn set_frmorm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 9usize)) | (((val as u32) & 0x01) << 9usize);
        }
        #[doc = "Data toggle error mask"]
        #[must_use]
        #[inline(always)]
        pub const fn dterrm(&self) -> bool {
            let val = (self.0 >> 10usize) & 0x01;
            val != 0
        }
        #[doc = "Data toggle error mask"]
        #[inline(always)]
        pub const fn set_dterrm(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 10usize)) | (((val as u32) & 0x01) << 10usize);
        }
        #[doc = "Buffer not available interrupt mask (only on H7)"]
        #[must_use]
        #[inline(always)]
        pub const fn bnamsk(&self) -> bool {
            let val = (self.0 >> 11usize) & 0x01;
            val != 0
        }
        #[doc = "Buffer not available interrupt mask (only on H7)"]
        #[inline(always)]
        pub const fn set_bnamsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 11usize)) | (((val as u32) & 0x01) << 11usize);
        }
        #[doc = "Descriptor rollover interrupt mask (only on H7)"]
        #[must_use]
        #[inline(always)]
        pub const fn desclstrollmsk(&self) -> bool {
            let val = (self.0 >> 13usize) & 0x01;
            val != 0
        }
        #[doc = "Descriptor rollover interrupt mask (only on H7)"]
        #[inline(always)]
        pub const fn set_desclstrollmsk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 13usize)) | (((val as u32) & 0x01) << 13usize);
        }
    }
    impl Default for Hcintmsk {
        #[inline(always)]
        fn default() -> Hcintmsk {
            Hcintmsk(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hcintmsk {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hcintmsk")
                .field("xfrcm", &self.xfrcm())
                .field("chhm", &self.chhm())
                .field("ahberrm", &self.ahberrm())
                .field("stallm", &self.stallm())
                .field("nakm", &self.nakm())
                .field("ackm", &self.ackm())
                .field("nyet", &self.nyet())
                .field("txerrm", &self.txerrm())
                .field("bberrm", &self.bberrm())
                .field("frmorm", &self.frmorm())
                .field("dterrm", &self.dterrm())
                .field("bnamsk", &self.bnamsk())
                .field("desclstrollmsk", &self.desclstrollmsk())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hcintmsk {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hcintmsk {{ xfrcm: {=bool:?}, chhm: {=bool:?}, ahberrm: {=bool:?}, stallm: {=bool:?}, nakm: {=bool:?}, ackm: {=bool:?}, nyet: {=bool:?}, txerrm: {=bool:?}, bberrm: {=bool:?}, frmorm: {=bool:?}, dterrm: {=bool:?}, bnamsk: {=bool:?}, desclstrollmsk: {=bool:?} }}",
                self.xfrcm(),
                self.chhm(),
                self.ahberrm(),
                self.stallm(),
                self.nakm(),
                self.ackm(),
                self.nyet(),
                self.txerrm(),
                self.bberrm(),
                self.frmorm(),
                self.dterrm(),
                self.bnamsk(),
                self.desclstrollmsk()
            )
        }
    }
    #[doc = "Host channel split control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hcsplt(pub u32);
    impl Hcsplt {
        #[doc = "Port address"]
        #[must_use]
        #[inline(always)]
        pub const fn prtaddr(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0x7f;
            val as u8
        }
        #[doc = "Port address"]
        #[inline(always)]
        pub const fn set_prtaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 0usize)) | (((val as u32) & 0x7f) << 0usize);
        }
        #[doc = "Hub address"]
        #[must_use]
        #[inline(always)]
        pub const fn hubaddr(&self) -> u8 {
            let val = (self.0 >> 7usize) & 0x7f;
            val as u8
        }
        #[doc = "Hub address"]
        #[inline(always)]
        pub const fn set_hubaddr(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 7usize)) | (((val as u32) & 0x7f) << 7usize);
        }
        #[doc = "Transaction position"]
        #[must_use]
        #[inline(always)]
        pub const fn xactpos(&self) -> super::vals::Xactpos {
            let val = (self.0 >> 14usize) & 0x03;
            super::vals::Xactpos::from_bits(val as u8)
        }
        #[doc = "Transaction position"]
        #[inline(always)]
        pub const fn set_xactpos(&mut self, val: super::vals::Xactpos) {
            self.0 = (self.0 & !(0x03 << 14usize)) | (((val.to_bits() as u32) & 0x03) << 14usize);
        }
        #[doc = "Do complete split"]
        #[must_use]
        #[inline(always)]
        pub const fn complsplt(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Do complete split"]
        #[inline(always)]
        pub const fn set_complsplt(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
        #[doc = "Split enable"]
        #[must_use]
        #[inline(always)]
        pub const fn spliten(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Split enable"]
        #[inline(always)]
        pub const fn set_spliten(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hcsplt {
        #[inline(always)]
        fn default() -> Hcsplt {
            Hcsplt(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hcsplt {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hcsplt")
                .field("prtaddr", &self.prtaddr())
                .field("hubaddr", &self.hubaddr())
                .field("xactpos", &self.xactpos())
                .field("complsplt", &self.complsplt())
                .field("spliten", &self.spliten())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hcsplt {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hcsplt {{ prtaddr: {=u8:?}, hubaddr: {=u8:?}, xactpos: {:?}, complsplt: {=bool:?}, spliten: {=bool:?} }}",
                self.prtaddr(),
                self.hubaddr(),
                self.xactpos(),
                self.complsplt(),
                self.spliten()
            )
        }
    }
    #[doc = "Host channel transfer size register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hctsiz(pub u32);
    impl Hctsiz {
        #[doc = "Schedule info for isochronuous & interrupt pipes (xfrsiz\\[7:0\\])"]
        #[must_use]
        #[inline(always)]
        pub const fn schedinfo(&self) -> u8 {
            let val = (self.0 >> 0usize) & 0xff;
            val as u8
        }
        #[doc = "Schedule info for isochronuous & interrupt pipes (xfrsiz\\[7:0\\])"]
        #[inline(always)]
        pub const fn set_schedinfo(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 0usize)) | (((val as u32) & 0xff) << 0usize);
        }
        #[doc = "Transfer size for non-isochronuous/interrupt pipes"]
        #[must_use]
        #[inline(always)]
        pub const fn xfrsiz(&self) -> u32 {
            let val = (self.0 >> 0usize) & 0x0007_ffff;
            val as u32
        }
        #[doc = "Transfer size for non-isochronuous/interrupt pipes"]
        #[inline(always)]
        pub const fn set_xfrsiz(&mut self, val: u32) {
            self.0 = (self.0 & !(0x0007_ffff << 0usize)) | (((val as u32) & 0x0007_ffff) << 0usize);
        }
        #[doc = "NTD descriptor list length for isochronuous & interrupt pipes (xfrsiz\\[15:8\\], note val+1 is actual length)"]
        #[must_use]
        #[inline(always)]
        pub const fn ntdl(&self) -> u8 {
            let val = (self.0 >> 8usize) & 0xff;
            val as u8
        }
        #[doc = "NTD descriptor list length for isochronuous & interrupt pipes (xfrsiz\\[15:8\\], note val+1 is actual length)"]
        #[inline(always)]
        pub const fn set_ntdl(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 8usize)) | (((val as u32) & 0xff) << 8usize);
        }
        #[doc = "Packet count"]
        #[must_use]
        #[inline(always)]
        pub const fn pktcnt(&self) -> u16 {
            let val = (self.0 >> 19usize) & 0x03ff;
            val as u16
        }
        #[doc = "Packet count"]
        #[inline(always)]
        pub const fn set_pktcnt(&mut self, val: u16) {
            self.0 = (self.0 & !(0x03ff << 19usize)) | (((val as u32) & 0x03ff) << 19usize);
        }
        #[doc = "Data PID"]
        #[must_use]
        #[inline(always)]
        pub const fn dpid(&self) -> super::vals::Dpid {
            let val = (self.0 >> 29usize) & 0x03;
            super::vals::Dpid::from_bits(val as u8)
        }
        #[doc = "Data PID"]
        #[inline(always)]
        pub const fn set_dpid(&mut self, val: super::vals::Dpid) {
            self.0 = (self.0 & !(0x03 << 29usize)) | (((val.to_bits() as u32) & 0x03) << 29usize);
        }
        #[doc = "Do Ping"]
        #[must_use]
        #[inline(always)]
        pub const fn doping(&self) -> bool {
            let val = (self.0 >> 31usize) & 0x01;
            val != 0
        }
        #[doc = "Do Ping"]
        #[inline(always)]
        pub const fn set_doping(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 31usize)) | (((val as u32) & 0x01) << 31usize);
        }
    }
    impl Default for Hctsiz {
        #[inline(always)]
        fn default() -> Hctsiz {
            Hctsiz(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hctsiz {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hctsiz")
                .field("schedinfo", &self.schedinfo())
                .field("xfrsiz", &self.xfrsiz())
                .field("ntdl", &self.ntdl())
                .field("pktcnt", &self.pktcnt())
                .field("dpid", &self.dpid())
                .field("doping", &self.doping())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hctsiz {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hctsiz {{ schedinfo: {=u8:?}, xfrsiz: {=u32:?}, ntdl: {=u8:?}, pktcnt: {=u16:?}, dpid: {:?}, doping: {=bool:?} }}",
                self.schedinfo(),
                self.xfrsiz(),
                self.ntdl(),
                self.pktcnt(),
                self.dpid(),
                self.doping()
            )
        }
    }
    #[doc = "Host frame interval register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hfir(pub u32);
    impl Hfir {
        #[doc = "Frame interval"]
        #[must_use]
        #[inline(always)]
        pub const fn frivl(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Frame interval"]
        #[inline(always)]
        pub const fn set_frivl(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Dynamic Loading Control"]
        #[must_use]
        #[inline(always)]
        pub const fn rldctrl(&self) -> bool {
            let val = (self.0 >> 16usize) & 0x01;
            val != 0
        }
        #[doc = "Dynamic Loading Control"]
        #[inline(always)]
        pub const fn set_rldctrl(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 16usize)) | (((val as u32) & 0x01) << 16usize);
        }
    }
    impl Default for Hfir {
        #[inline(always)]
        fn default() -> Hfir {
            Hfir(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hfir {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hfir")
                .field("frivl", &self.frivl())
                .field("rldctrl", &self.rldctrl())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hfir {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hfir {{ frivl: {=u16:?}, rldctrl: {=bool:?} }}",
                self.frivl(),
                self.rldctrl()
            )
        }
    }
    #[doc = "Host frame number/frame time remaining register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hfnum(pub u32);
    impl Hfnum {
        #[doc = "Frame number"]
        #[must_use]
        #[inline(always)]
        pub const fn frnum(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Frame number"]
        #[inline(always)]
        pub const fn set_frnum(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Frame time remaining"]
        #[must_use]
        #[inline(always)]
        pub const fn ftrem(&self) -> u16 {
            let val = (self.0 >> 16usize) & 0xffff;
            val as u16
        }
        #[doc = "Frame time remaining"]
        #[inline(always)]
        pub const fn set_ftrem(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 16usize)) | (((val as u32) & 0xffff) << 16usize);
        }
    }
    impl Default for Hfnum {
        #[inline(always)]
        fn default() -> Hfnum {
            Hfnum(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hfnum {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hfnum")
                .field("frnum", &self.frnum())
                .field("ftrem", &self.ftrem())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hfnum {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hfnum {{ frnum: {=u16:?}, ftrem: {=u16:?} }}",
                self.frnum(),
                self.ftrem()
            )
        }
    }
    #[doc = "Non-periodic transmit FIFO/queue status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hnptxsts(pub u32);
    impl Hnptxsts {
        #[doc = "Non-periodic TxFIFO space available"]
        #[must_use]
        #[inline(always)]
        pub const fn nptxfsav(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Non-periodic TxFIFO space available"]
        #[inline(always)]
        pub const fn set_nptxfsav(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Non-periodic transmit request queue space available"]
        #[must_use]
        #[inline(always)]
        pub const fn nptqxsav(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Non-periodic transmit request queue space available"]
        #[inline(always)]
        pub const fn set_nptqxsav(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Top of the non-periodic transmit request queue"]
        #[must_use]
        #[inline(always)]
        pub const fn nptxqtop(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0x7f;
            val as u8
        }
        #[doc = "Top of the non-periodic transmit request queue"]
        #[inline(always)]
        pub const fn set_nptxqtop(&mut self, val: u8) {
            self.0 = (self.0 & !(0x7f << 24usize)) | (((val as u32) & 0x7f) << 24usize);
        }
    }
    impl Default for Hnptxsts {
        #[inline(always)]
        fn default() -> Hnptxsts {
            Hnptxsts(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hnptxsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hnptxsts")
                .field("nptxfsav", &self.nptxfsav())
                .field("nptqxsav", &self.nptqxsav())
                .field("nptxqtop", &self.nptxqtop())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hnptxsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hnptxsts {{ nptxfsav: {=u16:?}, nptqxsav: {=u8:?}, nptxqtop: {=u8:?} }}",
                self.nptxfsav(),
                self.nptqxsav(),
                self.nptxqtop()
            )
        }
    }
    #[doc = "Host port control and status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hprt(pub u32);
    impl Hprt {
        #[doc = "Port connect status"]
        #[must_use]
        #[inline(always)]
        pub const fn pcsts(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Port connect status"]
        #[inline(always)]
        pub const fn set_pcsts(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Port connect detected"]
        #[must_use]
        #[inline(always)]
        pub const fn pcdet(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Port connect detected"]
        #[inline(always)]
        pub const fn set_pcdet(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "Port enable (W1C)"]
        #[must_use]
        #[inline(always)]
        pub const fn pena(&self) -> bool {
            let val = (self.0 >> 2usize) & 0x01;
            val != 0
        }
        #[doc = "Port enable (W1C)"]
        #[inline(always)]
        pub const fn set_pena(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 2usize)) | (((val as u32) & 0x01) << 2usize);
        }
        #[doc = "Port enable/disable change"]
        #[must_use]
        #[inline(always)]
        pub const fn penchng(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Port enable/disable change"]
        #[inline(always)]
        pub const fn set_penchng(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
        #[doc = "Port overcurrent active"]
        #[must_use]
        #[inline(always)]
        pub const fn poca(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "Port overcurrent active"]
        #[inline(always)]
        pub const fn set_poca(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Port overcurrent change"]
        #[must_use]
        #[inline(always)]
        pub const fn pocchng(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Port overcurrent change"]
        #[inline(always)]
        pub const fn set_pocchng(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "Port resume"]
        #[must_use]
        #[inline(always)]
        pub const fn pres(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "Port resume"]
        #[inline(always)]
        pub const fn set_pres(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Port suspend"]
        #[must_use]
        #[inline(always)]
        pub const fn psusp(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Port suspend"]
        #[inline(always)]
        pub const fn set_psusp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
        #[doc = "Port reset"]
        #[must_use]
        #[inline(always)]
        pub const fn prst(&self) -> bool {
            let val = (self.0 >> 8usize) & 0x01;
            val != 0
        }
        #[doc = "Port reset"]
        #[inline(always)]
        pub const fn set_prst(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 8usize)) | (((val as u32) & 0x01) << 8usize);
        }
        #[doc = "Port line status"]
        #[must_use]
        #[inline(always)]
        pub const fn plsts(&self) -> u8 {
            let val = (self.0 >> 10usize) & 0x03;
            val as u8
        }
        #[doc = "Port line status"]
        #[inline(always)]
        pub const fn set_plsts(&mut self, val: u8) {
            self.0 = (self.0 & !(0x03 << 10usize)) | (((val as u32) & 0x03) << 10usize);
        }
        #[doc = "Port power"]
        #[must_use]
        #[inline(always)]
        pub const fn ppwr(&self) -> bool {
            let val = (self.0 >> 12usize) & 0x01;
            val != 0
        }
        #[doc = "Port power"]
        #[inline(always)]
        pub const fn set_ppwr(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 12usize)) | (((val as u32) & 0x01) << 12usize);
        }
        #[doc = "Port test control"]
        #[must_use]
        #[inline(always)]
        pub const fn ptctl(&self) -> super::vals::Ptctl {
            let val = (self.0 >> 13usize) & 0x0f;
            super::vals::Ptctl::from_bits(val as u8)
        }
        #[doc = "Port test control"]
        #[inline(always)]
        pub const fn set_ptctl(&mut self, val: super::vals::Ptctl) {
            self.0 = (self.0 & !(0x0f << 13usize)) | (((val.to_bits() as u32) & 0x0f) << 13usize);
        }
        #[doc = "Port speed"]
        #[must_use]
        #[inline(always)]
        pub const fn pspd(&self) -> super::vals::Pspd {
            let val = (self.0 >> 17usize) & 0x03;
            super::vals::Pspd::from_bits(val as u8)
        }
        #[doc = "Port speed"]
        #[inline(always)]
        pub const fn set_pspd(&mut self, val: super::vals::Pspd) {
            self.0 = (self.0 & !(0x03 << 17usize)) | (((val.to_bits() as u32) & 0x03) << 17usize);
        }
    }
    impl Default for Hprt {
        #[inline(always)]
        fn default() -> Hprt {
            Hprt(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hprt {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hprt")
                .field("pcsts", &self.pcsts())
                .field("pcdet", &self.pcdet())
                .field("pena", &self.pena())
                .field("penchng", &self.penchng())
                .field("poca", &self.poca())
                .field("pocchng", &self.pocchng())
                .field("pres", &self.pres())
                .field("psusp", &self.psusp())
                .field("prst", &self.prst())
                .field("plsts", &self.plsts())
                .field("ppwr", &self.ppwr())
                .field("ptctl", &self.ptctl())
                .field("pspd", &self.pspd())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hprt {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hprt {{ pcsts: {=bool:?}, pcdet: {=bool:?}, pena: {=bool:?}, penchng: {=bool:?}, poca: {=bool:?}, pocchng: {=bool:?}, pres: {=bool:?}, psusp: {=bool:?}, prst: {=bool:?}, plsts: {=u8:?}, ppwr: {=bool:?}, ptctl: {:?}, pspd: {:?} }}",
                self.pcsts(),
                self.pcdet(),
                self.pena(),
                self.penchng(),
                self.poca(),
                self.pocchng(),
                self.pres(),
                self.psusp(),
                self.prst(),
                self.plsts(),
                self.ppwr(),
                self.ptctl(),
                self.pspd()
            )
        }
    }
    #[doc = "Periodic transmit FIFO/queue status register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Hptxsts(pub u32);
    impl Hptxsts {
        #[doc = "Periodic transmit data FIFO space available"]
        #[must_use]
        #[inline(always)]
        pub const fn ptxfsavl(&self) -> u16 {
            let val = (self.0 >> 0usize) & 0xffff;
            val as u16
        }
        #[doc = "Periodic transmit data FIFO space available"]
        #[inline(always)]
        pub const fn set_ptxfsavl(&mut self, val: u16) {
            self.0 = (self.0 & !(0xffff << 0usize)) | (((val as u32) & 0xffff) << 0usize);
        }
        #[doc = "Periodic transmit request queue space available"]
        #[must_use]
        #[inline(always)]
        pub const fn ptxqsav(&self) -> u8 {
            let val = (self.0 >> 16usize) & 0xff;
            val as u8
        }
        #[doc = "Periodic transmit request queue space available"]
        #[inline(always)]
        pub const fn set_ptxqsav(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 16usize)) | (((val as u32) & 0xff) << 16usize);
        }
        #[doc = "Top of the periodic transmit request queue"]
        #[must_use]
        #[inline(always)]
        pub const fn ptxqtop(&self) -> u8 {
            let val = (self.0 >> 24usize) & 0xff;
            val as u8
        }
        #[doc = "Top of the periodic transmit request queue"]
        #[inline(always)]
        pub const fn set_ptxqtop(&mut self, val: u8) {
            self.0 = (self.0 & !(0xff << 24usize)) | (((val as u32) & 0xff) << 24usize);
        }
    }
    impl Default for Hptxsts {
        #[inline(always)]
        fn default() -> Hptxsts {
            Hptxsts(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Hptxsts {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Hptxsts")
                .field("ptxfsavl", &self.ptxfsavl())
                .field("ptxqsav", &self.ptxqsav())
                .field("ptxqtop", &self.ptxqtop())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Hptxsts {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Hptxsts {{ ptxfsavl: {=u16:?}, ptxqsav: {=u8:?}, ptxqtop: {=u8:?} }}",
                self.ptxfsavl(),
                self.ptxqsav(),
                self.ptxqtop()
            )
        }
    }
    #[doc = "Power and clock gating control register"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pcgcctl(pub u32);
    impl Pcgcctl {
        #[doc = "Stop PHY clock"]
        #[must_use]
        #[inline(always)]
        pub const fn stppclk(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Stop PHY clock"]
        #[inline(always)]
        pub const fn set_stppclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Gate HCLK"]
        #[must_use]
        #[inline(always)]
        pub const fn gatehclk(&self) -> bool {
            let val = (self.0 >> 1usize) & 0x01;
            val != 0
        }
        #[doc = "Gate HCLK"]
        #[inline(always)]
        pub const fn set_gatehclk(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 1usize)) | (((val as u32) & 0x01) << 1usize);
        }
        #[doc = "PHY Suspended"]
        #[must_use]
        #[inline(always)]
        pub const fn physusp(&self) -> bool {
            let val = (self.0 >> 4usize) & 0x01;
            val != 0
        }
        #[doc = "PHY Suspended"]
        #[inline(always)]
        pub const fn set_physusp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 4usize)) | (((val as u32) & 0x01) << 4usize);
        }
        #[doc = "Enable sleep clock gating. Not available on F1/F2/F4."]
        #[must_use]
        #[inline(always)]
        pub const fn enl1gtg(&self) -> bool {
            let val = (self.0 >> 5usize) & 0x01;
            val != 0
        }
        #[doc = "Enable sleep clock gating. Not available on F1/F2/F4."]
        #[inline(always)]
        pub const fn set_enl1gtg(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 5usize)) | (((val as u32) & 0x01) << 5usize);
        }
        #[doc = "PHY in Sleep. Not available on F1/F2/F4."]
        #[must_use]
        #[inline(always)]
        pub const fn physleep(&self) -> bool {
            let val = (self.0 >> 6usize) & 0x01;
            val != 0
        }
        #[doc = "PHY in Sleep. Not available on F1/F2/F4."]
        #[inline(always)]
        pub const fn set_physleep(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 6usize)) | (((val as u32) & 0x01) << 6usize);
        }
        #[doc = "Deep Sleep. Not available on F1/F2/F4."]
        #[must_use]
        #[inline(always)]
        pub const fn susp(&self) -> bool {
            let val = (self.0 >> 7usize) & 0x01;
            val != 0
        }
        #[doc = "Deep Sleep. Not available on F1/F2/F4."]
        #[inline(always)]
        pub const fn set_susp(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 7usize)) | (((val as u32) & 0x01) << 7usize);
        }
    }
    impl Default for Pcgcctl {
        #[inline(always)]
        fn default() -> Pcgcctl {
            Pcgcctl(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pcgcctl {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pcgcctl")
                .field("stppclk", &self.stppclk())
                .field("gatehclk", &self.gatehclk())
                .field("physusp", &self.physusp())
                .field("enl1gtg", &self.enl1gtg())
                .field("physleep", &self.physleep())
                .field("susp", &self.susp())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pcgcctl {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pcgcctl {{ stppclk: {=bool:?}, gatehclk: {=bool:?}, physusp: {=bool:?}, enl1gtg: {=bool:?}, physleep: {=bool:?}, susp: {=bool:?} }}",
                self.stppclk(),
                self.gatehclk(),
                self.physusp(),
                self.enl1gtg(),
                self.physleep(),
                self.susp()
            )
        }
    }
    #[doc = "Power and clock gating control register 1"]
    #[repr(transparent)]
    #[derive(Copy, Clone, Eq, PartialEq)]
    pub struct Pcgcctl1(pub u32);
    impl Pcgcctl1 {
        #[doc = "Enable active clock gating"]
        #[must_use]
        #[inline(always)]
        pub const fn gateen(&self) -> bool {
            let val = (self.0 >> 0usize) & 0x01;
            val != 0
        }
        #[doc = "Enable active clock gating"]
        #[inline(always)]
        pub const fn set_gateen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 0usize)) | (((val as u32) & 0x01) << 0usize);
        }
        #[doc = "Counter for clock gating: number of idle PHY/AHB clock cycles before gating"]
        #[must_use]
        #[inline(always)]
        pub const fn cntgateclk(&self) -> super::vals::Cntgateclk {
            let val = (self.0 >> 1usize) & 0x03;
            super::vals::Cntgateclk::from_bits(val as u8)
        }
        #[doc = "Counter for clock gating: number of idle PHY/AHB clock cycles before gating"]
        #[inline(always)]
        pub const fn set_cntgateclk(&mut self, val: super::vals::Cntgateclk) {
            self.0 = (self.0 & !(0x03 << 1usize)) | (((val.to_bits() as u32) & 0x03) << 1usize);
        }
        #[doc = "Enable RAM clock gating"]
        #[must_use]
        #[inline(always)]
        pub const fn ramgateen(&self) -> bool {
            let val = (self.0 >> 3usize) & 0x01;
            val != 0
        }
        #[doc = "Enable RAM clock gating"]
        #[inline(always)]
        pub const fn set_ramgateen(&mut self, val: bool) {
            self.0 = (self.0 & !(0x01 << 3usize)) | (((val as u32) & 0x01) << 3usize);
        }
    }
    impl Default for Pcgcctl1 {
        #[inline(always)]
        fn default() -> Pcgcctl1 {
            Pcgcctl1(0)
        }
    }
    #[cfg(feature = "debug")]
    impl core::fmt::Debug for Pcgcctl1 {
        fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
            f.debug_struct("Pcgcctl1")
                .field("gateen", &self.gateen())
                .field("cntgateclk", &self.cntgateclk())
                .field("ramgateen", &self.ramgateen())
                .finish()
        }
    }
    #[cfg(feature = "defmt")]
    impl defmt::Format for Pcgcctl1 {
        fn format(&self, f: defmt::Formatter) {
            defmt::write!(
                f,
                "Pcgcctl1 {{ gateen: {=bool:?}, cntgateclk: {:?}, ramgateen: {=bool:?} }}",
                self.gateen(),
                self.cntgateclk(),
                self.ramgateen()
            )
        }
    }
}
pub mod vals {
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ar {
        #[doc = "Read/write valid (updated by the core)"]
        ReadWriteValid = 0x0,
        #[doc = "Read request"]
        ReadRequest = 0x01,
        #[doc = "Write request"]
        WriteRequest = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Ar {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ar {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ar {
        #[inline(always)]
        fn from(val: u8) -> Ar {
            Ar::from_bits(val)
        }
    }
    impl From<Ar> for u8 {
        #[inline(always)]
        fn from(val: Ar) -> u8 {
            Ar::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Cntgateclk {
        #[doc = "64 clocks"]
        Clocks64 = 0x0,
        #[doc = "128 clocks"]
        Clocks128 = 0x01,
        _RESERVED_2 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Cntgateclk {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Cntgateclk {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Cntgateclk {
        #[inline(always)]
        fn from(val: u8) -> Cntgateclk {
            Cntgateclk::from_bits(val)
        }
    }
    impl From<Cntgateclk> for u8 {
        #[inline(always)]
        fn from(val: Cntgateclk) -> u8 {
            Cntgateclk::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dpid {
        Data0 = 0x0,
        Data2 = 0x01,
        Data1 = 0x02,
        #[doc = "MDATA (non-control) / SETUP (control, HCTSIZ only)"]
        Mdata = 0x03,
    }
    impl Dpid {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dpid {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dpid {
        #[inline(always)]
        fn from(val: u8) -> Dpid {
            Dpid::from_bits(val)
        }
    }
    impl From<Dpid> for u8 {
        #[inline(always)]
        fn from(val: Dpid) -> u8 {
            Dpid::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Dspd {
        #[doc = "High speed"]
        HighSpeed = 0x0,
        #[doc = "Full speed using the HS PHY (external ULPI PHY, or internal UTMI HS PHY on F72x/F73x, U5, H7Rx/Sx, N6)"]
        FullSpeedExternal = 0x01,
        _RESERVED_2 = 0x02,
        #[doc = "Full speed using internal embedded PHY"]
        FullSpeedInternal = 0x03,
    }
    impl Dspd {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Dspd {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Dspd {
        #[inline(always)]
        fn from(val: u8) -> Dspd {
            Dspd::from_bits(val)
        }
    }
    impl From<Dspd> for u8 {
        #[inline(always)]
        fn from(val: Dspd) -> u8 {
            Dspd::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Eptyp {
        Control = 0x0,
        Isochronous = 0x01,
        Bulk = 0x02,
        Interrupt = 0x03,
    }
    impl Eptyp {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Eptyp {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Eptyp {
        #[inline(always)]
        fn from(val: u8) -> Eptyp {
            Eptyp::from_bits(val)
        }
    }
    impl From<Eptyp> for u8 {
        #[inline(always)]
        fn from(val: Eptyp) -> u8 {
            Eptyp::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Frlistlen {
        #[doc = "Length = 8"]
        Len8 = 0x0,
        #[doc = "Length = 16"]
        Len16 = 0x01,
        #[doc = "Length = 32"]
        Len32 = 0x02,
        #[doc = "Length = 64"]
        Len64 = 0x03,
    }
    impl Frlistlen {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Frlistlen {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Frlistlen {
        #[inline(always)]
        fn from(val: u8) -> Frlistlen {
            Frlistlen::from_bits(val)
        }
    }
    impl From<Frlistlen> for u8 {
        #[inline(always)]
        fn from(val: Frlistlen) -> u8 {
            Frlistlen::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Fslspcs {
        _RESERVED_0 = 0x0,
        #[doc = "PHY clock running at 48 MHz"]
        Clk48mhz = 0x01,
        #[doc = "PHY clock running at 6 MHz (LS host mode)"]
        Clk6mhz = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Fslspcs {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Fslspcs {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Fslspcs {
        #[inline(always)]
        fn from(val: u8) -> Fslspcs {
            Fslspcs::from_bits(val)
        }
    }
    impl From<Fslspcs> for u8 {
        #[inline(always)]
        fn from(val: Fslspcs) -> u8 {
            Fslspcs::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Hbstlen {
        #[doc = "Single 32-bit accesses"]
        Single = 0x0,
        #[doc = "Unspecified length accesses (INCR)"]
        Incr = 0x01,
        _RESERVED_2 = 0x02,
        #[doc = "4x 32-bit accesses"]
        Incr4 = 0x03,
        _RESERVED_4 = 0x04,
        #[doc = "8x 32-bit accesses"]
        Incr8 = 0x05,
        _RESERVED_6 = 0x06,
        #[doc = "16x 32-bit accesses"]
        Incr16 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Hbstlen {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Hbstlen {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Hbstlen {
        #[inline(always)]
        fn from(val: u8) -> Hbstlen {
            Hbstlen::from_bits(val)
        }
    }
    impl From<Hbstlen> for u8 {
        #[inline(always)]
        fn from(val: Hbstlen) -> u8 {
            Hbstlen::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Lpmrsp {
        #[doc = "ERROR (no handshake response)"]
        Error = 0x0,
        #[doc = "STALL"]
        Stall = 0x01,
        #[doc = "NYET"]
        Nyet = 0x02,
        #[doc = "ACK"]
        Ack = 0x03,
    }
    impl Lpmrsp {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Lpmrsp {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Lpmrsp {
        #[inline(always)]
        fn from(val: u8) -> Lpmrsp {
            Lpmrsp::from_bits(val)
        }
    }
    impl From<Lpmrsp> for u8 {
        #[inline(always)]
        fn from(val: Lpmrsp) -> u8 {
            Lpmrsp::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Perschivl {
        #[doc = "25% of (micro)frame"]
        Percent25 = 0x0,
        #[doc = "50% of (micro)frame"]
        Percent50 = 0x01,
        #[doc = "75% of (micro)frame"]
        Percent75 = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Perschivl {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Perschivl {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Perschivl {
        #[inline(always)]
        fn from(val: u8) -> Perschivl {
            Perschivl::from_bits(val)
        }
    }
    impl From<Perschivl> for u8 {
        #[inline(always)]
        fn from(val: Perschivl) -> u8 {
            Perschivl::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pfivl {
        #[doc = "80% of the frame interval"]
        FrameInterval80 = 0x0,
        #[doc = "85% of the frame interval"]
        FrameInterval85 = 0x01,
        #[doc = "90% of the frame interval"]
        FrameInterval90 = 0x02,
        #[doc = "95% of the frame interval"]
        FrameInterval95 = 0x03,
    }
    impl Pfivl {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pfivl {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pfivl {
        #[inline(always)]
        fn from(val: u8) -> Pfivl {
            Pfivl::from_bits(val)
        }
    }
    impl From<Pfivl> for u8 {
        #[inline(always)]
        fn from(val: Pfivl) -> u8 {
            Pfivl::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pktstsd {
        _RESERVED_0 = 0x0,
        #[doc = "Global OUT NAK (triggers an interrupt)"]
        OutNak = 0x01,
        #[doc = "OUT data packet received"]
        OutDataRx = 0x02,
        #[doc = "OUT transfer completed (triggers an interrupt)"]
        OutDataDone = 0x03,
        #[doc = "SETUP transaction completed (triggers an interrupt)"]
        SetupDataDone = 0x04,
        _RESERVED_5 = 0x05,
        #[doc = "SETUP data packet received"]
        SetupDataRx = 0x06,
        _RESERVED_7 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Pktstsd {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pktstsd {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pktstsd {
        #[inline(always)]
        fn from(val: u8) -> Pktstsd {
            Pktstsd::from_bits(val)
        }
    }
    impl From<Pktstsd> for u8 {
        #[inline(always)]
        fn from(val: Pktstsd) -> u8 {
            Pktstsd::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pktstsh {
        _RESERVED_0 = 0x0,
        _RESERVED_1 = 0x01,
        #[doc = "IN data packet received"]
        InDataRx = 0x02,
        #[doc = "IN transfer completed (triggers an interrupt)"]
        InDataDone = 0x03,
        _RESERVED_4 = 0x04,
        #[doc = "Data toggle error (triggers an interrupt)"]
        DataToggleErr = 0x05,
        _RESERVED_6 = 0x06,
        #[doc = "Channel halted (triggers an interrupt)"]
        ChannelHalted = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Pktstsh {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pktstsh {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pktstsh {
        #[inline(always)]
        fn from(val: u8) -> Pktstsh {
            Pktstsh::from_bits(val)
        }
    }
    impl From<Pktstsh> for u8 {
        #[inline(always)]
        fn from(val: Pktstsh) -> u8 {
            Pktstsh::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Pspd {
        #[doc = "High speed"]
        HighSpeed = 0x0,
        #[doc = "Full speed"]
        FullSpeed = 0x01,
        #[doc = "Low speed"]
        LowSpeed = 0x02,
        _RESERVED_3 = 0x03,
    }
    impl Pspd {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Pspd {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Pspd {
        #[inline(always)]
        fn from(val: u8) -> Pspd {
            Pspd::from_bits(val)
        }
    }
    impl From<Pspd> for u8 {
        #[inline(always)]
        fn from(val: Pspd) -> u8 {
            Pspd::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Ptctl {
        #[doc = "Test mode disabled"]
        Disable = 0x0,
        #[doc = "Test_J mode"]
        TestJ = 0x01,
        #[doc = "Test_K mode"]
        TestK = 0x02,
        #[doc = "Test_SE0_NAK mode"]
        TestSe0Nak = 0x03,
        #[doc = "Test_Packet mode"]
        TestPacket = 0x04,
        #[doc = "Test_Force_Enable"]
        TestForceEnable = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
        _RESERVED_8 = 0x08,
        _RESERVED_9 = 0x09,
        _RESERVED_a = 0x0a,
        _RESERVED_b = 0x0b,
        _RESERVED_c = 0x0c,
        _RESERVED_d = 0x0d,
        _RESERVED_e = 0x0e,
        _RESERVED_f = 0x0f,
    }
    impl Ptctl {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Ptctl {
            unsafe { core::mem::transmute(val & 0x0f) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Ptctl {
        #[inline(always)]
        fn from(val: u8) -> Ptctl {
            Ptctl::from_bits(val)
        }
    }
    impl From<Ptctl> for u8 {
        #[inline(always)]
        fn from(val: Ptctl) -> u8 {
            Ptctl::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Tctl {
        #[doc = "Test mode disabled"]
        Disable = 0x0,
        #[doc = "Test_J mode"]
        TestJ = 0x01,
        #[doc = "Test_K mode"]
        TestK = 0x02,
        #[doc = "Test_SE0_NAK mode"]
        TestSe0Nak = 0x03,
        #[doc = "Test_Packet mode"]
        TestPacket = 0x04,
        #[doc = "Test_Force_Enable"]
        TestForceEnable = 0x05,
        _RESERVED_6 = 0x06,
        _RESERVED_7 = 0x07,
    }
    impl Tctl {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Tctl {
            unsafe { core::mem::transmute(val & 0x07) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Tctl {
        #[inline(always)]
        fn from(val: u8) -> Tctl {
            Tctl::from_bits(val)
        }
    }
    impl From<Tctl> for u8 {
        #[inline(always)]
        fn from(val: Tctl) -> u8 {
            Tctl::to_bits(val)
        }
    }
    #[repr(u8)]
    #[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
    #[cfg_attr(feature = "debug", derive(Debug))]
    #[cfg_attr(feature = "defmt", derive(defmt::Format))]
    pub enum Xactpos {
        #[doc = "Middle payload of this transaction (larger than 188 bytes)"]
        Mid = 0x0,
        #[doc = "Last payload of this transaction (larger than 188 bytes)"]
        End = 0x01,
        #[doc = "First payload of this transaction (larger than 188 bytes)"]
        Begin = 0x02,
        #[doc = "Entire data payload of this transaction (188 bytes or less)"]
        All = 0x03,
    }
    impl Xactpos {
        #[inline(always)]
        pub const fn from_bits(val: u8) -> Xactpos {
            unsafe { core::mem::transmute(val & 0x03) }
        }
        #[inline(always)]
        pub const fn to_bits(self) -> u8 {
            unsafe { core::mem::transmute(self) }
        }
    }
    impl From<u8> for Xactpos {
        #[inline(always)]
        fn from(val: u8) -> Xactpos {
            Xactpos::from_bits(val)
        }
    }
    impl From<Xactpos> for u8 {
        #[inline(always)]
        fn from(val: Xactpos) -> u8 {
            Xactpos::to_bits(val)
        }
    }
}
